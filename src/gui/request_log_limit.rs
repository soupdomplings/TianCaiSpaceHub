//! Hub-wide log retention, edited in Settings and committed explicitly.
use std::{cell::Cell, rc::Rc, thread};

use tokio::sync::mpsc::UnboundedSender;
use wxdragon::prelude::*;

use super::{
    AiGwActionResult, ApiClient, GuiMessage,
    controls::{Button, ButtonKind, Choice, TextCtrl},
    text::{GuiLocale, GuiText},
    theme,
};
use crate::{
    ai_gateway::request_log::retention::Usage,
    config::{LogPolicies, LogPolicy},
};

fn tr(text: GuiText, zh: &'static str, en: &'static str) -> &'static str {
    match text.locale {
        GuiLocale::ZhCn => zh,
        GuiLocale::EnUs => en,
    }
}

fn amount(raw: &str) -> Option<u32> {
    let raw = raw.trim();
    if !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok().filter(|n| *n > 0)
}

fn size(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= 1024 * MB {
        format!("{:.2} GB", bytes as f64 / (1024 * MB) as f64)
    } else if bytes >= MB {
        format!("{} MB", bytes / MB)
    } else if bytes > 0 {
        "<1 MB".into()
    } else {
        "0 MB".into()
    }
}

#[derive(Default, Clone, Copy)]
struct State {
    base: Option<LogPolicies>,
    latest: Option<LogPolicies>,
    saving: bool,
}

#[derive(Clone)]
pub(super) struct Picker {
    pub(super) requests: PolicyRow,
    pub(super) runtime: PolicyRow,
    pub(super) save: Button,
    pub(super) reload: Button,
    pub(super) usage: StaticText,
    hint: StaticText,
    page: ScrolledWindow,
    text: GuiText,
    state: Rc<Cell<State>>,
}

#[derive(Clone, Copy)]
pub(super) struct PolicyRow {
    pub(super) choice: Choice,
    pub(super) days: TextCtrl,
    pub(super) mb: TextCtrl,
    unit: StaticText,
}

impl PolicyRow {
    fn new(parent: &Panel, body: &BoxSizer, text: GuiText, title: &str) -> Self {
        let spacing = parent.from_dip(theme::SPACE_SM);
        let label = |value: &str| {
            let field = StaticText::builder(parent).with_label(value).build();
            field.set_foreground_color(theme::theme().ink_primary);
            field
        };
        let mode = label(title);
        mode.set_min_size(Size::new(parent.from_dip(100), -1));
        let choice = Choice::builder(parent)
            .with_size(Size::new(112, theme::CONTROL_HEIGHT))
            .with_choices(vec![
                tr(text, "按时间", "By age").into(),
                tr(text, "按大小", "By size").into(),
                tr(text, "关闭", "Off").into(),
            ])
            .with_selection(0)
            .build();
        choice.set_name(&format!("{title} · {}", tr(text, "自动清理", "Auto-clean")));
        choice.set_tooltip(text.request_log_limit_help());
        let days = TextCtrl::builder(parent).with_value("3").build();
        let mb = TextCtrl::builder(parent).with_value("1024").build();
        for (input, name) in [
            (days, tr(text, "保留天数", "Days to keep")),
            (mb, tr(text, "大小上限（MB）", "Size limit (MB)")),
        ] {
            input.set_min_size(Size::new(parent.from_dip(100), -1));
            input.set_name(&format!("{title} · {name}"));
            input.set_tooltip(name);
        }
        let unit = label(tr(text, "天", "days"));
        let row = WrapSizer::builder(Orientation::Horizontal)
            .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
            .build();
        let aligned = SizerFlag::AlignCenterVertical;
        let gap = aligned | SizerFlag::Right | SizerFlag::Bottom;
        let modes = BoxSizer::builder(Orientation::Horizontal).build();
        modes.add(&mode, 0, aligned | SizerFlag::Right, spacing);
        modes.add(&choice, 0, aligned, 0);
        row.add_sizer(&modes, 0, gap, spacing);
        // Keep each mode's draft, and wrap the number and unit together.
        let value = BoxSizer::builder(Orientation::Horizontal).build();
        for input in [days, mb] {
            value.add(&input, 0, aligned | SizerFlag::Right, spacing);
        }
        value.add(&unit, 0, aligned, 0);
        row.add_sizer(&value, 0, gap, spacing);
        body.add_sizer(&row, 0, SizerFlag::Expand, 0);
        Self {
            choice,
            days,
            mb,
            unit,
        }
    }

