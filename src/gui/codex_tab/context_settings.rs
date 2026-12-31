use std::path::PathBuf;

use crate::codex_app_config::{
    ContextSettings, ContextSettingsRequest, ContextSettingsStatus, MODEL_REASONING_EFFORTS,
};

use super::*;
use crate::gui::{
    controls::{ButtonKind, TextCtrl},
    text::GuiLocale,
};

#[derive(Default)]
struct State {
    base: Option<(PathBuf, ContextSettings)>,
    latest: Option<ContextSettingsStatus>,
    enabled: bool,
    busy: bool,
    saved: bool,
    large_requests: Option<bool>,
    saving_large_requests: bool,
}

#[derive(Clone)]
pub(super) struct Editor {
    text: GuiText,
    parent: Panel,
    summary: Button,
    fields: Panel,
    setup: Button,
    window: TextCtrl,
    compact: TextCtrl,
    efforts: [CheckBox; 6],
    hint: StaticText,
    alert: StaticText,
    save: Button,
    reload: Button,
    large_requests: Button,
    state: Rc<RefCell<State>>,
}

impl Editor {
    pub(super) fn new(parent: &Panel, section: &BoxSizer, text: GuiText, setup: Button) -> Self {
        let summary = Button::builder(parent)
            .with_kind(ButtonKind::Disclosure)
            .with_size(Size::new(1, 58))
            .with_icon(crate::gui::visual::Icon::Chevron)
            .build();
        section.add(&summary, 0, SizerFlag::Expand, 0);
        let fields = Panel::builder(parent).build();
        fields.set_background_color(parent.get_background_color());
        fields.hide();
        let form = BoxSizer::builder(Orientation::Vertical).build();
        divider(&fields, &form);
        let grid = BoxSizer::builder(Orientation::Horizontal).build();
        let field = |label: &str, key: &str| {
            let column = BoxSizer::builder(Orientation::Vertical).build();
            let title = StaticText::builder(&fields).with_label(label).build();
            title.set_foreground_color(theme::theme().ink_primary);
            let input = TextCtrl::builder(&fields)
                .with_size(Size::new(120, 36))
                .build();
            input.set_hint(tr(text, "沿用模型默认值", "Use model default"));
            input.set_tooltip(key);
            column.add(
                &title,
                0,
                SizerFlag::Expand | SizerFlag::Bottom,
                fields.from_dip(6),
            );
            column.add(&input, 0, SizerFlag::Expand, 0);
            grid.add_sizer(&column, 1, SizerFlag::Expand, 0);
            input
        };
        let window = field(
            tr(text, "上下文大小（Token）", "Context window (tokens)"),
            "model_context_window",
        );
        grid.add_spacer(fields.from_dip(14));
        let compact = field(
            tr(
                text,
                "自动压缩阈值（Token）",
                "Auto-compaction threshold (tokens)",
            ),
            "model_auto_compact_token_limit",
        );
        form.add_sizer(
            &grid,
            0,
            SizerFlag::Expand | SizerFlag::Top | SizerFlag::Bottom,
            fields.from_dip(15),
        );
        let row = WrapSizer::builder(Orientation::Horizontal)
            .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
            .build();
        let label = StaticText::builder(&fields)
            .with_label(tr(text, "思考强度", "Reasoning levels"))
            .build();
        label.set_foreground_color(theme::theme().ink_muted);
        row.add(
            &label,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            fields.from_dip(18),
        );
        let labels = match text.locale {
            GuiLocale::ZhCn => ["低", "中", "高", "特高", "Max", "Ultra"],
            GuiLocale::EnUs => ["Low", "Medium", "High", "XHigh", "Max", "Ultra"],
        };
        let efforts = std::array::from_fn(|i| {
            let item = CheckBox::builder(&fields)
                .with_label(labels[i])
                .with_value(true)
                .build();
            item.set_foreground_color(theme::theme().ink_primary);
            item.set_tooltip(MODEL_REASONING_EFFORTS[i]);
            row.add(
                &item,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Right,
                fields.from_dip(18),
            );
            item
        });
        form.add_sizer(
            &row,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            fields.from_dip(14),
        );
        let hint = StaticText::builder(&fields)
            .with_label("")
            .with_style(StaticTextStyle::EllipsizeEnd)
            .build();
        hint.set_min_size(Size::new(1, -1));
        let save = Button::builder(&fields)
            .with_label(tr(
                text,
                "保存上下文与思考强度",
                "Save context and reasoning",
            ))
            .with_kind(ButtonKind::Primary)
            .build();
        let reload = Button::builder(&fields)
            .with_label(tr(text, "载入磁盘值", "Load from disk"))
            .build();
        let actions = BoxSizer::builder(Orientation::Horizontal).build();
        actions.add(&hint, 1, SizerFlag::AlignCenterVertical, 0);
        actions.add(&save, 0, SizerFlag::AlignCenterVertical, 0);
        form.add_sizer(&actions, 0, SizerFlag::Expand, 0);
        let alert = StaticText::builder(&fields)
            .with_style(StaticTextStyle::EllipsizeEnd)
            .build();
        alert.set_min_size(Size::new(1, -1));
        alert.set_foreground_color(theme::theme().warn);
        let warning = BoxSizer::builder(Orientation::Horizontal).build();
        warning.add(&alert, 1, SizerFlag::AlignCenterVertical, 0);
        warning.add(&reload, 0, SizerFlag::AlignCenterVertical, 0);
        form.add_sizer(&warning, 0, SizerFlag::Expand, 0);
        form.add_spacer(fields.from_dip(16));
        fields.set_sizer(form, false);
        section.add(&fields, 0, SizerFlag::Expand, 0);

        divider(parent, section);
        let compression = entry(parent, section, 58);
        let name = tr(text, "Hub 请求压缩", "Hub request compaction");
        let help = tr(
            text,
            "仅适用于支持压缩的 OpenAI Responses 和 ChatGPT\n账号 HTTP 渠道。上游请求达到 80 MB 时，Hub 会尝试\n在转发前压缩，失败时保留原输入。可能额外消耗额度。",
            "Requires a compatible OpenAI Responses or ChatGPT account channel over HTTP. Hub tries to compact requests at 80 MB and keeps the original input if compaction fails. May use extra credits.",
        );
        setting_name(parent, &compression, text, name, help);
        let cost = StaticText::builder(parent)
            .with_label(tr(
                text,
                "达到 80 MB 时自动压缩，可能额外消耗额度",
                "At 80 MB; may use extra credits",
            ))
            .build();
        cost.set_foreground_color(theme::theme().ink_muted);
        compression.add(
            &cost,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left,
            parent.from_dip(6),
        );
        effect(parent, &compression, tr(text, "立即生效", "Immediately"));
        let large_requests = setting_switch(parent, &compression, name);
        large_requests.set_selected(true);
        large_requests.set_tooltip(help);

        let editor = Self {
            text,
            parent: *parent,
            summary,
            fields,
            setup,
            window,
            compact,
            efforts,
            hint,
            alert,
            save,
            reload,
            large_requests,
            state: Default::default(),
        };
        let toggle = editor.clone();
        summary.on_click(move |_| {
            toggle.set_expanded(!fields.is_shown());
        });
        for item in efforts {
            let editor = editor.clone();
            item.on_toggled(move |_| editor.refresh_controls());
        }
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
            reload_editor.window.set_focus();
        });
        editor.refresh_controls();
        editor
    }

    fn set_expanded(&self, open: bool) {
        use crate::gui::visual::Icon;
        self.fields.show(open);
        self.summary.set_icon(if open {
            Icon::ChevronDown
        } else {
            Icon::Chevron
        });
        self.refresh_controls();
        super::super::client_header::relayout_settings(self.parent);
    }

    #[cfg(all(test, windows))]
    pub(super) fn review_access(&self, snap: &impl Fn(&str, i32, i32)) {
        use crate::gui::native_model_review::click;
        assert!(!self.fields.is_shown());
        click(&self.summary);
        self.window.set_value("256000");
        self.compact.set_value("200000");
        self.efforts[5].set_value(false);
        self.refresh_controls();
        assert!(self.save.is_enabled() && !self.setup.is_primary());
        snap("draft", 1169, 940);
        assert_eq!(self.window.get_position().y, self.compact.get_position().y);
        assert!(
            self.window.get_position().x + self.window.get_size().width
                < self.compact.get_position().x
        );
        assert!(self.summary.get_label().contains("256,000 Token"));
        click(&self.summary);
        assert!(self.summary.get_label().contains("未保存") && self.setup.is_primary());
        snap("collapsed", 940, 760);
        self.sync(Some(&ContextSettingsStatus {
            config_path: "synthetic/config.toml".into(),
            settings: Some(ContextSettings {
                model_context_window: Some(128000),
                ..Default::default()
            }),
            error: None,
        }));
        click(&self.summary);
        assert!(self.reload.is_shown() && !self.save.is_shown());
        assert_eq!(self.window.get_value(), "256000");
        snap("conflict", 900, 970);
    }

    pub(super) fn enable(&self, enabled: bool) {
        self.state.borrow_mut().enabled = enabled;
        self.refresh_controls();
    }

    pub(super) fn sync_large_requests(&self, enabled: bool) {
        let mut state = self.state.borrow_mut();
        if !state.saving_large_requests {
            state.large_requests = Some(enabled);
            self.large_requests.set_selected(enabled);
            self.large_requests.enable(state.enabled);
        }
    }

    pub(super) fn finish_large_requests(&self, result: Result<bool, String>, frame: &Frame) {
        let mut state = self.state.borrow_mut();
        state.saving_large_requests = false;
        if let Ok(enabled) = &result {
            state.large_requests = Some(*enabled);
        }
        self.large_requests
            .set_selected(state.large_requests.unwrap_or(true));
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
            .and_then(|s| s.settings.as_ref().map(|v| (s, v)))
        else {
            return;
        };
        if state.base.as_ref().is_some_and(|(path, current)| {
            path == &latest.config_path && current == settings && !self.has_draft(state)
        }) {
            return;
        }
        self.window
            .change_value(&token_text(settings.model_context_window));
        self.compact
            .change_value(&token_text(settings.model_auto_compact_token_limit));
        for (item, key) in self.efforts.iter().zip(MODEL_REASONING_EFFORTS) {
            item.set_value(
                settings
                    .enabled_reasoning_efforts
                    .iter()
                    .any(|level| level == *key),
            );
        }
        state.base = Some((latest.config_path.clone(), settings.clone()));
        state.saved = false;
    }

    fn selected_efforts(&self) -> Vec<String> {
        self.efforts
            .iter()
            .zip(MODEL_REASONING_EFFORTS)
            .filter(|(item, _)| item.get_value())
            .map(|(_, key)| key.to_string())
            .collect()
    }

    fn inputs(&self) -> anyhow::Result<ContextSettings> {
        ContextSettings::from_inputs(
            &self.window.get_value(),
            &self.compact.get_value(),
            self.selected_efforts(),
        )
    }

    fn has_draft(&self, state: &State) -> bool {
        state
            .base
            .as_ref()
            .is_some_and(|(_, settings)| self.inputs().as_ref().ok() != Some(settings))
    }

    fn fresh(state: &State) -> bool {
        state
            .base
            .as_ref()
            .zip(state.latest.as_ref())
            .is_some_and(|((path, settings), latest)| {
                path == &latest.config_path && Some(settings) == latest.settings.as_ref()
            })
    }

    fn refresh_controls(&self) {
        let state = self.state.borrow();
        let current = state.latest.as_ref().and_then(|s| s.settings.as_ref());
        let available = state.enabled && !state.busy && current.is_some();
        let conflict = current.is_some() && state.base.is_some() && !Self::fresh(&state);
        self.window.enable(available);
        self.compact.enable(available);
        for item in self.efforts {
            item.enable(available);
        }
        let input = self.inputs().ok();
        let dirty = state
            .base
            .as_ref()
            .is_some_and(|(_, original)| input.as_ref() != Some(original));
        let empty = input
            .as_ref()
            .is_some_and(|v| v.enabled_reasoning_efforts.is_empty());
        let show_save = dirty && !conflict;
        let can_save = show_save && available && input.is_some() && !empty;
        let mut resize = self.save.is_shown() != show_save || self.reload.is_shown() != conflict;
        self.save.show(show_save);
        self.save.enable(can_save);
        self.reload.show(conflict);
        self.reload.enable(available && conflict);
        self.setup
            .set_primary(!(self.fields.is_shown() && can_save));
        self.large_requests.enable(
            state.enabled && state.large_requests.is_some() && !state.saving_large_requests,
        );

        let error = state.latest.as_ref().and_then(|s| s.error.as_deref());
        let warning = if let Some(error) = error {
            error
        } else if conflict {
            tr(
                self.text,
                "磁盘配置已更新，草稿已保留。载入将放弃本次修改。",
                "Settings changed on disk. Loading discards this draft.",
            )
        } else if input.is_none() {
            tr(
                self.text,
                "请输入正整数，或留空沿用模型默认值。",
                "Enter a positive integer, or leave blank for the default.",
            )
        } else if empty {
            tr(
                self.text,
                "请至少选择一种思考强度。",
                "Choose at least one reasoning level.",
            )
        } else {
            ""
        };
        let show_alert = !warning.is_empty();
        resize |= self.alert.is_shown() != show_alert;
        self.alert.show(show_alert);
        if self.alert.get_label() != warning {
            self.alert.set_label(warning);
            self.alert.set_tooltip(warning);
        }
        let message = if state.busy {
            tr(self.text, "正在保存…", "Saving…")
        } else if state.saved && !dirty {
            tr(
                self.text,
                "已保存，重启客户端后生效。",
                "Saved. Restart the client to apply.",
            )
        } else {
            tr(
                self.text,
                "保存并重启客户端后生效",
                "Save and restart the client to apply",
            )
        };
        if self.hint.get_label() != message {
            self.hint.set_label(message);
            self.hint.set_tooltip(message);
            self.hint.set_foreground_color(theme::theme().ink_muted);
        }
        let details = if current.is_none() && !dirty {
            tr(self.text, "暂未读取", "Not loaded").to_owned()
        } else if let Some(settings) = input {
            let size = match (
                settings.model_context_window,
                settings.model_auto_compact_token_limit,
            ) {
                (Some(n), _) => {
                    let mut digits = n.to_string();
                    for at in (1..digits.len()).rev().skip(2).step_by(3) {
                        digits.insert(at, ',');
                    }
                    format!("{digits} Token")
                }
                (_, Some(_)) => tr(self.text, "自定阈值", "Custom threshold").to_owned(),
                _ => tr(self.text, "模型默认", "Model default").to_owned(),
            };
            let count = settings.enabled_reasoning_efforts.len();
            format!("{size} · {count} {}", tr(self.text, "档", "levels"))
        } else {
            tr(self.text, "请检查输入", "Check input").to_owned()
        };
        let flag = if conflict {
            tr(self.text, "磁盘有更新", "Disk changed")
        } else if dirty {
            tr(self.text, "未保存", "Unsaved")
        } else if state.saved {
            tr(self.text, "待重启", "Restart required")
        } else {
            ""
        };
        let title = tr(self.text, "客户端上下文与思考强度", "Context and reasoning");
        let summary = format!("{title}\t{details}\t{flag}");
        if self.summary.get_label() != summary {
            self.summary.set_label(&summary);
            self.summary.set_tooltip(summary.replace('\t', " ").trim());
        }
        if resize && self.fields.is_shown() {
            self.fields.layout();
            super::super::client_header::relayout_settings(self.parent);
        }
    }

    pub(super) fn finish(&self, result: Result<ContextSettings, String>, frame: &Frame) {
        let mut state = self.state.borrow_mut();
        state.busy = false;
        if let Ok(settings) = &result
            && let Some((path, _)) = &state.base
        {
            state.latest = Some(ContextSettingsStatus {
                config_path: path.clone(),
                settings: Some(settings.clone()),
                error: None,
            });
            self.load_latest(&mut state);
            state.saved = true;
        }
        drop(state);
        if let Err(error) = result {
            self.refresh_controls();
            show_error(frame, &error);
        } else {
            self.set_expanded(false);
        }
    }
}

