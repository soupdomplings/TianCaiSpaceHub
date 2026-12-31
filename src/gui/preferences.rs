mod layout;
#[cfg(not(target_os = "linux"))]
mod integration;
#[cfg(windows)]
mod startup;

use super::controls::{Button, ButtonKind};
use super::setting_groups::{entry, setting_name};
use super::{
    GuiMessage,
    api::ApiClient,
    clients::{ClientPage, ClientTab},
    dialog_job,
    request_log_limit::Picker,
    shell::{PageId, Shell},
    text::{GuiLocale, GuiText},
    theme::{self, ThemeMode},
};
use crate::gui::controls::{Choice, TextCtrl};
use layout::{SettingsCard, caption};
use serde_json::json;
use wxdragon::prelude::*;

fn save_motion(path: &std::path::Path, reduce: bool) -> anyhow::Result<()> {
    let bytes = serde_json::to_vec(&json!({ "reduceMotion": reduce }))?;
    crate::desktop::transaction::atomic_write(path, &bytes)?;
    // The current session changes only when subsequent launches can use the same value.
    theme::set_motion_enabled(!reduce);
    Ok(())
}

#[cfg(test)]
#[test]
fn failed_motion_save_keeps_last_applied_preference() {
    let before = theme::motion_enabled();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("appearance.json");
    save_motion(&file, true).unwrap();
    let broken = file.join("inside-a-file.json");
    assert!(save_motion(&broken, false).is_err());
    assert!(!theme::motion_enabled());
    let persisted: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(persisted["reduceMotion"], true);
    theme::set_motion_enabled(before);
}

fn motion_switch(page: &Panel, frame: Frame) -> Button {
    let state_text = |on| if on { "开 · 立即生效" } else { "关 · 立即生效" };
    let switch = Button::switch(
        page,
        "减少界面动效",
        state_text(!theme::motion_enabled()),
        Size::new(148, theme::CONTROL_HEIGHT),
    );
    switch.set_tooltip("立即应用；聚焦后按空格切换");
    switch.set_selected(!theme::motion_enabled());
    switch.on_click(move |_| {
        let result = super::daemon_config_path()
            .ok_or_else(|| anyhow::anyhow!("未找到 Hub 配置目录"))
            .and_then(|cfg| {
                save_motion(
                    &crate::desktop::state_root(&cfg).join("appearance.json"),
                    switch.selected(),
                )
            });
        if let Err(e) = result {
            switch.set_selected(!theme::motion_enabled());
            super::show_error(&frame, &format!("无法保存动效设置：{e:#}"));
        }
        switch.set_label(state_text(switch.selected()));
    });
    switch
}

pub(super) fn create(
    shell: &Shell,
    codex: &ClientPage,
    frame: Frame,
    api: ApiClient,
    text: GuiText,
    resources: &super::resources::ResourceUi,
    export_diagnostics: std::rc::Rc<dyn Fn()>,
    check_updates: Option<std::rc::Rc<dyn Fn()>>,
    tx: tokio::sync::mpsc::UnboundedSender<GuiMessage>,
) -> (Button, Picker) {
    let (page, dumpling, limit) = settings_page(
        &shell.book,
        frame,
        api,
        text,
        SettingsValues {
            theme: super::load_gui_theme(),
            proxy: super::load_outbound_proxy_config().mode,
            local: super::load_local_connection_mode(),
            dumpling: super::load_dumpling_mcp_visibility(),
        },
        |panel, body| resources.add_recovery_control(panel, body),
        tx,
    );
    shell.register(PageId::Settings, &page);
    help_page(shell, codex, frame, text, export_diagnostics, check_updates);
    (dumpling, limit)
}

