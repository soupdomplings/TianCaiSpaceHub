use std::path::PathBuf;

use crate::codex_app_config::{ContextSettings, ContextSettingsRequest, ContextSettingsStatus};

use super::*;
use crate::gui::{
    controls::{ButtonKind, TextCtrl},
    text::GuiLocale,
    widgets::connection_text_field_row,
};

fn tr(text: GuiText, zh: &'static str, en: &'static str) -> &'static str {
    match text.locale {
        GuiLocale::ZhCn => zh,
        GuiLocale::EnUs => en,
    }
}

#[derive(Default)]
struct State {
    base: Option<(PathBuf, ContextSettings)>,
    latest: Option<ContextSettingsStatus>,
    enabled: bool,
    busy: bool,
    large_requests: Option<bool>,
    saving_large_requests: bool,
}

#[derive(Clone)]
pub(super) struct Editor {
    text: GuiText,
    window: TextCtrl,
    compact: TextCtrl,
    hint: StaticText,
    save: Button,
    reload: Button,
    large_requests: CheckBox,
    state: Rc<RefCell<State>>,
}

impl Editor {
    pub(super) fn new(parent: &Panel, section: &BoxSizer, text: GuiText) -> Self {
        let grid = FlexGridSizer::builder(0, 2)
            .with_vgap(parent.from_dip(8))
            .with_hgap(parent.from_dip(12))
            .build();
        grid.add_growable_col(1, 1);
        let window = connection_text_field_row(
            parent,
            &grid,
            tr(text, "上下文大小（Token）", "Context window (tokens)"),
            "",
        );
        let compact = connection_text_field_row(
            parent,
            &grid,
            tr(
                text,
                "自动压缩阈值（Token）",
                "Auto-compaction threshold (tokens)",
            ),
            "",
        );
        window.set_tooltip("model_context_window");
        compact.set_tooltip("model_auto_compact_token_limit");
        let default = tr(text, "沿用模型默认值", "Use model default");
        window.set_hint(default);
        compact.set_hint(default);
        let margin = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top;
        section.add_sizer(&grid, 0, margin, parent.from_dip(10));
        let hint = StaticText::builder(parent)
            .with_label("")
            .with_style(StaticTextStyle::EllipsizeEnd)
            .build();
        let save = Button::builder(parent)
            .with_label(tr(text, "保存上下文设置", "Save context settings"))
            .build();
        let reload = Button::builder(parent)
            .with_label(tr(text, "载入磁盘值", "Load from disk"))
            .with_kind(ButtonKind::Ghost)
            .build();
        let actions = BoxSizer::builder(Orientation::Horizontal).build();
        actions.add(&hint, 1, SizerFlag::AlignCenterVertical, 0);
        actions.add(
            &reload,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left,
            parent.from_dip(8),
        );
        actions.add(
            &save,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left,
            parent.from_dip(8),
        );
        section.add_sizer(&actions, 0, margin, parent.from_dip(8));

        let large_requests = CheckBox::builder(parent)
            .with_label(tr(
                text,
                "上游请求达到 80 MB 时自动压缩会话",
                "Auto-compact when an upstream request reaches 80 MB",
            ))
            .with_value(true)
            .build();
        large_requests.set_foreground_color(theme::theme().ink_primary);
        section.add(&large_requests, 0, margin, parent.from_dip(10));
        let help = tr(
            text,
            "立即生效。Hub 在转发本轮请求前尝试压缩，失败时保留原输入。仅适用于支持压缩的 OpenAI Responses 和 ChatGPT 账号 HTTP 渠道，可能消耗额外额度。",
            "Applies immediately. Hub tries to compact before forwarding the current request and keeps the original input if that fails. Requires a compatible OpenAI Responses or ChatGPT account channel over HTTP. May use extra credits.",
        );
        let note = StaticText::builder(parent).with_label(help).build();
        note.set_foreground_color(theme::theme().ink_muted);
        note.wrap(parent.from_dip(580));
        section.add(&note, 0, margin, parent.from_dip(8));

        let editor = Self {
            text,
            window,
            compact,
            hint,
            save,
            reload,
            large_requests,
            state: Default::default(),
        };
        for input in [window, compact] {
            let editor = editor.clone();
            input.on_text_changed(move |_| editor.refresh_controls());
        }
        let reload_editor = editor.clone();
        editor.reload.on_click(move |_| {
            let mut state = reload_editor.state.borrow_mut();
            reload_editor.load_latest(&mut state);
            drop(state);
            reload_editor.refresh_controls();
        });
        editor.refresh_controls();
        editor
    }

