use super::{
    controls::{Button, ButtonKind, Choice},
    setting_groups::{divider, entry, settings_group, settings_host},
    shell::{self, PageId, Shell},
    theme,
    visual::Icon,
};
use crate::{
    desktop::clients::ClientId,
    xshellb::{self, launcher, policy},
};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
};
use wxdragon::prelude::*;
use wxdragon::timer::Timer;

const VERIFY_PROMPT: &str = "请调用 XshellB-MCP 的 xshellb_list_sessions，仅列出已接入的 Xshell 标签页。不要读屏或执行终端命令。如果工具未加载，请直接说明。";

pub(super) fn register(shell: &Shell) -> Rc<dyn Fn()> {
    let page = ScrolledWindow::builder(&shell.book)
        .with_style(ScrolledWindowStyle::VScroll)
        .build();
    page.set_background_color(theme::theme().bg_app);
    page.set_font(&theme::font(theme::TextRole::Body));
    page.set_scroll_rate(0, page.from_dip(12));
    shell.register(PageId::XshellB, &page);
    let mounted = Cell::new(false);
    let on_visit = RefCell::new(None::<Rc<dyn Fn()>>);
    Rc::new(move || {
        if mounted.replace(true) {
            if let Some(refresh) = on_visit.borrow().as_ref() {
                refresh();
            }
        } else {
            match mount(page) {
                Ok(refresh) => *on_visit.borrow_mut() = Some(refresh),
                Err(error) => {
                    let column = BoxSizer::builder(Orientation::Vertical).build();
                    let status = StaticText::builder(&page)
                        .with_label(&error.to_string())
                        .build();
                    status.set_foreground_color(theme::theme().error);
                    column.add(
                        &status,
                        0,
                        SizerFlag::Expand | SizerFlag::All,
                        page.from_dip(16),
                    );
                    shell::inset_page_content(&page, column);
                    page.fit_inside();
                }
            }
        }
    })
}

fn fill_windows(window: Choice, start: Button, titles: &[String]) -> &'static str {
    window.clear();
    for title in titles {
        window.append(title);
    }
    window.enable(!titles.is_empty());
    if titles.len() == 1 {
        window.set_selection(0);
    } else if !titles.is_empty() {
        window.set_selection(u32::MAX); // wxNOT_FOUND
    }
    start.enable(window.get_selection().is_some());
    match titles.len() {
        0 => "未找到 Xshell 8 窗口。请先打开并登录，再点击「刷新」。",
        1 => "已选中唯一的窗口。请确认当前标签页后启动脚本。",
        _ => "选择要接入的 Xshell 窗口。",
    }
}

#[cfg(all(test, windows))]
#[test]
fn xshellb_window_refresh_requires_an_unambiguous_target() {
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().build();
        let page = ScrolledWindow::builder(&frame)
            .with_style(ScrolledWindowStyle::VScroll)
            .build();
        page.set_size(super::visual::dip_size(&page, 700, 710));
        let ui = build_sections(page);
        let (window, start) = (ui.window, ui.start);
        fill_windows(window, start, &[]);
        assert!(!start.is_enabled() && !window.is_enabled());
        fill_windows(window, start, &["A".into()]);
        assert!(start.is_enabled() && window.get_selection() == Some(0));
        let hint = fill_windows(window, start, &["示例窗口 A".into(), "示例窗口 B".into()]);
        assert!(window.is_enabled() && !start.is_enabled() && window.get_selection().is_none());
        ui.summary.set_label("巡检命令每次询问");
        set_status(page, ui.launch_status, hint);
        set_status(page, ui.attached, "本机暂无已接入的标签页。");
        assert!(
            ui.refresh.get_position().x > window.get_position().x
                && start.get_position().x > ui.refresh.get_position().x
        );
        super::native_model_review::capture(&page, "xshell");
        frame.destroy();
    })
    .unwrap();
}

struct Sections {
    client: Choice,
    enable: Button,
    disable: Button,
    client_status: StaticText,
    settings: Button,
    summary: StaticText,
    window: Choice,
    refresh: Button,
    start: Button,
    launch_status: StaticText,
    attached: StaticText,
    fallback: Button,
    verify: Button,
}