    fn draft(&self) -> Option<LogPolicy> {
        match self.choice.get_selection()? {
            0 => amount(&self.days.get_value()).map(LogPolicy::Days),
            1 => amount(&self.mb.get_value()).map(LogPolicy::Size),
            2 => Some(LogPolicy::Off),
            _ => None,
        }
    }

    fn load(&self, policy: LogPolicy) {
        self.choice.set_selection(match policy {
            LogPolicy::Days(n) => {
                self.days.change_value(&n.to_string());
                0
            }
            LogPolicy::Size(n) => {
                self.mb.change_value(&n.to_string());
                1
            }
            LogPolicy::Off => 2,
        });
    }

    fn refresh(&self, enabled: bool, text: GuiText) -> bool {
        let mode = self.choice.get_selection();
        let changed =
            self.days.is_shown() != (mode == Some(0)) || self.mb.is_shown() != (mode == Some(1));
        self.choice.enable(enabled);
        self.days.show(mode == Some(0));
        self.mb.show(mode == Some(1));
        self.days.enable(enabled);
        self.mb.enable(enabled);
        self.unit.show(mode != Some(2));
        self.unit.set_label(if mode == Some(0) {
            tr(text, "天", "days")
        } else {
            "MB"
        });
        changed
    }
}

impl Picker {
    pub(super) fn new(
        page: ScrolledWindow,
        parent: &Panel,
        body: &BoxSizer,
        text: GuiText,
        api: ApiClient,
        tx: UnboundedSender<GuiMessage>,
    ) -> Self {
        let spacing = parent.from_dip(theme::SPACE_SM);
        let usage = StaticText::builder(parent)
            .with_label(tr(text, "日志占用：—", "Log storage: —"))
            .build();
        usage.set_font(&theme::font(theme::TextRole::Body));
        usage.set_foreground_color(theme::theme().ink_secondary);
        body.add(&usage, 0, SizerFlag::Expand | SizerFlag::Bottom, spacing);
        let requests = PolicyRow::new(parent, body, text, tr(text, "请求日志", "Requests"));
        let runtime = PolicyRow::new(parent, body, text, tr(text, "运行日志", "Runtime"));
        let save = Button::builder(parent)
            .with_label(tr(text, "保存", "Save"))
            .with_kind(ButtonKind::Primary)
            .build();
        let reload = Button::builder(parent)
            .with_label(tr(text, "载入最新设置", "Reload"))
            .with_kind(ButtonKind::Ghost)
            .build();
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let gap = SizerFlag::AlignCenterVertical | SizerFlag::Right | SizerFlag::Bottom;
        row.add(&save, 0, gap, spacing);
        row.add(&reload, 0, gap, spacing);
        body.add_sizer(&row, 0, SizerFlag::Expand, 0);
        let hint = StaticText::builder(parent).with_label("").build();
        hint.set_font(&theme::font(theme::TextRole::Caption));
        body.add(&hint, 0, SizerFlag::Expand, 0);
        let picker = Self {
            requests,
            runtime,
            save,
            reload,
            usage,
            hint,
            page,
            text,
            state: Default::default(),
        };
        for row in [requests, runtime] {
            let view = picker.clone();
            row.choice.on_selection_changed(move |_| view.refresh());
            for input in [row.days, row.mb] {
                let view = picker.clone();
                input.on_text_changed(move |_| view.refresh());
            }
        }
        let view = picker.clone();
        reload.on_click(move |_| {
            if let Some(current) = view.state.get().latest {
                view.load(current);
            }
        });
        let view = picker.clone();
        save.on_click(move |_| {
            let state = view.state.get();
            let (Some(previous), Some(next)) = (state.base, view.draft()) else {
                return;
            };
            if state.saving || state.latest != Some(previous) || previous == next {
                return;
            }
            view.state.set(State {
                saving: true,
                ..state
            });
            view.refresh();
            let (api, tx) = (api.clone(), tx.clone());
            thread::spawn(move || {
                let result = save_policy(&api, text, previous, next);
                let _ = tx.send(GuiMessage::AiGwAction(AiGwActionResult::RequestLogLimit(
                    result,
                )));
                wxdragon::wake_up_idle();
            });
        });
        picker.refresh();
        picker
    }