fn help_page(
    shell: &Shell,
    codex: &ClientPage,
    frame: Frame,
    text: GuiText,
    export_diagnostics: std::rc::Rc<dyn Fn()>,
    check_updates: Option<std::rc::Rc<dyn Fn()>>,
) -> ScrolledWindow {
    let help = ScrolledWindow::builder(&shell.book)
        .with_style(ScrolledWindowStyle::VScroll)
        .build();
    help.set_scroll_rate(0, 12);
    help.set_background_color(theme::theme().bg_card);
    let s = BoxSizer::builder(Orientation::Vertical).build();
    heading(&help, &s, "开始使用");
    for (title, description, target, tab) in [
        (
            "接入模型",
            "添加来源渠道，设置可用的模型。",
            PageId::Sources,
            None,
        ),
        #[cfg(not(target_os = "linux"))]
        (
            "为 ChatGPT 选择模型",
            "勾选模型，保存后在客户端使用。",
            PageId::Client(codex.client_id()),
            Some(ClientTab::Models),
        ),
        #[cfg(target_os = "linux")]
        (
            "ChatGPT / Codex",
            "选择模型后，在「接入设置」初始化，再重新打开 Codex CLI 或编辑器。",
            PageId::Client(crate::desktop::clients::ClientId::Codex),
            Some(ClientTab::Settings),
        ),
        #[cfg(target_os = "linux")]
        (
            "WorkBuddy",
            "从系统应用商店安装客户端，保存模型后，在 WorkBuddy 中选择自定义模型。",
            PageId::Client(crate::desktop::clients::ClientId::WorkBuddy),
            None,
        ),
        #[cfg(not(target_os = "linux"))]
        (
            "初始化与检查修复",
            "配置 ChatGPT / Codex 接入或检查并修复配置。",
            PageId::Client(codex.client_id()),
            Some(ClientTab::Settings),
        ),
        #[cfg(not(target_os = "linux"))]
        (
            "增强启动与复检",
            "启动 ChatGPT，查看结果或重新检测。",
            PageId::Client(codex.client_id()),
            Some(ClientTab::Overview),
        ),
        #[cfg(not(target_os = "linux"))]
        (
            "使用天才搭档",
            "请搭档协助配置模型、渠道或解答问题。",
            PageId::Assistant,
            None,
        ),
        (
            "运行状态与用量",
            "查看本机运行情况和用量统计。",
            PageId::Overview,
            None,
        ),
        (
            "天才小分队账户",
            "管理 API 密钥，核对站点用量与扣费。",
            PageId::Squad,
            None,
        ),
    ] {
        let destination = match tab {
            Some(ClientTab::Models) => "模型",
            Some(ClientTab::Overview) => "状态概览",
            Some(ClientTab::Settings) => "接入设置",
            None => target.title(),
        };
        let b = task_row(&help, &s, title, description, &format!("前往{destination}"));
        let nav = shell.clone();
        let codex = codex.clone();
        b.on_click(move |_| {
            if let Some(tab) = tab {
                codex.open_tab(tab);
            }
            nav.navigate(target);
        });
    }
    heading(&help, &s, "版本与维护");
    if let Some(check_updates) = check_updates {
        let check = task_row(
            &help,
            &s,
            &format!("当前版本  V{}", env!("CARGO_PKG_VERSION")),
            "",
            text.check_updates(),
        );
        check.set_tooltip(text.check_updates_help());
        check.on_click(move |_| check_updates());
    }
    let diagnostics = task_row(&help, &s, "连接诊断", "", "导出诊断…");
    diagnostics.on_click(move |_| export_diagnostics());
    let about = task_row(&help, &s, "关于 TianCaiSpaceHub", "", "查看");
    s.add_spacer(help.from_dip(theme::SPACE_LG));
    about.on_click(move |_| super::show_about_dialog(&frame));
    super::shell::inset_page_content(&help, s);
    shell.register(PageId::Help, &help);
    help
}