const CLIENTS: [ClientId; 3] = [ClientId::Codex, ClientId::WorkBuddy, ClientId::ZCode];

fn set_status(page: ScrolledWindow, line: StaticText, message: &str) {
    line.set_label(&message.replace('&', "&&"));
    line.show(!message.is_empty());
    let width = page.get_client_size().width - page.from_dip(theme::PAGE_GUTTER * 2);
    line.wrap((width.min(page.from_dip(925)) - page.from_dip(40)).max(page.from_dip(200)));
    page.layout();
    page.fit_inside();
}

fn build_sections(page: ScrolledWindow) -> Sections {
    let host = settings_host(&page);
    let status_line = |parent: &Panel, body: &BoxSizer, caption: &str| {
        let line = StaticText::builder(parent).with_label(caption).build();
        line.set_foreground_color(theme::theme().ink_secondary);
        line.show(!caption.is_empty());
        body.add(
            &line,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            parent.from_dip(12),
        );
        line
    };
    let title = |parent: &Panel, row: &BoxSizer, text: &str| {
        let name = StaticText::builder(parent).with_label(text).build();
        name.set_foreground_color(theme::theme().ink_primary);
        row.add(
            &name,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            parent.from_dip(16),
        );
    };
    let action = |parent: &Panel, row: &BoxSizer, text: &str, kind: ButtonKind| {
        let button = Button::builder(parent)
            .with_label(text)
            .with_kind(kind)
            .build();
        row.add(
            &button,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left,
            parent.from_dip(8),
        );
        button
    };
    let setup = Panel::builder(&host).build();
    let group = settings_group(&host, setup, "配置");
    let row = entry(&setup, &group, 64);
    title(&setup, &row, "本机客户端");
    let client = Choice::builder(&setup).build();
    client.set_name("本机客户端");
    for target in CLIENTS {
        client.append(target.name());
    }
    client.set_selection(0);
    row.add(&client, 1, SizerFlag::AlignCenterVertical, 0);
    let enable = action(&setup, &row, "配置客户端", ButtonKind::Secondary);
    let disable = action(&setup, &row, "移除配置", ButtonKind::Ghost);
    status_line(&setup, &group, "配置后需完全退出并重新打开客户端。");
    let client_status = status_line(&setup, &group, "");
    divider(&setup, &group);
    let row = entry(&setup, &group, 58);
    title(&setup, &row, "巡检命令权限");
    row.add_stretch_spacer(1);
    let summary = StaticText::builder(&setup).build();
    summary.set_foreground_color(theme::theme().ink_secondary);
    row.add(&summary, 0, SizerFlag::AlignCenterVertical, 0);
    let settings = action(&setup, &row, "设置巡检权限…", ButtonKind::Secondary);

    let target = Panel::builder(&host).build();
    let group = settings_group(&host, target, "接入窗口");
    let row = entry(&target, &group, 58);
    title(&target, &row, "目标窗口");
    let window = Choice::builder(&target).build();
    window.set_name("目标窗口");
    row.add(&window, 1, SizerFlag::AlignCenterVertical, 0);
    let refresh = action(&target, &row, "刷新", ButtonKind::Secondary);
    let start = action(&target, &row, "启动脚本", ButtonKind::Primary);
    start.enable(false);
    status_line(
        &target,
        &group,
        "保持已登录的标签页不切换。启动将替换当前脚本，允许已配置的客户端读取此标签页。",
    );
    let launch_status = status_line(&target, &group, "");
    let fallback = Button::builder(&target)
        .with_label("复制手动启动路径")
        .build();
    fallback.hide();
    group.add(
        &fallback,
        0,
        SizerFlag::AlignRight | SizerFlag::Bottom,
        target.from_dip(12),
    );
    let attached = status_line(&target, &group, "");

    let check = Panel::builder(&host).build();
    let group = settings_group(&host, check, "验证");
    let row = entry(&check, &group, 58);
    title(&check, &row, "将指令发给客户端 Agent，核对返回的标签页。");
    row.add_stretch_spacer(1);
    let verify = action(&check, &row, "复制验证指令", ButtonKind::Secondary);
    divider(&check, &group);
    let help = Button::builder(&check)
        .with_kind(ButtonKind::Disclosure)
        .with_icon(Icon::Chevron)
        .with_label("验证没有通过？")
        .with_size(Size::new(1, 58))
        .build();
    group.add(&help, 0, SizerFlag::Expand, 0);
    let hints = status_line(
        &check,
        &group,
        "找不到工具：请在客户端启用 XshellB-MCP，重启后再试。\n列表为空：请先在「接入窗口」启动脚本。",
    );
    hints.hide();
    help.on_click(move |_| {
        let open = !hints.is_shown();
        hints.show(open);
        help.set_icon(if open {
            Icon::ChevronDown
        } else {
            Icon::Chevron
        });
        help.set_name(if open {
            "验证没有通过？已展开"
        } else {
            "验证没有通过？已收起"
        });
        page.layout();
        page.fit_inside();
    });

    Sections {
        client,
        enable,
        disable,
        client_status,
        settings,
        summary,
        window,
        refresh,
        start,
        launch_status,
        attached,
        fallback,
        verify,
    }
}

