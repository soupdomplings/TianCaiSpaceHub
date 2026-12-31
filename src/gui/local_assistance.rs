//! Compact setup in TianGong's settings; work and approvals stay in TianGong.
use super::{
    api::ApiClient,
    controls::{Button, ButtonKind, Choice},
    dialog_job,
    setting_groups::{divider, entry},
    squad_dialog::{self, SquadDialog},
    theme, visual,
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wxdragon::prelude::*;

pub(super) struct Fields {
    pub dialog: Dialog,
    pub enabled: Button,
    pub model: Choice,
    pub effort: Choice,
    pub effort_values: Rc<RefCell<Vec<Option<String>>>>,
    pub write: Button,
    pub full_access: Button,
    pub status: StaticText,
    pub save: Button,
    pub cleanup: Button,
    pub prepare: Button,
    pub program: Button,
    pub binary: Rc<RefCell<Option<String>>>,
    runtime: StaticText,
    automatic: Button,
    details: TextCtrl,
    #[cfg(all(test, windows))]
    recent: Button,
    #[cfg(all(test, windows))]
    runtime_toggle: Button,
}

fn runtime_label(enabled: bool, ready: bool) -> &'static str {
    match (enabled, ready) {
        (_, true) => "已就绪 · 与天才搭档共用",
        (true, false) => "尚未就绪 · 确认后准备",
        (false, false) => "尚未就绪 · 启用并保存后可准备",
    }
}