#[cfg(all(test, windows))]
#[test]
fn help_shortcuts_switch_to_the_named_client_tab() {
    wxdragon::app::render_offscreen(|| {
        theme::init(ThemeMode::Light);
        let frame = Frame::builder().with_title("hidden task navigation").build();
        let root = Panel::builder(&frame).build();
        let shell = Shell::new(&root, &frame);
        let text = GuiText::new(GuiLocale::ZhCn);
        let codex = ClientPage::new(&shell, crate::desktop::clients::ClientId::Codex, frame, ApiClient::new(String::new(), text));
        let help = help_page(&shell, &codex, frame, text, std::rc::Rc::new(|| {}), Some(std::rc::Rc::new(|| {})));
        shell.navigate(PageId::Help);
        help.set_client_size(super::visual::dip_size(&frame, 900, 880));
        help.layout();
        help.fit_inside();
        super::native_model_review::capture(&help, "help-maintenance");
        let settings = codex.settings_host.get_parent().unwrap();
        for (name, expected) in [
            ("初始化与检查修复，前往接入设置", true),
            ("增强启动与复检，前往状态概览", false),
        ] {
            shell.navigate(PageId::Help);
            let go = help.find_window_by_name(name).unwrap();
            super::native_model_review::click(&go);
            assert_eq!(shell.current(), PageId::Client(codex.client_id()));
            assert_eq!(settings.is_shown(), expected);
        }
        assert!(!frame.is_shown());
        frame.destroy();
    }).unwrap();
}
struct SettingsValues {
    theme: ThemeMode,
    proxy: crate::config::OutboundProxyMode,
    local: crate::config::LocalConnectionMode,
    dumpling: bool,
}

// Saving remains available: choosing Custom again can edit the current proxy URL.
fn highlight_changes<const N: usize>(save: Button, choices: [Choice; N]) -> impl Fn() {
    let current = move || choices.map(|choice| choice.get_selection());
    let saved = std::rc::Rc::new(std::cell::Cell::new(current()));
    for choice in choices {
        let saved = saved.clone();
        choice.on_selection_changed(move |_| save.set_primary(current() != saved.get()));
    }
    move || {
        saved.set(current());
        save.set_primary(false);
    }
}