fn mount(page: ScrolledWindow) -> anyhow::Result<Rc<dyn Fn()>> {
    let config = super::daemon::daemon_config_path()
        .ok_or_else(|| anyhow::anyhow!("找不到 Hub 配置目录"))?;
    let config =
        std::path::absolute(config).map_err(|_| anyhow::anyhow!("无法确定 Hub 配置目录"))?;
    let manual_config = config.clone();
    let Sections {
        client,
        enable,
        disable,
        client_status,
        settings,
        summary,
        window,
        refresh,
        start,
        launch_status,
        attached,
        fallback,
        verify,
    } = build_sections(page);
    let set_status = move |line, message: &str| set_status(page, line, message);
    client.on_selection_changed(move |_| {
        enable.set_primary(false);
        set_status(client_status, "");
    });

    let permissions_root = xshellb::root(&config);
    let update_permissions = move |root: &Path| {
        summary.set_label(&match policy::Policy::load(root) {
            Ok(p) if p.approved.is_empty() => "巡检命令每次询问".to_owned(),
            Ok(p) => format!("已自动同意 {} 条巡检命令", p.approved.len()),
            Err(_) => "巡检设置无法读取，暂不自动同意".to_owned(),
        });
    };
    update_permissions(&permissions_root);
    settings.on_click(move |_| {
        if edit_permissions(page, permissions_root.clone()) {
            update_permissions(&permissions_root);
            page.layout();
            super::feedback::success(&page, "巡检权限已保存。");
        }
    });

    let tab_config = config.clone();
    let update_tabs: Rc<dyn Fn()> = Rc::new(move || {
        let mut tabs = xshellb::attached_tabs(&tab_config);
        tabs.sort_by_key(|(_, current)| *current);
        let old = tabs.iter().any(|(_, current)| !current);
        let labels = tabs
            .iter()
            .map(|(title, current)| {
                let title: String = title.chars().filter(|c| !c.is_control()).collect();
                if *current {
                    title
                } else {
                    format!("【旧脚本】{title}")
                }
            })
            .collect::<Vec<_>>();
        let mut caption = match labels.len() {
            0 => "本机暂无已接入的标签页。".to_owned(),
            n => {
                let few = labels
                    .iter()
                    .take(3)
                    .map(|s| {
                        if s.chars().count() > 40 {
                            format!("{}…", s.chars().take(39).collect::<String>())
                        } else {
                            s.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("、");
                if n > 3 {
                    format!("本机已接入：{few} 等 {n} 个标签页")
                } else {
                    format!("本机已接入：{few}")
                }
            }
        };
        if old {
            caption.push_str("\n如需更新旧脚本，选中对应标签页，在这里点一次「启动脚本」。");
        }
        attached.set_tooltip(&labels.join("\n"));
        set_status(attached, &caption);
    });

    fallback.on_click(move |_| match xshellb::prepare_script(&manual_config) {
        Ok(path) if wxdragon::clipboard::Clipboard::get().set_text(&path.to_string_lossy()) => {
            super::feedback::success(&page, "已复制，可在 Xshell「工具 → 脚本 → 运行」中粘贴。");
        }
        Ok(_) => super::feedback::error(&page, "复制脚本路径失败。"),
        Err(error) => super::feedback::error(&page, &error.to_string()),
    });

    verify.on_click(move |_| {
        if wxdragon::clipboard::Clipboard::get().set_text(VERIFY_PROMPT) {
            super::feedback::success(&page, "已复制。请粘贴到客户端 Agent 对话中发送。");
        } else {
            super::feedback::error(&page, "复制验证指令失败。");
        }
    });

    window.on_selection_changed(move |_| {
        if window.is_enabled() {
            start.enable(window.get_selection().is_some());
            fallback.hide();
            set_status(launch_status, "");
        }
    });
    let windows = Rc::new(RefCell::new(Vec::new()));
    let update = {
        let windows = windows.clone();
        let update_tabs = update_tabs.clone();
        move || {
            let found = launcher::windows();
            let titles: Vec<String> = found
                .iter()
                .map(|item| item.title.chars().take(92).collect())
                .collect();
            fallback.hide();
            update_tabs();
            set_status(launch_status, fill_windows(window, start, &titles));
            *windows.borrow_mut() = found;
        }
    };
    update();
    refresh.on_click(move |_| update());
    for (button, on) in [(enable, true), (disable, false)] {
        let config = config.clone();
        button.on_click(move |_| {
            let Some(id) = client.get_selection().and_then(|i| CLIENTS.get(i as usize)) else {
                return;
            };
            let outcome = xshellb::configure(&config, *id, on);
            // A successful removal (including already absent) is the only
            // evidence of missing configuration on this page.
            enable.set_primary(!on && outcome.is_ok());
            set_status(
                client_status,
                &match outcome {
                    Ok(_) if on => format!("{} 的 MCP 配置已写入。", id.name()),
                    Ok(true) => format!("已从 {} 移除配置。", id.name()),
                    Ok(false) => format!("{} 没有这项配置。", id.name()),
                    Err(e) => e.to_string(),
                },
            );
        });
    }
    let result = Rc::new(RefCell::new(
        None::<(String, std::sync::mpsc::Receiver<anyhow::Result<()>>)>,
    ));
    let timer = Rc::new(Timer::new(&page));
    let observe = result.clone();
    let tick_timer = Rc::downgrade(&timer);
    let refresh_after_launch = update_tabs.clone();
    timer.on_tick(move |_| {
        let outcome = match observe.borrow().as_ref().map(|(_, rx)| rx.try_recv()) {
            Some(Ok(value)) => value,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                Err(anyhow::anyhow!("脚本启动操作已中断"))
            }
            _ => return,
        };
        if let Some(timer) = tick_timer.upgrade() {
            timer.stop();
        }
        let Some((target, _)) = observe.borrow_mut().take() else {
            return;
        };
        window.enable(true);
        start.enable(window.get_selection().is_some());
        refresh.enable(true);
        refresh_after_launch();
        match outcome {
            Ok(()) => set_status(
                launch_status,
                &format!("已接入「{target}」。请在客户端发送验证指令。"),
            ),
            Err(e) => {
                fallback.show(true);
                set_status(launch_status, &format!("未接入「{target}」：{e}"));
            }
        }
    });
    start.on_click(move |_| {
        if result.borrow().is_some() {
            return;
        }
        let selected = window
            .get_selection()
            .and_then(|i| windows.borrow().get(i as usize).cloned());
        let Some(selected) = selected else {
            start.enable(false);
            set_status(launch_status, "选择要接入的 Xshell 窗口。");
            return;
        };
        start.enable(false);
        refresh.enable(false);
        window.enable(false);
        fallback.show(false);
        let target = selected.title.clone();
        set_status(launch_status, &format!("正在接入「{target}」…"));
        let config = config.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        *result.borrow_mut() = Some((target, rx));
        timer.start(100, false);
        std::thread::spawn(move || {
            let _ = tx.send((|| {
                let launch = xshellb::prepare_launch(&config, selected.process_id())?;
                launcher::run(selected, &launch.path)?;
                launch.wait_ready()
            })());
        });
    });
    Ok(update_tabs)
}

fn edit_permissions(page: ScrolledWindow, root: PathBuf) -> bool {
    let dialog = Dialog::builder(&page, "巡检命令权限")
        .with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
        .build();
    super::motion::install_dialog(dialog);
    dialog.set_background_color(theme::theme().bg_card);
    dialog.set_font(&theme::font(theme::TextRole::Body));
    let col = BoxSizer::builder(Orientation::Vertical).build();
    let gap = dialog.from_dip(10);
    let text = |value: &str| {
        let label = StaticText::builder(&dialog).with_label(value).build();
        label.set_foreground_color(theme::theme().ink_primary);
        col.add(&label, 0, SizerFlag::Bottom, gap);
    };
    let initial = policy::Policy::load(&root).unwrap_or_else(|_| {
        text("原设置无法读取。保存将用本次选择替换原设置。");
        Default::default()
    });
    let (automatic, ask) = initial.batch_display();
    text("自动同意");
    text("填写完整命令及参数，用中英文分号或换行分隔。");
    text("只填写你愿意让 Agent 直接运行的命令。权限适用于所有已接入标签页。");
    let auto_input = TextCtrl::builder(&dialog)
        .with_value(&automatic)
        .with_style(TextCtrlStyle::MultiLine)
        .build();
    auto_input.set_name("自动同意");
    auto_input.set_min_size(Size::new(dialog.from_dip(490), dialog.from_dip(84)));
    auto_input.set_hint("例如：df -h; systemctl status example.service --no-pager");
    col.add(&auto_input, 1, SizerFlag::Expand | SizerFlag::Bottom, gap);

    text("每次询问（可选）");
    text("未登记的自定义命令不可调用。两栏重复时以自动同意为准。");
    let ask_input = TextCtrl::builder(&dialog)
        .with_value(&ask)
        .with_style(TextCtrlStyle::MultiLine)
        .build();
    ask_input.set_name("每次询问");
    ask_input.set_min_size(Size::new(-1, dialog.from_dip(56)));
    col.add(&ask_input, 1, SizerFlag::Expand | SizerFlag::Bottom, gap);
    text("需要询问时优先在客户端确认；不支持时在 Xshell 确认。");
    let invalid = StaticText::builder(&dialog).build();
    invalid.set_foreground_color(theme::theme().error);
    invalid.hide();
    col.add(&invalid, 0, SizerFlag::Expand | SizerFlag::Bottom, gap);
    let actions = BoxSizer::builder(Orientation::Horizontal).build();
    let cancel = Button::builder(&dialog).with_label("取消").build();
    let save = Button::builder(&dialog)
        .with_label("保存权限")
        .with_kind(ButtonKind::Primary)
        .build();
    actions.add_stretch_spacer(1);
    actions.add(&cancel, 0, SizerFlag::Right, gap);
    actions.add(&save, 0, SizerFlag::default(), 0);
    col.add_sizer(&actions, 0, SizerFlag::Expand, 0);
    cancel.on_click(move |_| dialog.end_modal(ID_CANCEL));
    save.on_click(move |_| {
        match policy::Policy::from_batch(&auto_input.get_value(), &ask_input.get_value())
            .and_then(|settings| settings.save(&root))
        {
            Ok(()) => dialog.end_modal(ID_OK),
            Err(error) => {
                invalid.set_label(&format!("未保存：{error}").replace('&', "&&"));
                invalid.wrap((dialog.get_client_size().width - gap * 4).max(dialog.from_dip(200)));
                invalid.show(true);
                dialog.layout();
                dialog.fit();
            }
        }
    });
    let outer = BoxSizer::builder(Orientation::Vertical).build();
    outer.add_sizer(&col, 1, SizerFlag::Expand | SizerFlag::All, gap * 2);
    dialog.set_sizer_and_fit(outer, true);
    let saved = dialog.show_modal() == ID_OK;
    dialog.destroy();
    saved
}
