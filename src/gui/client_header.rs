//! Shared client task bar. The caller binds the real client-specific actions.
use super::{
    controls::{Button, ButtonKind, Choice},
    theme,
};
use crate::desktop::clients::ClientId;
use serde_json::Value;
use std::{cell::RefCell, path::PathBuf, rc::Rc};
use wxdragon::prelude::*;

pub(super) struct ClientHeader {
    pub panel: Panel,
    pub tabs: Vec<Button>,
    pub launch: Button,
    pub reload: Button,
    pub check_clients: Option<Button>,
}

/// Shared settings structure; client controllers bind their supported actions.
#[derive(Clone)]
pub(super) struct ClientSettings {
    pub panel: Panel,
    pub files: Panel,
    #[cfg(all(test, windows))]
    pub view_files: Button,
    pub program: Button,
    pub folder: Button,
    pub download: Option<Button>,
    target: Choice,
    paths: StaticText,
    targets: Rc<RefCell<Vec<Value>>>,
}
pub(super) fn grouped_settings(client: ClientId) -> bool {
    matches!(
        client,
        ClientId::Codex
            | ClientId::Tiangong
            | ClientId::WorkBuddy
            | ClientId::DeepSeekHarness
            | ClientId::ZCode
    )
}

impl ClientSettings {
    pub fn new(parent: &Panel, client: ClientId) -> Self {
        use super::setting_groups::{divider, entry, setting_name, settings_group};
        let codex = client == ClientId::Codex;
        let grouped = grouped_settings(client);
        let own_card = grouped && !codex;
        let group = Panel::builder(parent).build();
        // Codex hosts the existing file controls inside its maintenance disclosure.
        let panel = if codex {
            let files = Panel::builder(&group).build();
            files.set_background_color(theme::theme().bg_card);
            files.hide();
            files
        } else {
            group.set_background_color(theme::theme().bg_app);
            group
        };
        let col = if own_card {
            settings_group(parent, panel, "程序与配置")
        } else {
            let col = BoxSizer::builder(Orientation::Vertical).build();
            panel.set_sizer(col, false);
            col
        };
        let intro = match client {
            ClientId::VsCode => Some(
                "模型用于 VS Code Chat；未更新时新建聊天。各 Profile 独立，保留客户端信任确认。",
            ),
            ClientId::WebStorm => {
                Some("AI Assistant 使用辅助插件，Air / ACP 使用代理组件；两种接入可以同时保留。")
            }
            _ => None,
        };
        if let Some(intro) = intro {
            let title = StaticText::builder(&panel).with_label("程序与配置").build();
            title.set_font(&theme::font(theme::TextRole::Title));
            title.set_foreground_color(theme::theme().ink_primary);
            col.add(&title, 0, SizerFlag::Bottom, panel.from_dip(12));
            let note = StaticText::builder(&panel).with_label(intro).build();
            note.set_foreground_color(theme::theme().ink_secondary);
            note.wrap(panel.from_dip(600));
            col.add(
                &note,
                0,
                SizerFlag::Expand | SizerFlag::Bottom,
                panel.from_dip(12),
            );
        }
        let program = Button::builder(&panel)
            .with_label("选择客户端程序")
            .with_kind(ButtonKind::Secondary)
            .with_size(Size::new(160, 36))
            .build();
        program.show(!matches!(
            client,
            ClientId::Codex | ClientId::WorkBuddy | ClientId::Tiangong
        ));
        let download = (client == ClientId::Tiangong).then(|| {
            let button = Button::builder(&panel)
                .with_label("下载天工 Work")
                .with_icon(super::visual::Icon::Tiangong)
                .with_kind(ButtonKind::Secondary)
                .build();
            button.set_name("tiangong-download");
            button.set_tooltip("选择 Windows 或 Mac 安装包，在默认浏览器中下载");
            button
        });
        let file_kind = if grouped {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        let files = Button::builder(&panel)
            .with_label("查看配置文件")
            .with_kind(file_kind)
            .with_size(Size::new(if grouped { 116 } else { 144 }, 36))
            .build();
        files.set_name("client-settings-files");
        if grouped {
            let program_action = match client {
                ClientId::Tiangong => download.map(|button| ("天工 Work", button)),
                ClientId::ZCode | ClientId::DeepSeekHarness => Some(("客户端程序", program)),
                _ => None,
            };
            if let Some((name, action)) = program_action {
                let row = entry(&panel, &col, 58);
                let title = StaticText::builder(&panel).with_label(name).build();
                title.set_foreground_color(theme::theme().ink_primary);
                row.add(&title, 1, SizerFlag::AlignCenterVertical, 0);
                row.add(&action, 0, SizerFlag::AlignCenterVertical, 0);
            }
            if codex || program_action.is_some() {
                divider(&panel, &col);
            }
            let row = entry(&panel, &col, 58);
            let hint = match client {
                ClientId::DeepSeekHarness => Some((
                    "按 Profile 生效",
                    "模型只应用于所选 Profile。\n重新打开会话后选择模型，已有手工配置保留。",
                )),
                ClientId::ZCode => Some((
                    "重开后在新任务中选择",
                    "重新打开 ZCode，在新任务中选择模型。\n已有手工模型规则保留。",
                )),
                _ => None,
            };
            if let Some((scope, help)) = hint {
                setting_name(
                    &panel,
                    &row,
                    super::text::GuiText::new(Default::default()),
                    "配置文件",
                    help,
                );
                let note = StaticText::builder(&panel).with_label(scope).build();
                note.set_foreground_color(theme::theme().ink_secondary);
                row.add(
                    &note,
                    0,
                    SizerFlag::AlignCenterVertical | SizerFlag::Left,
                    panel.from_dip(6),
                );
            } else {
                let title = StaticText::builder(&panel).with_label("配置文件").build();
                title.set_foreground_color(theme::theme().ink_primary);
                row.add(&title, 0, SizerFlag::AlignCenterVertical, 0);
            }
            row.add_stretch_spacer(1);
            row.add(&files, 0, SizerFlag::AlignCenterVertical, 0);
        } else {
            let actions = WrapSizer::builder(Orientation::Horizontal)
                .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
                .build();
            for b in [program, files] {
                actions.add(
                    &b,
                    0,
                    SizerFlag::Right | SizerFlag::Bottom,
                    panel.from_dip(8),
                );
            }
            col.add_sizer(&actions, 0, SizerFlag::Expand, 0);
        }
        let details = Panel::builder(&panel).build();
        details.set_background_color(panel.get_background_color());
        let dc = BoxSizer::builder(Orientation::Vertical).build();
        let target = Choice::builder(&details)
            .with_size(Size::new(260, 36))
            .build();
        dc.add(&target, 0, SizerFlag::Bottom, details.from_dip(10));
        let paths = StaticText::builder(&details)
            .with_label("正在读取配置位置…")
            .with_style(if grouped {
                StaticTextStyle::EllipsizeEnd
            } else {
                StaticTextStyle::Default
            })
            .build();
        paths.set_foreground_color(theme::theme().ink_secondary);
        let folder = Button::builder(&details)
            .with_label("打开配置文件夹")
            .with_kind(file_kind)
            .with_size(if grouped {
                Size::new(130, 36)
            } else {
                Size::new(160, 34)
            })
            .build();
        if grouped {
            paths.set_min_size(Size::new(0, -1));
            let row = BoxSizer::builder(Orientation::Horizontal).build();
            row.add(
                &paths,
                1,
                SizerFlag::AlignCenterVertical | SizerFlag::Right,
                details.from_dip(12),
            );
            row.add(&folder, 0, SizerFlag::AlignCenterVertical, 0);
            dc.add_sizer(
                &row,
                0,
                SizerFlag::Expand | SizerFlag::Bottom,
                details.from_dip(16),
            );
        } else {
            dc.add(
                &paths,
                0,
                SizerFlag::Expand | SizerFlag::Bottom,
                details.from_dip(12),
            );
            dc.add(&folder, 0, SizerFlag::default(), 0);
        }
        details.set_sizer(dc, false);
        details.hide();
        col.add(
            &details,
            0,
            SizerFlag::Expand | SizerFlag::Top,
            panel.from_dip(if grouped { 0 } else { 8 }),
        );
        files.on_click(move |_| {
            details.show(!details.is_shown());
            files.set_label(if details.is_shown() {
                "隐藏配置文件"
            } else {
                "查看配置文件"
            });
            if codex {
                panel.layout();
            }
            relayout_settings(group);
        });
        let ui = Self {
            panel: group,
            files: panel,
            #[cfg(all(test, windows))]
            view_files: files,
            program,
            folder,
            download,
            target,
            paths,
            targets: Default::default(),
        };
        let u = ui.clone();
        target.on_selection_changed(move |_| u.update(grouped));
        ui
    }
    pub fn set_targets(&self, view: &Value, client: ClientId) {
        let rows = view["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| v["client"] == client.key())
            .cloned()
            .collect::<Vec<_>>();
        if *self.targets.borrow() != rows {
            let selected = self.target.get_selection().and_then(|i| {
                self.targets
                    .borrow()
                    .get(i as usize)
                    .map(|v| v["id"].clone())
            });
            self.target.clear();
            for row in &rows {
                self.target.append(row["label"].as_str().unwrap_or("默认"));
            }
            if !rows.is_empty() {
                self.target.set_selection(
                    rows.iter()
                        .position(|v| Some(&v["id"]) == selected.as_ref())
                        .unwrap_or(0) as u32,
                );
            }
            *self.targets.borrow_mut() = rows;
        }
        self.target.show(self.targets.borrow().len() > 1);
        self.update(grouped_settings(client));
    }
    fn update(&self, grouped: bool) {
        let rows = self.targets.borrow();
        let label = if let Some(row) = rows.get(self.target.get_selection().unwrap_or(0) as usize) {
            let root = row["root"].as_str().unwrap_or("未提供");
            let model_directory = row["modelRoot"]
                .as_str()
                .filter(|path| Some(*path) != row["root"].as_str());
            if grouped {
                let mut text = format!("配置目录　{root}");
                if let Some(path) = model_directory {
                    text.push_str(&format!("\n模型配置目录　{path}"));
                }
                text
            } else {
                let model = model_directory
                    .map(|path| format!("模型配置目录\n{path}\n\n"))
                    .unwrap_or_default();
                format!("配置目录\n{root}\n\n{model}")
            }
        } else {
            "尚未读取到配置位置。请重新进入此客户端；读取失败时按页面提示处理。".into()
        };
        if grouped {
            self.paths.set_label(&label.replace('&', "&&"));
            self.paths.set_tooltip(&label);
            self.files.layout();
        } else {
            self.paths.set_label(&label);
            self.paths.wrap(
                (self.files.get_client_size().width - self.panel.from_dip(12))
                    .max(self.panel.from_dip(280)),
            );
        }
        self.folder.enable(!rows.is_empty());
        relayout_settings(self.panel);
    }
    pub fn directory(&self) -> Option<PathBuf> {
        self.targets
            .borrow()
            .get(self.target.get_selection().unwrap_or(0) as usize)?
            .get("root")?
            .as_str()
            .map(PathBuf::from)
    }
}

pub(super) fn relayout_settings(group: Panel) {
    group.layout();
    if let Some(host) = group.get_parent() {
        host.layout();
        if let Some(viewport) = host.get_parent() {
            viewport.layout();
        }
    }
}

impl ClientHeader {
    pub fn new(parent: &dyn WxWidget, client: ClientId) -> Self {
        Self::with_management(parent, client, false)
    }

    pub fn with_management(parent: &dyn WxWidget, client: ClientId, manage: bool) -> Self {
        let panel = Panel::builder(parent).build();
        panel.set_background_color(theme::theme().bg_app);
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let left = Panel::builder(&panel).build();
        left.set_background_color(theme::theme().bg_app);
        let wrap = WrapSizer::builder(Orientation::Horizontal)
            .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
            .build();
        let tabs = ["状态概览", "模型", "Skill", "MCP", "接入设置"]
            .into_iter()
            .chain(manage.then_some("客户端管理"))
            .map(|label| {
                let b = Button::builder(&left)
                    .with_label(label)
                    .with_kind(ButtonKind::Tab)
                    .with_size(Size::new(
                        match label {
                            "客户端管理" => 94,
                            "状态概览" | "接入设置" if manage => 80,
                            "模型" if manage => 52,
                            "状态概览" | "接入设置" => 88,
                            _ => 64,
                        },
                        38,
                    ))
                    .build();
                wrap.add(
                    &b,
                    0,
                    SizerFlag::Right | SizerFlag::Bottom,
                    left.from_dip(4),
                );
                if matches!(label, "Skill" | "MCP")
                    || (cfg!(target_os = "linux") && label == "状态概览")
                {
                    b.hide();
                }
                b
            })
            .collect::<Vec<_>>();
        tabs[if cfg!(target_os = "linux") { 1 } else { 0 }].set_selected(true);
        left.set_sizer(wrap, true);
        row.add(
            &left,
            1,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            panel.from_dip(12),
        );
        let launch = Button::builder(&panel)
            .with_label(if client == ClientId::Codex {
                "增强启动"
            } else {
                "启动客户端"
            })
            .with_kind(ButtonKind::Primary)
            .with_size(Size::new(
                if manage { 102 } else { 120 },
                theme::CONTROL_HEIGHT,
            ))
            .build();
        let reload = Button::builder(&panel).with_label("").build();
        // A hidden legacy command handle; all production refreshes are automatic.
        // Keeping it avoids changing the protected legacy editor service wiring.
        reload.hide();
        row.add(&launch, 0, SizerFlag::AlignCenterVertical, 0);
        if cfg!(target_os = "linux") {
            launch.hide();
        }
        let check_clients = manage.then(|| {
            let check = Button::builder(&panel)
                .with_label("检查更新")
                .with_kind(ButtonKind::Primary)
                .with_size(Size::new(102, theme::CONTROL_HEIGHT))
                .build();
            check.set_name("检查客户端更新");
            check.set_tooltip("检查 ChatGPT 桌面版和 Codex CLI 的官方版本");
            check.hide();
            row.add(&check, 0, SizerFlag::AlignCenterVertical, 0);
            check
        });
        panel.set_sizer(row, true);
        Self {
            panel,
            tabs,
            launch,
            reload,
            check_clients,
        }
    }
}