fn settings_page(
    parent: &impl WxWidget,
    frame: Frame,
    api: ApiClient,
    text: GuiText,
    values: SettingsValues,
    add_recovery: impl FnOnce(&Panel, &BoxSizer),
    tx: tokio::sync::mpsc::UnboundedSender<GuiMessage>,
) -> (ScrolledWindow, Button, Picker) {
    let page = ScrolledWindow::builder(parent)
        .with_style(ScrolledWindowStyle::VScroll)
        .build();
    page.set_scroll_rate(0, page.from_dip(12));
    page.set_background_color(theme::theme().bg_app);
    let column = BoxSizer::builder(Orientation::Vertical).build();
    column.add_spacer(page.from_dip(theme::SPACE_LG));

    let top = layout::card_pair(&page, &column);
    let appearance_card = SettingsCard::new(&page, &top, "外观与语言");
    let surface = appearance_card.panel;
    let appearance = Choice::builder(&surface)
        .with_choices(vec!["跟随系统".into(), "浅色".into(), "深色".into()])
        .build();
    appearance.set_selection(match values.theme {
        ThemeMode::System => 0,
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
    });
    appearance.set_min_size(super::visual::dip_size(
        &appearance,
        152,
        theme::CONTROL_HEIGHT,
    ));
    appearance_card.row("主题", &appearance);
    let language = Choice::builder(&surface)
        .with_choices(vec!["简体中文".into(), "English".into()])
        .build();
    language.set_selection(if text.locale == GuiLocale::ZhCn { 0 } else { 1 });
    language.set_min_size(super::visual::dip_size(
        &language,
        152,
        theme::CONTROL_HEIGHT,
    ));
    appearance_card.row("界面语言", &language);
    caption(
        &surface,
        &appearance_card.body,
        "主题和语言保存后，下次打开 Hub 时生效。",
    );
    let save = appearance_card.action("保存外观设置", ButtonKind::Secondary);
    let appearance_saved = highlight_changes(save, [appearance, language]);
    appearance_card.divide();
    let motion = motion_switch(&surface, frame);
    appearance_card.row("减少界面动效", &motion);
    save.on_click(move |_| {
        let mode = match appearance.get_selection() {
            Some(1) => ThemeMode::Light,
            Some(2) => ThemeMode::Dark,
            _ => ThemeMode::System,
        };
        let locale = if language.get_selection() == Some(1) {
            GuiLocale::EnUs
        } else {
            GuiLocale::ZhCn
        };
        let result = super::save_gui_theme(mode).and_then(|_| super::save_gui_locale(locale));
        match result {
            Ok(()) => {
                appearance_saved();
                super::show_info(
                    &frame,
                    "外观设置已保存。主题及语言将在重新打开 Hub 后应用。",
                );
            }
            Err(e) => super::show_error(&frame, &e),
        }
    });
    let integration = SettingsCard::new(&page, &top, if cfg!(target_os = "linux") { "本地数据" } else { "启动与集成" });
    #[cfg(windows)]
    startup::add(&integration.panel, &integration.body, frame);
    #[cfg(windows)]
    integration.divide();
    #[cfg(not(target_os = "linux"))]
    integration::web_import(&integration, frame);
    if cfg!(target_os = "linux") {
        caption(&integration.panel, &integration.body, "管理本机 Hub 配置和请求日志。小分队登录凭据保存在系统钥匙环中。");
        let open = integration.action("打开配置目录", ButtonKind::Secondary);
        open.on_click(move |_| {
            let path = super::daemon::daemon_config_path()
                .unwrap_or_else(super::daemon::app_support_config_path);
            if let Err(error) = super::resource_detail::open_directory(&path) {
                super::show_error(&frame, &error);
            }
        });
    }

    let bottom = layout::card_pair(&page, &column);
    let network = SettingsCard::new(&page, &bottom, "连接与网络");
    let proxy = Choice::builder(&network.panel)
        .with_choices(vec![
            "系统代理".into(),
            "直接连接".into(),
            "自定义代理".into(),
        ])
        .build();
    proxy.set_selection(match values.proxy {
        crate::config::OutboundProxyMode::System => 0,
        crate::config::OutboundProxyMode::Direct => 1,
        crate::config::OutboundProxyMode::Custom => 2,
    });
    proxy.set_min_size(super::visual::dip_size(&proxy, 152, theme::CONTROL_HEIGHT));
    proxy.set_name("出站代理");
    let apply = network_row(&network, "出站代理", &proxy, "保存");
    let network_saved = highlight_changes(apply, [proxy]);
    let worker = api.clone();
    apply.on_click(move |_| {
        if super::handle_outbound_proxy_selected(
            &frame,
            text,
            &worker,
            match proxy.get_selection() {
                Some(1) => crate::config::OutboundProxyMode::Direct,
                Some(2) => crate::config::OutboundProxyMode::Custom,
                _ => crate::config::OutboundProxyMode::System,
            },
        ) {
            network_saved();
        }
    });
    super::setting_groups::divider(&network.panel, &network.body);
    let local_state = StaticText::builder(&network.panel)
        .with_label(text.local_connection_label(values.local))
        .build();
    local_state.set_foreground_color(theme::theme().ink_secondary);
    let local = network_row(&network, "本机连接", &local_state, "切换");
    local.on_click(move |_| {
        let mode = match super::load_local_connection_mode() {
            crate::config::LocalConnectionMode::Standard => {
                crate::config::LocalConnectionMode::VpnCompatible
            }
            _ => crate::config::LocalConnectionMode::Standard,
        };
        super::handle_local_connection_selected(&frame, text, mode);
        local_state.set_label(text.local_connection_label(super::load_local_connection_mode()));
        network.panel.layout();
    });
    let clients = SettingsCard::new(
        &page,
        &bottom,
        if cfg!(target_os = "linux") {
            "客户端接入"
        } else {
            "客户端与扩展"
        },
    );
    if cfg!(target_os = "linux") {
        caption(
            &clients.panel,
            &clients.body,
            "ChatGPT / Codex：选择模型并初始化接入。",
        );
        caption(
            &clients.panel,
            &clients.body,
            "WorkBuddy：保存模型后，在客户端的自定义模型中选择。",
        );
    } else {
        let row = entry(&clients.panel, &clients.body, 52);
        setting_name(
            &clients.panel,
            &row,
            text,
            "其他配置位置",
            "使用非默认配置目录时，可为对应客户端添加位置。",
        );
        row.add_stretch_spacer(1);
        let custom = Button::builder(&clients.panel).with_label("添加").build();
        custom.set_name("添加其他配置位置");
        row.add(&custom, 0, SizerFlag::AlignCenterVertical, 0);
        super::setting_groups::divider(&clients.panel, &clients.body);
        let a = api.clone();
        custom.on_click(move |_| target_editor(&frame, a.clone()));
        add_recovery(&clients.panel, &clients.body);
    }
    let label = "显示 Dumpling-MCP 环境管理";
    let dumpling = Button::switch(&clients.panel, label, "", Size::new(52, 32));
    dumpling.set_selected(values.dumpling);
    if cfg!(target_os = "linux") {
        dumpling.hide();
    } else {
        let row = entry(&clients.panel, &clients.body, 52);
        let name = StaticText::builder(&clients.panel)
            .with_label(label)
            .build();
        name.set_foreground_color(theme::theme().ink_primary);
        row.add(&name, 1, SizerFlag::AlignCenterVertical, 0);
        row.add(&dumpling, 0, SizerFlag::AlignCenterVertical, 0);
    }
    let logs = SettingsCard::new(
        &page,
        &layout::card_pair(&page, &column),
        match text.locale {
            GuiLocale::ZhCn => "日志管理",
            GuiLocale::EnUs => "Log storage",
        },
    );
    let limit = Picker::new(page, &logs.panel, &logs.body, text, api, tx);
    super::shell::inset_page_content(&page, column);
    page.on_size(move |event| {
        layout::resize_pairs(page, [top, bottom]);
        event.skip(true);
    });
    (page, dumpling, limit)
}