fn activity_details(view: &Value) -> String {
    let host = view["hostDetail"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("首次使用时，请从 Hub 启动天工 Work。");
    let last = view["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .min_by_key(|task| task["elapsedSeconds"].as_u64().unwrap_or(u64::MAX))
        .and_then(|task| task["detail"].as_str())
        .filter(|text| !text.is_empty() && *text != host);
    match last {
        Some(detail) => format!("{host}\n最近任务：{detail}"),
        None => host.into(),
    }
}
fn switch_row(card: &Panel, column: &BoxSizer, label: &str, note: &str, checked: bool) -> Button {
    let row = entry(card, column, if note.is_empty() { 46 } else { 64 });
    let info = BoxSizer::builder(Orientation::Vertical).build();
    let title = squad_dialog::field_label(card, label);
    info.add(&title, 0, SizerFlag::Expand, 0);
    if !note.is_empty() {
        let help = squad_dialog::note(card, note);
        help.set_min_size(Size::new(0, -1));
        info.add(
            &help,
            0,
            SizerFlag::Expand | SizerFlag::Top,
            card.from_dip(3),
        );
    }
    row.add_sizer(
        &info,
        1,
        SizerFlag::AlignCenterVertical | SizerFlag::Top | SizerFlag::Bottom,
        card.from_dip(8),
    );
    let toggle = Button::switch(card, label, "", Size::new(46, 34));
    toggle.set_selected(checked);
    if !note.is_empty() {
        toggle.set_tooltip(note);
    }
    row.add(&toggle, 0, SizerFlag::AlignCenterVertical, 0);
    toggle
}

fn disclosure(
    card: &Panel,
    body: ScrolledWindow,
    label: &'static str,
    expanded_label: &'static str,
    width: i32,
) -> (Button, Panel) {
    let button = Button::builder(card)
        .with_kind(ButtonKind::Disclosure)
        .with_icon(visual::Icon::Chevron)
        .with_label(label)
        .with_size(Size::new(width, 36))
        .build();
    let panel = Panel::builder(card).build();
    panel.set_background_color(card.get_background_color());
    panel.hide();
    let card = *card;
    button.on_click(move |_| {
        let expanded = !panel.is_shown();
        panel.show(expanded);
        button.set_icon(if expanded {
            visual::Icon::ChevronDown
        } else {
            visual::Icon::Chevron
        });
        button.set_label(if expanded { expanded_label } else { label });
        card.layout();
        body.layout();
        body.fit_inside();
    });
    (button, panel)
}

pub(super) fn fields(parent: &Frame, view: &Value) -> Fields {
    let chrome = SquadDialog::new(parent, "本机协助", "", Size::new(660, 740));
    let dialog = chrome.dialog;
    let body = chrome.body;
    let (settings, column) = chrome.section("");
    let enabled = switch_row(
        &settings,
        &column,
        "困难时自动协助",
        "",
        view["enabled"] == true,
    );
    divider(&settings, &column);
    let choice = |title: &str| {
        let row = entry(&settings, &column, 50);
        let label = squad_dialog::field_label(&settings, title);
        label.set_min_size(Size::new(settings.from_dip(100), -1));
        row.add(&label, 0, SizerFlag::AlignCenterVertical, 0);
        let selector = Choice::builder(&settings).build();
        selector.set_min_size(visual::dip_size(&settings, 0, 36));
        selector.set_name(title);
        row.add(&selector, 1, SizerFlag::AlignCenterVertical, 0);
        selector
    };
    let model = choice("协助模型");
    if let Some(models) = view["models"].as_array() {
        for option in models {
            model.append(option["label"].as_str().unwrap_or(""));
        }
        if let Some(index) = models
            .iter()
            .position(|m| m["model"] == view["model"] && m["route"] == view["route"])
        {
            model.set_selection(index as u32);
        } else if !models.is_empty() {
            model.set_selection(0);
        }
    }
    divider(&settings, &column);
    let effort = choice("思考强度");
    effort.set_tooltip("随协助模型提供选项，支持时默认 xhigh；实际能力由模型来源决定");
    let effort_values = Rc::new(RefCell::new(Vec::new()));
    let option = model
        .get_selection()
        .and_then(|i| view["models"].as_array()?.get(i as usize));
    let saved = option
        .filter(|m| m["model"] == view["model"] && m["route"] == view["route"])
        .and_then(|_| view["reasoningEffort"].as_str());
    fill_efforts(effort, &effort_values, option, saved);
    let values = effort_values.clone();
    let options = view["models"].clone();
    model.on_selection_changed(move |_| {
        let option = model
            .get_selection()
            .and_then(|i| options.as_array()?.get(i as usize));
        fill_efforts(effort, &values, option, None);
        dialog.layout();
    });
    divider(&settings, &column);
    let row = entry(&settings, &column, 50);
    let label = squad_dialog::field_label(&settings, "共享运行端");
    label.set_min_size(Size::new(settings.from_dip(100), -1));
    row.add(&label, 0, SizerFlag::AlignCenterVertical, 0);
    let runtime = squad_dialog::note(
        &settings,
        runtime_label(view["enabled"] == true, view["runtime"]["ready"] == true),
    );
    row.add(&runtime, 1, SizerFlag::AlignCenterVertical, 0);
    let (runtime_toggle, source) = disclosure(&settings, body, "查看状态", "收起", 88);
    row.add(&runtime_toggle, 0, SizerFlag::AlignCenterVertical, 0);
    let source_col = BoxSizer::builder(Orientation::Vertical).build();
    // Detection is a display result, not an explicit program override. Keeping
    // auto mode lets a later app upgrade move its CLI without pinning old paths.
    let binary = Rc::new(RefCell::new(
        view["selectedBinary"].as_str().map(str::to_string),
    ));
    let program = Button::builder(&source)
        .with_label(if binary.borrow().is_some() {
            "已指定准备来源 · 更换"
        } else {
            "选择已有准备来源"
        })
        .with_kind(ButtonKind::Secondary)
        .build();
    program.set_tooltip(&format!(
        "与天才搭档共用一份天才搭档 Server。\n{}",
        view["runtime"]["detail"]
            .as_str()
            .unwrap_or("缺少运行端时提示安装，由你确认后才下载；已有程序可用作准备来源")
    ));
    let automatic = Button::builder(&source)
        .with_label("自动查找")
        .with_kind(ButtonKind::Ghost)
        .build();
    automatic.show(binary.borrow().is_some());
    let b = binary.clone();
    program.on_click(move |_| {
        let picker = FileDialog::builder(&dialog)
            .with_message("选择天才搭档 Server 的已有准备来源")
            .with_wildcard(if cfg!(windows) {
                "兼容运行程序 (*.exe)|*.exe"
            } else {
                "兼容运行程序|*"
            })
            .with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
            .build();
        if picker.show_modal() == ID_OK {
            if let Some(path) = picker.get_path() {
                *b.borrow_mut() = Some(path);
                program.set_label("已选择准备来源 · 更换");
                automatic.show(true);
                source.layout();
                body.layout();
                body.fit_inside();
            }
        }
        picker.destroy();
    });
    let selected = binary.clone();
    automatic.on_click(move |_| {
        *selected.borrow_mut() = None;
        program.set_label("选择已有准备来源");
        program.set_tooltip("保存时只检查现有运行端；需要准备时仍须由你确认");
        automatic.hide();
        source.layout();
        body.layout();
        body.fit_inside();
    });
    let program_row = WrapSizer::builder(Orientation::Horizontal)
        .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
        .build();
    let prepare = Button::builder(&source)
        .with_label("准备天才搭档 Server")
        .with_kind(ButtonKind::Ghost)
        .build();
    prepare.enable(view["enabled"] == true);
    for control in [program, automatic, prepare] {
        program_row.add(
            &control,
            0,
            SizerFlag::Right | SizerFlag::Bottom,
            dialog.from_dip(6),
        );
    }
    source_col.add_sizer(&program_row, 0, SizerFlag::Expand, 0);
    let setup = squad_dialog::note(
        &source,
        "先启用并保存，再确认准备。优先复用已有程序，没有时从官方下载安装。",
    );
    setup.wrap(dialog.from_dip(405));
    source_col.add(&setup, 0, SizerFlag::Expand, 0);
    source.set_sizer(source_col, false);
    column.add(&source, 0, SizerFlag::Expand, 0);

    let (permissions, column) = chrome.section("权限");
    let write = switch_row(
        &permissions,
        &column,
        "允许修改当前项目",
        "仅在天工使用完整权限时生效。",
        view["allowWorkspaceWrite"] == true,
    );
    divider(&permissions, &column);
    let full_access = switch_row(
        &permissions,
        &column,
        "完全访问",
        "可读写本机文件、运行命令和联网，不再逐次请求授权。\n本次只读要求仍有效；需要你回答的问题仍会显示。",
        view["fullAccess"] == true,
    );
    write.enable(!full_access.selected());
    full_access.on_click(move |_| write.enable(!full_access.selected()));

    let (history, column) = chrome.section("");
    let (recent, pane) = disclosure(
        &history,
        body,
        "最近任务与清理规则\t查看详情",
        "最近任务与清理规则\t收起",
        1,
    );
    column.add(&recent, 0, SizerFlag::Expand, 0);
    let detail_col = BoxSizer::builder(Orientation::Vertical).build();
    let details = TextCtrl::builder(&pane)
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
        .with_value(&activity_details(view))
        .build();
    details.set_name("最近任务");
    details.set_min_size(visual::dip_size(&pane, 0, 62));
    details.set_background_color(theme::theme().bg_card_alt);
    details.set_foreground_color(theme::theme().ink_primary);
    detail_col.add(&details, 0, SizerFlag::Expand, 0);
    let rules = squad_dialog::note(
        &pane,
        "进度和询问在天工处理。主动清理或退出 Hub 后删除临时会话，保留天工中的结果。",
    );
    rules.wrap(dialog.from_dip(405));
    detail_col.add(
        &rules,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        dialog.from_dip(6),
    );
    pane.set_sizer(detail_col, false);
    column.add(
        &pane,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        history.from_dip(6),
    );

    let status = chrome.status;
    status.hide();
    let row = chrome.actions;
    let cleanup = Button::builder(&dialog)
        .with_label("清理协助临时内容")
        .with_kind(ButtonKind::Ghost)
        .build();
    cleanup.set_tooltip(
        "先停止协助任务，再清理对应临时内容；保留天才搭档 Server、天工主对话、用户项目和已保存成果",
    );
    row.add(&cleanup, 0, SizerFlag::Right, dialog.from_dip(24));
    let close = Button::builder(&dialog)
        .with_id(ID_CANCEL)
        .with_label("关闭")
        .with_kind(ButtonKind::Ghost)
        .build();
    let save = Button::builder(&dialog)
        .with_label("保存设置")
        .with_kind(ButtonKind::Primary)
        .build();
    row.add(&close, 0, SizerFlag::Right, dialog.from_dip(8));
    row.add(&save, 0, SizerFlag::default(), 0);
    chrome.finish();
    Fields {
        dialog,
        enabled,
        model,
        effort,
        effort_values,
        write,
        full_access,
        status,
        save,
        cleanup,
        prepare,
        program,
        binary,
        runtime,
        automatic,
        details,
        #[cfg(all(test, windows))]
        recent,
        #[cfg(all(test, windows))]
        runtime_toggle,
    }
}
fn fill_efforts(
    choice: Choice,
    values: &Rc<RefCell<Vec<Option<String>>>>,
    option: Option<&Value>,
    saved: Option<&str>,
) {
    choice.clear();
    let mut values = values.borrow_mut();
    values.clear();
    choice.append(
        if option
            .and_then(|o| o["efforts"].as_array())
            .is_some_and(|a| !a.is_empty())
        {
            "自动（优先 xhigh）"
        } else {
            "模型默认"
        },
    );
    values.push(None);
    if let Some(efforts) = option.and_then(|o| o["efforts"].as_array()) {
        for effort in efforts.iter().filter_map(Value::as_str) {
            choice.append(effort);
            values.push(Some(effort.into()));
        }
    }
    let desired = saved.or_else(|| option.and_then(|o| o["defaultEffort"].as_str()));
    let selected = desired
        .map(|s| {
            values
                .iter()
                .position(|v| v.as_deref() == Some(s))
                .unwrap_or_else(|| {
                    choice.append(&format!("{s}（当前不可用）"));
                    values.push(Some(s.into()));
                    values.len() - 1
                })
        })
        .unwrap_or(0);
    choice.set_selection(selected as u32);
    choice.enable(values.len() > 1);
}
pub(super) fn show(parent: &Frame, api: ApiClient) {
    let Some(view) = dialog_job::run(
        parent,
        api.clone(),
        "读取本机协助",
        "/api/desktop/assistance/read",
        json!({}),
    ) else {
        return;
    };
    let f = fields(parent, &view);
    let dialog = f.dialog;
    let status = f.status;
    let selected_binary = f.binary.clone();
    let source_binary = f.binary.clone();
    let program = f.program;
    let enabled_saved = Rc::new(Cell::new(view["enabled"] == true));
    let can_prepare = enabled_saved.clone();
    let runtime = f.runtime;
    let automatic = f.automatic;
    let details = f.details;
    let prepare = dialog_job::bind_open_optional(
        dialog,
        f.prepare,
        status,
        api.clone(),
        move || {
            if !can_prepare.get() {
                return Err("请先启用本机协助并保存设置".into());
            }
            let accepted = super::feedback::confirm(
                &dialog,
                "安装天才搭档 Server",
                "将从已有兼容程序准备共享的天才搭档 Server；本机没有可用来源时，从官方下载安装。\n\n天才搭档和天工协助共用这一份运行端，安装后长期保留。现在准备？",
                "安装",
            );
            if !accepted {
                return Ok(None);
            }
            Ok(Some((
                "/api/desktop/assistance/prepare".into(),
                json!({"confirmed":true,"binary":source_binary.borrow().clone()}),
            )))
        },
        move |value| {
            // Keep auto mode; the prepared runtime is detected after save and on
            // later tasks without pinning a version-specific program override.
            *selected_binary.borrow_mut() = None;
            program.set_label("选择已有准备来源");
            automatic.hide();
            program.set_tooltip(value["binary"].as_str().unwrap_or("共享运行端"));
            runtime.set_label(runtime_label(true, value["runtime"]["ready"] == true));
            dialog.layout();
        },
    );
    let cleanup = dialog_job::bind_open(
        dialog,
        f.cleanup,
        status,
        api.clone(),
        || Ok(("/api/desktop/assistance/clear".into(), json!({}))),
        move |value| {
            details.change_value(
                value["detail"]
                    .as_str()
                    .unwrap_or("已停止协助任务并清理临时内容"),
            );
            dialog.layout();
        },
    );
    let start_prepare = prepare.start.clone();
    let prepare_button = f.prepare;
    let revision = Rc::new(RefCell::new(view["revision"].clone()));
    let next_revision = revision.clone();
    let job = dialog_job::bind_open(
        dialog,
        f.save,
        f.status,
        api,
        move || {
            let selection = f.model.get_selection().map(|n| n as usize);
            let option = selection.and_then(|i| view["models"].as_array().and_then(|a| a.get(i)));
            if f.enabled.selected() && option.is_none() {
                return Err("请先在 ChatGPT / Codex 中接入一个可用模型".into());
            }
            Ok((
                "/api/desktop/assistance".into(),
                json!({"revision":revision.borrow().clone(),"enabled":f.enabled.selected(),"model":option.map(|v|v["model"].clone()).unwrap_or(json!("")),
            "route":option.map(|v|v["route"].clone()).unwrap_or(json!("")),
            "reasoningEffort":f.effort.get_selection().and_then(|i|f.effort_values.borrow().get(i as usize).cloned().flatten()),
            "binary":f.binary.borrow().clone(),"allowWorkspaceWrite":f.write.selected(),"fullAccess":f.full_access.selected(),"autoClear":false}),
            ))
        },
        move |saved| {
            if saved.get("revision").is_some() {
                *next_revision.borrow_mut() = saved["revision"].clone();
            }
            let enabled = saved["enabled"] == true;
            enabled_saved.set(enabled);
            prepare_button.enable(enabled);
            runtime.set_label(runtime_label(enabled, saved["runtime"]["ready"] == true));
            details.change_value(&activity_details(&saved));
            if enabled && saved["runtime"]["needsPreparation"] == true {
                start_prepare();
            }
            dialog.layout();
        },
    );
    dialog.centre();
    dialog.show_modal();
    dialog_job::finish_dialog(dialog);
    drop(job);
    drop(cleanup);
    drop(prepare);
    dialog.destroy();
}

#[cfg(all(test, windows))]
#[test]
fn local_assistance_setup_keeps_save_cleanup_and_fields_inside_the_hidden_native_dialog() {
    wxdragon::app::render_offscreen(||{
        for (mode, suffix) in [
            (theme::ThemeMode::Light, "light"),
            (theme::ThemeMode::Dark, "dark"),
        ] {
            theme::init(mode);
            let frame = Frame::builder()
                .with_title("hidden synthetic assistance setup")
                .build();
            frame.set_client_size(visual::dip_size(&frame, 900, 800));
            let f = fields(
                &frame,
                &json!({"enabled":true,"model":"fixture-model","route":"fixture-route","binary":"C:/synthetic/codex.exe",
                    "models":[{"model":"fixture-model","route":"fixture-route","label":"fixture-model · 合成普通来源","efforts":["low","medium","high","xhigh","max"],"defaultEffort":"xhigh"}],
                    "hostDetail":"最近任务已附带工具参数和自动协助规则（合成状态）","autoClear":true,
                    "tasks":[{"elapsedSeconds":100,"detail":"较早任务"},{"elapsedSeconds":2,"detail":"新任务已完成"}]}),
            );
            assert_eq!(f.effort.get_string_selection().as_deref(), Some("xhigh"));
            assert!(
                f.binary.borrow().is_none(),
                "auto-detected CLI must not become a manual override when saving"
            );
            f.dialog.layout();
            assert_eq!(f.model.get_size(), f.effort.get_size());
            assert_eq!(f.model.get_position().x, f.effort.get_position().x);
            assert!(f.enabled.selected() && f.prepare.is_enabled());
            assert!(f.write.is_enabled() && !f.full_access.selected());
            assert!(f.details.get_value().contains("最近任务已附带工具参数"));
            assert!(f.details.get_value().contains("新任务已完成"));
            assert!(!f.details.get_value().contains("较早任务"));
            assert!(f.runtime.get_label().contains("尚未就绪"));
            assert!(!f.status.is_shown());
            use super::native_model_review::{capture, click};
            let recent = f.details.get_parent().unwrap();
            let source = f.prepare.get_parent().unwrap();
            assert!(!recent.is_shown() && !source.is_shown());
            capture(&f.dialog, &format!("tiangong-local-assistance-{suffix}"));
            click(&f.write);
            click(&f.full_access);
            assert!(f.full_access.selected() && !f.write.is_enabled());
            click(&f.full_access);
            assert!(f.write.is_enabled() && f.write.selected());
            click(&f.runtime_toggle);
            assert!(source.is_shown() && f.prepare.is_enabled());
            click(&f.recent);
            assert!(recent.is_shown());
            f.dialog.layout();
            capture(
                &f.dialog,
                &format!("tiangong-local-assistance-expanded-{suffix}"),
            );
            f.dialog
                .set_client_size(visual::dip_size(&f.dialog, 500, 440));
            f.dialog.layout();
            for w in [
                &f.enabled as &dyn WxWidget,
                &f.model,
                &f.effort,
                &f.program,
                &f.prepare,
                &f.write,
                &f.full_access,
                &f.runtime,
                &f.recent,
                &f.save,
                &f.cleanup,
            ] {
                let p = w.get_position();
                let s = w.get_size();
                let bounds = w.get_parent().unwrap().get_client_size();
                assert!(
                    p.x >= 0
                        && p.y >= 0
                        && p.x + s.width <= bounds.width + 1
                        && p.y + s.height <= bounds.height + 1,
                    "assistance control must fit: {p:?} {s:?} in {bounds:?}"
                );
            }
            assert!(!f.dialog.is_shown() && !frame.is_shown());
            dialog_job::finish_dialog(f.dialog);
            f.dialog.destroy();
            frame.destroy();
        }
    }).unwrap();
}
