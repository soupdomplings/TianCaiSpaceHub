use super::*;
use crate::ai_gateway::predictions::{self as gateway, Settings};

#[derive(Clone, Default, PartialEq)]
pub(in crate::gui) struct Selection {
    settings: Settings,
    models: Vec<gateway::Choice>,
    efforts: Vec<String>,
}

impl Selection {
    fn read(gw: &AiGatewayConfig) -> Self {
        Self {
            settings: gw.codex_predictions.clone(),
            models: gateway::choices(gw),
            efforts: gw.codex_predictions.efforts(gw),
        }
    }

    fn model_index(&self) -> Option<usize> {
        if self.settings.follows_thread() {
            return Some(0);
        }
        self.models
            .iter()
            .position(|c| c.model == self.settings.model && c.provider == self.settings.provider)
            .map(|i| i + 1)
    }

    fn effort_index(&self) -> Option<usize> {
        self.settings
            .reasoning_effort
            .as_ref()
            .map_or(Some(0), |effort| {
                self.efforts.iter().position(|e| e == effort).map(|i| i + 1)
            })
    }
}

#[derive(Clone)]
pub(super) struct Picker {
    text: GuiText,
    toggle: Button,
    model: Choice,
    effort: Choice,
    saved: Rc<RefCell<Selection>>,
    busy: Rc<Cell<bool>>,
}

impl Picker {
    pub(super) fn new(parent: &Panel, section: &BoxSizer, text: GuiText) -> Self {
        let row = entry(parent, section, 54);
        let title = tr(text, "显示预测消息", "Show predictions");
        setting_name(
            parent,
            &row,
            text,
            title,
            tr(
                text,
                "开启后请重新增强启动。客户端在本机对话回复完成或恢复会话时，用当前有效上下文预测下一条消息。所选渠道可能收到较早的消息、压缩内容和工具结果，可能额外计费。按 Tab 填入，不自动发送。客户端「常规 → 编辑器」也可关闭。",
                "Relaunch with Enhanced Launch. After a reply or when resuming a local chat, the selected channel may receive earlier messages, compacted context and tool results. Extra charges may apply. Tab inserts a draft without sending. You can also turn this off under General → Composer.",
            ),
        );
        effect(
            parent,
            &row,
            tr(
                text,
                "使用当前会话上下文 · 可能额外消耗额度",
                "Uses chat context · Extra usage may apply",
            ),
        );
        let toggle = setting_switch(parent, &row, title);
        let row = entry(parent, section, 52);
        setting_name(
            parent,
            &row,
            text,
            tr(text, "预测模型", "Prediction model"),
            tr(
                text,
                "默认跟随主对话的模型、渠道和推理强度。可单独指定推理强度，或选择已保存的模型和渠道。切换模型后强度恢复跟随。指定其他渠道时，该渠道会收到当前会话上下文。设置不可用时暂停预测。",
                "By default, predictions inherit the current model, channel and reasoning. Override reasoning separately or choose a saved model and channel. Changing models resets reasoning to follow the chat. The selected channel receives the chat context. Unavailable settings pause predictions.",
            ),
        );
        row.add_stretch_spacer(1);
        let model = Choice::builder(parent)
            .with_size(Size::new(330, 36))
            .build();
        row.add(&model, 0, SizerFlag::AlignCenterVertical, 0);
        let label = StaticText::builder(parent)
            .with_label(tr(text, "推理强度", "Reasoning"))
            .build();
        label.set_foreground_color(theme::theme().ink_secondary);
        row.add(
            &label,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left | SizerFlag::Right,
            parent.from_dip(12),
        );
        let effort = Choice::builder(parent)
            .with_size(Size::new(155, 36))
            .build();
        row.add(&effort, 0, SizerFlag::AlignCenterVertical, 0);
        let picker = Self {
            text,
            toggle,
            model,
            effort,
            saved: Default::default(),
            busy: Default::default(),
        };
        picker.render();
        picker.enable(false);
        picker
    }