fn token_text(tokens: Option<i64>) -> String {
    tokens.map_or_else(String::new, |value| value.to_string())
}

#[cfg(all(test, windows))]
#[test]
fn native_effort_editor_preserves_drafts_and_handles_external_edits() {
    use crate::gui::{
        native_model_review::{capture, click},
        visual,
    };
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().build();
        frame.set_font(&theme::font(theme::TextRole::Body));
        frame.set_client_size(visual::dip_size(&frame, 650, 360));
        let panel = Panel::builder(&frame).build();
        panel.set_background_color(theme::theme().bg_card);
        let section = BoxSizer::builder(Orientation::Vertical).build();
        let setup = Button::builder(&panel)
            .with_label("更新 Codex 配置")
            .build();
        setup.hide();
        let editor = Editor::new(&panel, &section, GuiText::new(GuiLocale::ZhCn), setup);
        panel.set_sizer(section, false);
        let root = BoxSizer::builder(Orientation::Vertical).build();
        root.add(&panel, 1, SizerFlag::Expand, 0);
        frame.set_sizer(root, false);
        let status = |levels: &[&str]| ContextSettingsStatus {
            config_path: "synthetic/config.toml".into(),
            settings: Some(
                ContextSettings::from_inputs(
                    "256000",
                    "200000",
                    levels.iter().map(|s| s.to_string()).collect(),
                )
                .unwrap(),
            ),
            error: None,
        };
        editor.enable(true);
        editor.sync_large_requests(true);
        let current = status(MODEL_REASONING_EFFORTS);
        editor.sync(Some(&current));
        frame.layout();
        panel.layout();
        assert!(!frame.is_shown());
        assert!(!editor.fields.is_shown());
        assert!(editor.summary.get_label().contains("6 档"));
        click(&editor.summary);
        assert!(editor.fields.is_shown());
        assert!(!editor.reload.is_shown() && !editor.save.is_shown());
        assert!(editor.hint.get_label().contains("重启"));
        assert_eq!(editor.selected_efforts(), MODEL_REASONING_EFFORTS);
        assert!(!editor.save.is_enabled());
        assert_eq!(editor.window.get_value(), "256000");
        editor.sync_large_requests(false);
        assert!(!editor.large_requests.selected());
        assert!(!editor.save.is_enabled());
        editor.compact.set_value("150000");
        editor.sync_large_requests(true);
        assert_eq!(editor.compact.get_value(), "150000");
        assert!(editor.save.is_shown() && editor.save.is_enabled() && editor.save.is_primary());
        assert!(!setup.is_primary());
        click(&editor.summary);
        assert!(!editor.fields.is_shown() && editor.summary.get_label().contains("未保存"));
        assert!(setup.is_primary());
        editor.sync(Some(&current));
        capture(&panel, "codex-efforts-collapsed-draft");
        click(&editor.summary);
        assert_eq!(editor.compact.get_value(), "150000");
        editor.compact.set_value("-1");
        assert!(!editor.save.is_enabled() && editor.alert.get_label().contains("正整数"));
        editor.compact.set_value("200000");
        assert!(!editor.save.is_shown() && !editor.save.is_enabled());
        let first = editor.efforts.first().unwrap();
        let last = editor.efforts.last().unwrap();
        assert!(
            first.get_position().y
                >= editor.compact.get_position().y + editor.compact.get_size().height
        );
        assert!(last.get_position().x + last.get_size().width <= panel.get_size().width);
        for pair in editor.efforts.windows(2) {
            assert!(
                pair[0].get_position().x + pair[0].get_size().width <= pair[1].get_position().x
            );
        }
        capture(&panel, "codex-efforts");
        for (i, item) in editor.efforts.iter().enumerate() {
            item.set_value(matches!(i, 0 | 2 | 4));
        }
        editor.sync(Some(&current));
        assert!(editor.save.is_enabled());
        assert_eq!(editor.selected_efforts(), ["low", "high", "max"]);
        capture(&panel, "codex-efforts-subset");
        editor.sync(Some(&status(&["medium", "high"])));
        assert_eq!(editor.selected_efforts(), ["low", "high", "max"]);
        assert!(!editor.save.is_shown() && editor.reload.is_shown() && editor.reload.is_enabled());
        assert!(editor.alert.get_label().contains("放弃"));
        capture(&panel, "codex-efforts-conflict");
        click(&editor.reload);
        assert!(!editor.reload.is_shown() && !editor.save.is_shown());
        assert_eq!(editor.selected_efforts(), ["medium", "high"]);
        for item in editor.efforts {
            item.set_value(false);
        }
        editor.refresh_controls();
        assert!(!editor.save.is_enabled());
        assert!(editor.alert.get_label().contains("至少"));
        editor.finish(Ok(current.settings.unwrap()), &frame);
        assert!(editor.hint.get_label().starts_with("已保存"));
        assert!(!editor.fields.is_shown() && editor.summary.get_label().contains("待重启"));
        assert_eq!(editor.selected_efforts(), MODEL_REASONING_EFFORTS);
        frame.destroy();
    })
    .unwrap();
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
        let settings = match editor.inputs() {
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
    let switch = editor.large_requests;
    let (api, frame, refresh, tx, in_flight) = (
        api.clone(),
        *frame,
        refresh.clone(),
        tx.clone(),
        in_flight.clone(),
    );
    switch.on_click(move |_| {
        let enabled = switch.selected();
        let state = editor.state.borrow();
        let Some(previous) = state.large_requests else {
            return;
        };
        if state.saving_large_requests || in_flight.swap(true, Ordering::SeqCst) {
            switch.set_selected(previous);
            return;
        }
        drop(state);
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            switch.set_selected(previous);
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        editor.state.borrow_mut().saving_large_requests = true;
        switch.enable(false);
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