    pub(super) fn enable(&self, enabled: bool) {
        self.state.borrow_mut().enabled = enabled;
        self.refresh_controls();
    }

    pub(super) fn sync_large_requests(&self, enabled: bool) {
        let mut state = self.state.borrow_mut();
        if !state.saving_large_requests {
            state.large_requests = Some(enabled);
            self.large_requests.set_value(enabled);
            self.large_requests.enable(state.enabled);
        }
    }

    pub(super) fn finish_large_requests(&self, result: Result<bool, String>, frame: &Frame) {
        let mut state = self.state.borrow_mut();
        state.saving_large_requests = false;
        if let Ok(enabled) = &result {
            state.large_requests = Some(*enabled);
        }
        self.large_requests.set_value(state.large_requests.unwrap_or(true));
        drop(state);
        self.refresh_controls();
        if let Err(error) = result {
            show_error(frame, &error);
        }
    }

    pub(super) fn sync(&self, latest: Option<&ContextSettingsStatus>) {
        let mut state = self.state.borrow_mut();
        if state.busy {
            return;
        }
        state.latest = latest.cloned();
        if !self.has_draft(&state) {
            self.load_latest(&mut state);
        }
        drop(state);
        self.refresh_controls();
    }

    fn load_latest(&self, state: &mut State) {
        let Some((latest, settings)) = state
            .latest
            .as_ref()
            .and_then(|s| s.settings.map(|v| (s, v)))
        else {
            return;
        };
        if state.base.as_ref().is_some_and(|(path, current)| {
            path == &latest.config_path && *current == settings && !self.has_draft(state)
        }) {
            return;
        }
        self.window
            .change_value(&token_text(settings.model_context_window));
        self.compact
            .change_value(&token_text(settings.model_auto_compact_token_limit));
        state.base = Some((latest.config_path.clone(), settings));
    }

    fn has_draft(&self, state: &State) -> bool {
        state.base.as_ref().is_some_and(|(_, settings)| {
            self.window.get_value() != token_text(settings.model_context_window)
                || self.compact.get_value() != token_text(settings.model_auto_compact_token_limit)
        })
    }

    fn fresh(state: &State) -> bool {
        state
            .base
            .as_ref()
            .zip(state.latest.as_ref())
            .is_some_and(|((path, settings), latest)| {
                path == &latest.config_path && Some(*settings) == latest.settings
            })
    }

    fn refresh_controls(&self) {
        let state = self.state.borrow();
        let available = state.enabled
            && !state.busy
            && state.base.is_some()
            && state.latest.as_ref().is_some_and(|s| s.settings.is_some());
        let fresh = Self::fresh(&state);
        self.window.enable(available);
        self.compact.enable(available);
        self.save
            .enable(available && fresh && self.has_draft(&state));
        self.reload.enable(available && !fresh);
        self.large_requests.enable(
            state.enabled && state.large_requests.is_some() && !state.saving_large_requests,
        );
        let error = state.latest.as_ref().and_then(|s| s.error.as_deref());
        let message = if state.busy {
            tr(self.text, "正在保存…", "Saving…")
        } else if let Some(error) = error {
            error
        } else if available && !fresh {
            tr(
                self.text,
                "磁盘配置已更新，草稿已保留。",
                "Settings changed on disk. Your draft is kept.",
            )
        } else {
            tr(
                self.text,
                "留空使用默认值。保存后重启客户端。",
                "Leave blank for defaults. Restart after saving.",
            )
        };
        self.hint.set_label(message);
        self.hint.set_tooltip(message);
        self.hint
            .set_foreground_color(if error.is_some() || available && !fresh {
                theme::theme().warn
            } else {
                theme::theme().ink_muted
            });
    }