    fn render(&self) {
        let saved = self.saved.borrow();
        let text = self.text;
        let selected = saved.model_index();
        self.toggle.set_selected(saved.settings.enabled);
        self.model.clear();
        self.model.append(if saved.models.is_empty() {
            tr(
                text,
                "请先在「模型」页保存对话模型",
                "Save a chat model first",
            )
        } else {
            tr(
                text,
                "跟随主对话模型和渠道",
                "Use current model and channel",
            )
        });
        for item in &saved.models {
            self.model
                .append(&format!("{} · {}", item.model, item.provider));
        }
        let index = selected.unwrap_or_else(|| {
            self.model.append(tr(
                text,
                "模型或渠道不可用，请重选",
                "Model unavailable · Reselect",
            ));
            saved.models.len() + 1
        });
        self.model.set_selection(index as u32);
        self.effort.clear();
        self.effort
            .append(tr(text, "跟随主对话", "Use chat setting"));
        for key in &saved.efforts {
            self.effort.append(match key.as_str() {
                "none" => tr(text, "关闭", "None"),
                "minimal" => tr(text, "最低", "Minimal"),
                "low" => tr(text, "低", "Low"),
                "medium" => tr(text, "中", "Medium"),
                "high" => tr(text, "高", "High"),
                "xhigh" => tr(text, "特高", "XHigh"),
                "max" => "Max",
                "ultra" => "Ultra",
                _ => key,
            });
        }
        let index = saved.effort_index().unwrap_or_else(|| {
            self.effort.append(tr(text, "档位不可用", "Unavailable"));
            saved.efforts.len() + 1
        });
        self.effort.set_selection(index as u32);
    }

    pub(super) fn enable(&self, ready: bool) {
        let can_edit = ready && !self.busy.get();
        let saved = self.saved.borrow();
        let selected = !saved.models.is_empty() && saved.model_index().is_some();
        self.toggle.enable(
            can_edit && (saved.settings.enabled || (selected && saved.effort_index().is_some())),
        );
        self.model.enable(can_edit && !saved.models.is_empty());
        self.effort.enable(
            can_edit
                && selected
                && (!saved.efforts.is_empty() || saved.settings.reasoning_effort.is_some()),
        );
    }

    pub(super) fn sync(&self, config: &AiGatewayConfig, ready: bool) {
        if self.busy.get() {
            return;
        }
        let next = Selection::read(config);
        if next != *self.saved.borrow() {
            self.saved.replace(next);
            self.render();
        }
        self.enable(ready);
    }

    pub(super) fn finish(&self, result: Result<Selection, String>, frame: &Frame, ready: bool) {
        self.busy.set(false);
        match result {
            Ok(next) => {
                let started = next.settings.enabled && !self.saved.borrow().settings.enabled;
                self.saved.replace(next);
                show_info(
                    frame,
                    if started {
                        tr(
                            self.text,
                            "已开启预测，请完全退出客户端后重新增强启动。",
                            "Predictions on. Quit the client and use Enhanced Launch.",
                        )
                    } else {
                        tr(self.text, "已保存预测设置", "Prediction settings saved")
                    },
                );
            }
            Err(err) => show_error(frame, &err),
        }
        self.render();
        self.enable(ready);
    }

    fn selected(&self) -> Option<Settings> {
        let saved = self.saved.borrow();
        let mut next = saved.settings.clone();
        next.enabled = self.toggle.selected();
        let index = self.model.get_selection()? as usize;
        if index != saved.model_index().unwrap_or(saved.models.len() + 1) {
            if index == 0 {
                next.model.clear();
                next.provider.clear();
            } else {
                let item = saved.models.get(index - 1)?;
                next.model = item.model.clone();
                next.provider = item.provider.clone();
            }
            next.reasoning_effort = None;
        } else if next.enabled == saved.settings.enabled {
            next.reasoning_effort = match self.effort.get_selection()? {
                0 => None,
                i => Some(saved.efforts.get(i as usize - 1)?.clone()),
            };
        }
        (next != saved.settings).then_some(next)
    }
}