fn network_row(network: &SettingsCard, name: &str, value: &impl WxWidget, action: &str) -> Button {
    let row = entry(&network.panel, &network.body, 52);
    let label = StaticText::builder(&network.panel).with_label(name).build();
    label.set_foreground_color(theme::theme().ink_primary);
    row.add(&label, 1, SizerFlag::AlignCenterVertical, 0);
    row.add(
        value,
        0,
        SizerFlag::AlignCenterVertical | SizerFlag::Right,
        network.panel.from_dip(10),
    );
    let button = Button::builder(&network.panel).with_label(action).build();
    button.set_name(&format!("{action}{name}"));
    row.add(&button, 0, SizerFlag::AlignCenterVertical, 0);
    button
}

fn task_row(
    parent: &ScrolledWindow,
    sizer: &BoxSizer,
    title: &str,
    description: &str,
    action: &str,
) -> Button {
    let row = BoxSizer::builder(Orientation::Horizontal).build();
    let text = BoxSizer::builder(Orientation::Vertical).build();
    let name = StaticText::builder(parent).with_label(title).build();
    name.set_foreground_color(theme::theme().ink_primary);
    name.set_font(&theme::font(theme::TextRole::Body));
    text.add(&name, 0, SizerFlag::Expand, 0);
    if !description.is_empty() {
        let note = StaticText::builder(parent).with_label(description).build();
        note.set_foreground_color(theme::theme().ink_secondary);
        note.set_font(&theme::font(theme::TextRole::Caption));
        note.wrap(parent.from_dip(248));
        text.add(
            &note,
            0,
            SizerFlag::Expand | SizerFlag::Top,
            parent.from_dip(4),
        );
    }
    row.add_sizer(
        &text,
        1,
        SizerFlag::AlignCenterVertical | SizerFlag::Right,
        parent.from_dip(12),
    );
    let go = Button::builder(parent)
        .with_label(action)
        .with_kind(ButtonKind::Secondary)
        .with_size(Size::new(132, theme::CONTROL_HEIGHT))
        .build();
    go.set_name(&format!("{title}，{action}"));
    row.add(&go, 0, SizerFlag::AlignCenterVertical, 0);
    sizer.add_sizer(
        &row,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        parent.from_dip(theme::SPACE_LG),
    );
    go
}