    pub(super) fn finish(&self, result: Result<ContextSettings, String>, frame: &Frame) {
        let mut state = self.state.borrow_mut();
        state.busy = false;
        if let Ok(settings) = &result
            && let Some((path, _)) = &state.base
        {
            state.latest = Some(ContextSettingsStatus {
                config_path: path.clone(),
                settings: Some(*settings),
                error: None,
            });
            self.load_latest(&mut state);
        }
        drop(state);
        self.refresh_controls();
        match result {
            Ok(_) => show_info(
                frame,
                tr(
                    self.text,
                    "已保存上下文设置。重启 ChatGPT / Codex 后生效。",
                    "Context settings saved. Restart ChatGPT / Codex to apply them.",
                ),
            ),
            Err(error) => show_error(frame, &error),
        }
    }
}

fn token_text(tokens: Option<i64>) -> String {
    tokens.map_or_else(String::new, |value| value.to_string())
}

pub(super) fn bind(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    tx: &UnboundedSender<super::super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    bind_large_requests(api, frame, tab, refresh, tx, in_flight);
    let editor = tab.context_settings.clone();
    let (api, frame, refresh, tx, in_flight) = (
        api.clone(),
        *frame,
        refresh.clone(),
        tx.clone(),
        in_flight.clone(),
    );
    editor.save.clone().on_click(move |_| {
        let state = editor.state.borrow();
        let Some((config_path, expected)) = state
            .base
            .clone()
            .filter(|_| !state.busy && Editor::fresh(&state))
        else {
            return;
        };
        drop(state);
        let settings = match ContextSettings::from_inputs(
            &editor.window.get_value(),
            &editor.compact.get_value(),
        ) {
            Ok(settings) if settings != expected => settings,
            Ok(_) => return,
            Err(error) => {
                show_error(&frame, &error.to_string());
                return;
            }
        };
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        editor.state.borrow_mut().busy = true;
        editor.refresh_controls();
        let (api, tx, in_flight) = (api.clone(), tx.clone(), in_flight.clone());
        thread::spawn(move || {
            let result = api.save_codex_context_settings(&ContextSettingsRequest {
                config_path,
                expected,
                settings,
            });
            in_flight.store(false, Ordering::SeqCst);
            let _ = tx.send(crate::gui::GuiMessage::CodexAction(
                CodexActionResult::ContextSettings(result),
            ));
            wxdragon::wake_up_idle();
        });
    });
}

fn bind_large_requests(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    tx: &UnboundedSender<super::super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let editor = tab.context_settings.clone();
    let checkbox = editor.large_requests;
    let (api, frame, refresh, tx, in_flight) = (
        api.clone(),
        *frame,
        refresh.clone(),
        tx.clone(),
        in_flight.clone(),
    );
    checkbox.on_toggled(move |_| {
        let enabled = checkbox.get_value();
        let state = editor.state.borrow();
        let Some(previous) = state.large_requests else {
            return;
        };
        if state.saving_large_requests || in_flight.swap(true, Ordering::SeqCst) {
            checkbox.set_value(previous);
            return;
        }
        drop(state);
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            checkbox.set_value(previous);
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        editor.state.borrow_mut().saving_large_requests = true;
        checkbox.enable(false);
        let (api, tx, in_flight) = (api.clone(), tx.clone(), in_flight.clone());
        thread::spawn(move || {
            let result = api.get_app_config().and_then(|mut config| {
                if config.ai_gateway.codex_auto_compact_large_requests != enabled {
                    config.ai_gateway.codex_auto_compact_large_requests = enabled;
                    api.save_app_config(&config)?;
                }
                Ok(enabled)
            });
            in_flight.store(false, Ordering::SeqCst);
            let _ = tx.send(crate::gui::GuiMessage::CodexAction(
                CodexActionResult::LargeRequestCompaction(result),
            ));
            wxdragon::wake_up_idle();
        });
    });
}