pub(super) fn bind(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    tx: &UnboundedSender<crate::gui::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let Some(picker) = tab.predictions.clone() else {
        return;
    };
    let (model, effort, toggle) = (picker.model, picker.effort, picker.toggle);
    let (api, frame, refresh, tx, in_flight) = (
        api.clone(),
        *frame,
        refresh.clone(),
        tx.clone(),
        in_flight.clone(),
    );
    let save = Rc::new(move || {
        let Some(next) = picker.selected() else {
            picker.render();
            return;
        };
        if picker.busy.get() || in_flight.swap(true, Ordering::SeqCst) {
            picker.render();
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            picker.render();
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        picker.busy.set(true);
        picker.enable(false);
        let expected = picker.saved.borrow().settings.clone();
        let (api, tx, in_flight, text) = (api.clone(), tx.clone(), in_flight.clone(), picker.text);
        thread::spawn(move || {
            let result = (|| {
                let mut config = api.get_app_config()?;
                let gw = &mut config.ai_gateway;
                if gw.codex_predictions != expected {
                    return Err(tr(
                        text,
                        "预测设置已在其他位置更改，请重新选择。",
                        "Prediction settings changed elsewhere. Select again.",
                    )
                    .into());
                }
                let disabling = expected.enabled && !next.enabled;
                if !disabling && (!next.available(gw) || (next.enabled && !gw.enabled)) {
                    return Err(tr(
                        text,
                        "预测模型、渠道或推理强度不可用，请重新选择。",
                        "Prediction model, channel or reasoning level unavailable. Select again.",
                    )
                    .into());
                }
                gw.codex_predictions = next;
                let updated = Selection::read(gw);
                api.save_app_config(&config)?;
                Ok(updated)
            })();
            in_flight.store(false, Ordering::SeqCst);
            let _ = tx.send(crate::gui::GuiMessage::CodexAction(
                CodexActionResult::Predictions(result),
            ));
            wxdragon::wake_up_idle();
        });
    });
    for field in [model, effort] {
        let save = save.clone();
        field.on_selection_changed(move |_| save());
    }
    toggle.on_click(move |_| save());
}

#[cfg(all(test, windows))]
#[test]
fn picker_resets_effort_on_route_change_and_can_turn_off_an_unavailable_choice() {
    use crate::ai_gateway::config::ProviderConfig;
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().build();
        let panel = Panel::builder(&frame).build();
        let rows = BoxSizer::builder(Orientation::Vertical).build();
        let text = GuiText::new(crate::gui::text::GuiLocale::ZhCn);
        let picker = Picker::new(&panel, &rows, text);
        let mut gw = AiGatewayConfig::default();
        picker.sync(&gw, true);
        assert!(!picker.toggle.is_enabled());
        let model = "gpt-6.3-astra";
        gw.codex_visible_models = vec![model.into()];
        gw.providers = ["alpha", "beta"]
            .map(|name| ProviderConfig {
                name: name.into(),
                models: vec![model.into()],
                ..Default::default()
            })
            .into();
        picker.sync(&gw, true);
        assert!(picker.toggle.is_enabled() && picker.effort.is_enabled());
        assert_eq!(picker.model.get_selection(), Some(0));
        picker.effort.set_selection(1);
        let next = picker.selected().unwrap();
        assert!(next.follows_thread() && next.reasoning_effort.is_some());
        gw.codex_predictions = Settings {
            enabled: true,
            model: model.into(),
            provider: "alpha".into(),
            reasoning_effort: Some("low".into()),
        };
        picker.sync(&gw, true);
        assert!(picker.toggle.selected() && picker.effort.is_enabled());
        picker.model.set_selection(2);
        let next = picker.selected().unwrap();
        assert_eq!(next.provider, "beta");
        assert!(next.enabled && next.reasoning_effort.is_none());
        picker.model.set_selection(0);
        let next = picker.selected().unwrap();
        assert!(next.follows_thread() && next.reasoning_effort.is_none());
        gw.providers.clear();
        picker.sync(&gw, true);
        assert!(!picker.model.is_enabled() && picker.toggle.is_enabled());
        picker.toggle.set_selected(false);
        let next = picker.selected().unwrap();
        assert!(!next.enabled);
        assert_eq!(next.provider, "alpha");
        frame.destroy();
    })
    .unwrap();
}
