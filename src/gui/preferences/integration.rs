use super::{Button, ButtonKind, SettingsCard, caption, theme};
use crate::external_import::registration;
#[cfg(windows)]
use registration::Association;
use wxdragon::prelude::*;

#[cfg(windows)]
fn presentation(state: Association) -> (&'static str, &'static str, &'static str) {
    match state {
        Association::User => ("已启用", "解除关联", "当前用户的导入链接由此版本打开。"),
        Association::Installer => ("已启用", "重新检查", "关联由 Windows 安装包管理。"),
        Association::OtherHub => ("其他位置", "切换到此版本", "当前关联指向另一份 Hub。"),
        Association::Absent => ("未启用", "启用关联", "允许网站通过导入链接打开 Hub。"),
        Association::Unknown => ("未知", "重新检查", "无法确认当前关联，原设置已保留。"),
    }
}

pub(super) fn web_import(card: &SettingsCard, frame: Frame) {
    let panel = card.panel;
    let row = BoxSizer::builder(Orientation::Horizontal).build();
    let title = StaticText::builder(&panel).with_label("网页导入").build();
    title.set_foreground_color(theme::theme().ink_primary);
    row.add(&title, 0, SizerFlag::AlignCenterVertical, 0);
    let state = StaticText::builder(&panel).with_label("未知").build();
    state.set_foreground_color(theme::theme().ink_secondary);
    row.add(
        &state,
        0,
        SizerFlag::AlignCenterVertical | SizerFlag::Left,
        panel.from_dip(theme::SPACE_MD),
    );
    row.add_stretch_spacer(1);
    let action = Button::builder(&panel)
        .with_label("重新注册")
        .with_size(Size::new(124, theme::CONTROL_HEIGHT))
        .with_kind(ButtonKind::Secondary)
        .build();
    row.add(&action, 0, SizerFlag::AlignCenterVertical, 0);
    card.body.add_sizer(
        &row,
        0,
        SizerFlag::Expand | SizerFlag::Bottom,
        panel.from_dip(4),
    );
    let help = caption(&panel, &card.body, "关联由系统管理，可重新注册此版本。");
    #[cfg(windows)]
    {
        let refresh = move || {
            let current = registration::association();
            let (label, button, detail) = presentation(current);
            state.set_label(label);
            action.set_label(button);
            action.set_name(&format!("网页导入：{button}"));
            help.set_label(detail);
            panel.layout();
            current
        };
        refresh();
        frame.on_activate(move |event| {
            if matches!(&event, WindowEventData::Activate(data) if data.is_active()) {
                refresh();
            }
            event.skip(true);
        });
        action.on_click(move |_| {
            let requested = action.get_label();
            let current = refresh();
            // A different copy may have registered since the settings page opened.
            if requested != presentation(current).1 {
                return;
            }
            let (result, success) = match current {
                Association::User => (registration::unregister(), "已解除当前用户的网页导入关联"),
                Association::OtherHub => (registration::register(), "网页导入已切换到此版本"),
                Association::Absent => (registration::register(), "已启用网页导入关联"),
                Association::Installer | Association::Unknown => return,
            };
            refresh();
            match result {
                Ok(()) => super::super::show_info(&frame, success),
                Err(e) => super::super::show_error(&frame, &e),
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = help;
        action.set_name("网页导入：重新注册");
        action.on_click(move |_| match registration::register() {
            Ok(()) => super::super::show_info(&frame, "已重新注册此版本的网页导入关联"),
            Err(e) => super::super::show_error(&frame, &e),
        });
    }
}