fn heading<W: WxWidget>(parent: &W, sizer: &BoxSizer, label: &str) {
    let title = StaticText::builder(parent).with_label(label).build();
    title.set_font(&theme::font(theme::TextRole::Title));
    title.set_foreground_color(theme::theme().ink_primary);
    sizer.add(&title, 0, SizerFlag::Left | SizerFlag::Top, 20);
}

#[cfg(all(test, windows))]
#[test]
fn settings_page_reflows_and_scrolls_without_recreating_controls() {
    wxdragon::app::render_offscreen(|| {
        theme::init(ThemeMode::Light);
        let frame = Frame::builder()
            .with_title("Windows preferences layout")
            .build();
        frame.set_font(&theme::font(theme::TextRole::Body));
        let text = GuiText::new(GuiLocale::ZhCn);
        let (page, dumpling, limit) = settings_page(
            &frame,
            frame,
            ApiClient::new(String::new(), text),
            text,
            SettingsValues {
                theme: ThemeMode::System,
                proxy: crate::config::OutboundProxyMode::System,
                local: crate::config::LocalConnectionMode::Standard,
                dumpling: true,
            },
            |_, _| {},
            tokio::sync::mpsc::unbounded_channel().0,
        );
        use crate::config::{
            LogPolicies,
            LogPolicy::{Days, Off, Size as Mb},
        };
        let rules = |requests, runtime| LogPolicies { requests, runtime };
        let initial = rules(Mb(1536), Days(3));
        limit.sync(Some(initial));
        limit.show_usage(Some(crate::ai_gateway::request_log::retention::Usage {
            database: 600 * 1024 * 1024,
            runtime: 550 * 1024 * 1024,
        }));
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add(&page, 1, SizerFlag::Expand, 0);
        frame.set_sizer(outer, false);
        let theme_control = page.find_window_by_name("主题").unwrap().handle_ptr();
        for (width, height, wide) in [(1040, 650, true), (500, 410, false)] {
            frame.set_client_size(super::visual::dip_size(&frame, width, height));
            frame.layout();
            page.layout();
            page.fit_inside();
            let cards = ["外观与语言", "启动与集成", "连接与网络", "客户端与扩展"]
                .map(|name| page.find_window_by_name(name).unwrap());
            if wide {
                super::native_model_review::capture(&cards[0], "appearance-switch");
            }
            let pos = cards.each_ref().map(|card| card.get_position());
            assert_eq!(
                pos[0].y == pos[1].y,
                wide,
                "expected four settings sections to reflow"
            );
            assert_eq!(pos[0].x != pos[1].x, wide);
            assert!(pos[2].y > pos[0].y);
            let logs = page.find_window_by_name("日志管理").unwrap();
            assert!(logs.get_position().y > pos[3].y);
            assert!(logs.get_size().width <= page.get_client_size().width);
            assert_eq!(limit.requests.choice.get_selection(), Some(1));
            assert_eq!(limit.requests.mb.get_value(), "1536");
            assert_eq!(limit.runtime.choice.get_selection(), Some(0));
            assert_eq!(limit.runtime.days.get_value(), "3");
            assert!(limit.runtime.choice.get_position().y > limit.requests.choice.get_position().y);
            assert!(limit.save.get_position().y > limit.runtime.days.get_position().y);
            assert!(limit.save.get_position().y + limit.save.get_size().height <= logs.get_client_size().height);
            super::native_model_review::capture(
                &logs,
                if wide { "logs-wide" } else { "logs-narrow" },
            );
            assert!(limit.usage.get_label().contains("1.12 GB"));
            assert!(limit.usage.get_label().contains("600 MB"));
            assert!(limit.usage.get_label().contains("550 MB"));
            for card in &cards {
                let origin = card.get_position();
                assert!(
                    origin.x >= 0
                        && origin.x + card.get_size().width <= page.get_client_size().width
                );
            }
            assert_eq!(
                page.find_window_by_name("主题").unwrap().handle_ptr(),
                theme_control
            );
            assert!(dumpling.selected());
            if !wide {
                assert!(page.get_virtual_size().height > page.get_client_size().height);
                page.scroll_coords(0, 10);
                assert!(page.view_start().y > 0);
                page.scroll_coords(0, 0);
            }
            super::native_model_review::capture(
                &page,
                if wide {
                    "settings-wide"
                } else {
                    "settings-narrow"
                },
            );
        }
        // A dashboard refresh must never silently replace an unfinished edit.
        limit.requests.mb.set_value("768");
        limit.runtime.days.set_value("14");
        limit.sync(Some(initial));
        assert_eq!(limit.draft(), Some(rules(Mb(768), Days(14))));
        assert!(limit.save.is_enabled());
        limit.sync(Some(rules(Days(3), Days(3))));
        assert_eq!(limit.draft(), Some(rules(Mb(768), Days(14))));
        assert!(!limit.save.is_enabled());
        assert!(limit.reload.is_shown());
        limit.load(rules(Days(3), Days(3)));
        assert!(limit.requests.days.is_shown() && limit.runtime.days.is_shown());
        super::native_model_review::capture(&page.find_window_by_name("日志管理").unwrap(), "logs-default");
        limit.requests.days.set_value("0");
        assert!(!limit.save.is_enabled());
        limit.requests.days.set_value("14");
        assert!(limit.save.is_enabled());
        limit.sync(None);
        assert!(!limit.save.is_enabled());
        limit.sync(Some(rules(Days(3), Days(3))));
        assert_eq!(limit.draft(), Some(rules(Days(14), Days(3))));
        assert!(limit.save.is_enabled());
        limit.load(rules(Off, Mb(128)));
        assert!(!limit.requests.days.is_shown() && !limit.requests.mb.is_shown());
        assert_eq!(limit.runtime.mb.get_value(), "128");
        assert_eq!(limit.draft(), Some(rules(Off, Mb(128))));
        assert!(!frame.is_shown());
        frame.destroy();
    })
    .unwrap();
}
fn target_editor(frame: &Frame, api: ApiClient) {
    let dialog = Dialog::builder(frame, "其他客户端配置位置")
        .with_size(680, 360)
        .build();
    super::motion::install_dialog(dialog);
    let s = BoxSizer::builder(Orientation::Vertical).build();
    let client = Choice::builder(&dialog)
        .with_choices(
            crate::desktop::clients::ClientId::VISIBLE
                .into_iter()
                .map(|c| c.name().into())
                .collect(),
        )
        .build();
    client.set_selection(0);
    s.add(&client, 0, SizerFlag::Expand | SizerFlag::All, 16);
    let path = TextCtrl::builder(&dialog).build();
    path.set_tooltip("客户端实际配置根目录");
    s.add(
        &path,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
        16,
    );
    let status = StaticText::builder(&dialog).build();
    s.add(&status, 1, SizerFlag::Expand | SizerFlag::All, 16);
    let save = Button::builder(&dialog)
        .with_label("添加配置位置")
        .with_kind(ButtonKind::Primary)
        .build();
    s.add(&save, 0, SizerFlag::AlignRight | SizerFlag::All, 16);
    dialog.set_sizer(s, true);
    let job = dialog_job::bind(dialog, save, status, api, move || {
        let id = client
            .get_selection()
            .and_then(|index| crate::desktop::clients::ClientId::VISIBLE.get(index as usize))
            .ok_or("请选择客户端")?;
        if path.get_value().trim().is_empty() {
            return Err("请选择实际配置根目录".into());
        }
        Ok((
            "/api/desktop/targets/save".into(),
            json!({"client":id,"root":path.get_value()}),
        ))
    });
    dialog.show_modal();
    drop(job);
    dialog.destroy();
}