    pub(super) fn show_usage(&self, usage: Option<Usage>) {
        let label = match usage {
            None => tr(self.text, "日志占用：—", "Log storage: —").into(),
            Some(usage) => {
                let total = size(usage.database.saturating_add(usage.runtime));
                let db = size(usage.database);
                let runtime = size(usage.runtime);
                match self.text.locale {
                    GuiLocale::ZhCn => format!("合计 {total}   ·   请求 {db}   ·   运行 {runtime}"),
                    GuiLocale::EnUs => {
                        format!("Total {total}   ·   Requests {db}   ·   Runtime {runtime}")
                    }
                }
            }
        };
        if self.usage.get_label() != label {
            self.usage.set_label(&label);
            self.usage.set_tooltip(&label);
        }
    }

    pub(super) fn draft(&self) -> Option<LogPolicies> {
        Some(LogPolicies {
            requests: self.requests.draft()?,
            runtime: self.runtime.draft()?,
        })
    }

    pub(super) fn sync(&self, current: Option<LogPolicies>) {
        let state = self.state.get();
        if state.saving || state.latest == current {
            return;
        }
        if let Some(policy) = current
            && (state.base.is_none() || self.draft() == state.base || self.draft() == current)
        {
            self.load(policy);
            return;
        }
        self.state.set(State {
            latest: current,
            ..state
        });
        self.refresh();
    }

    pub(super) fn load(&self, policy: LogPolicies) {
        self.state.set(State {
            base: Some(policy),
            latest: Some(policy),
            saving: false,
        });
        self.requests.load(policy.requests);
        self.runtime.load(policy.runtime);
        self.refresh();
    }

    pub(super) fn finish(&self, saved: Option<LogPolicies>) {
        if let Some(policy) = saved {
            self.load(policy);
        } else {
            // Retain the failed draft, but wait for the fresh dashboard before retrying.
            self.state.set(State {
                saving: false,
                latest: None,
                ..self.state.get()
            });
            self.refresh();
        }
    }

    fn refresh(&self) {
        let state = self.state.get();
        let enabled = state.latest.is_some() && !state.saving;
        let conflict = enabled && state.base != state.latest;
        let draft = self.draft();
        let text = self.text;
        let request_changed = self.requests.refresh(enabled, text);
        let runtime_changed = self.runtime.refresh(enabled, text);
        self.reload.show(conflict);
        self.save
            .enable(enabled && !conflict && draft.is_some() && draft != state.base);
        let hint = if state.saving {
            tr(text, "正在保存…", "Saving…")
        } else if conflict {
            tr(
                text,
                "清理规则已在其他位置更改，请载入最新设置。",
                "The policy changed elsewhere. Reload before editing.",
            )
        } else if state.latest.is_none() {
            tr(text, "等待本地服务连接…", "Waiting for the local service…")
        } else if draft.is_none() {
            tr(
                text,
                "请输入大于 0 的整数。",
                "Enter a positive whole number.",
            )
        } else if draft.is_some_and(|v| v.requests == LogPolicy::Off) {
            tr(
                text,
                "两类日志单独清理，保存后生效。",
                "Each log type has its own rule. Save to apply.",
            )
        } else {
            tr(
                text,
                "两类日志单独清理，保存后生效。\n删除请求日志会减少本地用量统计。",
                "Each log type has its own rule. Save to apply.\nRemoving requests reduces local usage totals.",
            )
        };
        if !request_changed && !runtime_changed && self.hint.get_label() == hint {
            return;
        }
        self.hint.set_label(hint);
        self.hint
            .set_foreground_color(if conflict || (enabled && draft.is_none()) {
                theme::theme().error
            } else {
                theme::theme().ink_secondary
            });
        self.hint.wrap(self.page.from_dip(330));
        if self.page.get_sizer().is_some() {
            self.page.layout();
            self.page.fit_inside();
        }
    }
}

fn save_policy(
    api: &ApiClient,
    text: GuiText,
    previous: LogPolicies,
    next: LogPolicies,
) -> Result<LogPolicies, String> {
    let mut config = api.get_app_config()?;
    let current = config.log_policy();
    if current == next {
        return Ok(next);
    }
    if current != previous {
        return Err(tr(
            text,
            "清理规则已更改，请核对最新设置。",
            "The cleanup policy has changed. Check the latest settings.",
        )
        .into());
    }
    config.set_log_policy(next);
    api.save_app_config(&config)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_log_limits_accept_positive_whole_numbers_without_truncation() {
        assert_eq!(amount(" 1536 "), Some(1536));
        assert_eq!(amount("14"), Some(14));
        assert_eq!(amount("4294967295"), Some(u32::MAX));
        for raw in ["", "0", "-3", "1.5", "3 days", "10 MB", "4294967296"] {
            assert_eq!(amount(raw), None, "{raw}");
        }
    }
}
