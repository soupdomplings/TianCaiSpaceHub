//! Shared desktop settings rows, surfaces and keyboard-accessible field help.
use super::{
    controls::{self, Button, ButtonKind},
    text::{GuiLocale, GuiText},
    theme,
};
use wxdragon::{prelude::*, sizers::Sizer};

pub(crate) fn settings_host(viewport: &ScrolledWindow) -> Panel {
    let bg = theme::theme().bg_app;
    viewport.set_scroll_rate(0, viewport.from_dip(10));
    viewport.set_background_color(bg);
    let host = Panel::builder(viewport).build();
    host.set_background_color(bg);
    host.set_sizer(BoxSizer::builder(Orientation::Vertical).build(), true);
    // Keep the column centred, letting the vertical sizer shrink it on narrow screens.
    host.set_min_size(Size::new(host.from_dip(925), -1));
    let layout = BoxSizer::builder(Orientation::Vertical).build();
    layout.add(&host, 1, SizerFlag::AlignCenterHorizontal, 0);
    super::shell::inset_page_content(viewport, layout);
    host
}

pub(crate) fn settings_group(host: &Panel, card: Panel, title: &str) -> BoxSizer {
    let column = host.get_sizer().expect("client settings layout");
    let label = StaticText::builder(host).with_label(title).build();
    let mut heading = theme::font(theme::TextRole::Body);
    heading.set_weight(FontWeight::SemiBold);
    label.set_font(&heading);
    label.set_foreground_color(theme::theme().ink_secondary);
    column.add(
        &label,
        0,
        SizerFlag::Left | SizerFlag::Bottom,
        host.from_dip(6),
    );
    controls::paint_surface_with_border(card, 16, || Some(theme::theme().divider));
    let outer = BoxSizer::builder(Orientation::Vertical).build();
    let body = BoxSizer::builder(Orientation::Vertical).build();
    outer.add_sizer(
        &body,
        1,
        SizerFlag::Left | SizerFlag::Right | SizerFlag::Expand,
        card.from_dip(20),
    );
    card.set_sizer(outer, false);
    column.add(
        &card,
        0,
        SizerFlag::Expand | SizerFlag::Bottom,
        host.from_dip(16),
    );
    body
}

pub(crate) fn divider(parent: &Panel, section: &Sizer) {
    let line = Panel::builder(parent).build();
    line.set_background_color(theme::theme().divider);
    line.set_min_size(Size::new(1, 1));
    section.add(&line, 0, SizerFlag::Expand, 0);
}

// A hidden action must not change the height of a settings row.
pub(crate) fn entry(parent: &Panel, section: &Sizer, height: i32) -> BoxSizer {
    let row = BoxSizer::builder(Orientation::Horizontal).build();
    let minimum = BoxSizer::builder(Orientation::Vertical).build();
    minimum.add_spacer(parent.from_dip(height));
    row.add_sizer(&minimum, 0, SizerFlag::default(), 0);
    section.add_sizer(&row, 0, SizerFlag::Expand, 0);
    row
}

pub(crate) fn setting_help(parent: &Panel, text: GuiText, title: &str, help: &str) -> Dialog {
    let dialog = Dialog::builder(parent, title).build();
    super::motion::install_dialog(dialog);
    let t = theme::theme();
    dialog.set_background_color(t.bg_card);
    dialog.set_font(&theme::font(theme::TextRole::Body));
    let column = BoxSizer::builder(Orientation::Vertical).build();
    let heading = StaticText::builder(&dialog).with_label(title).build();
    heading.set_font(&theme::font(theme::TextRole::PageTitle));
    heading.set_foreground_color(t.ink_primary);
    column.add(&heading, 0, SizerFlag::Bottom, dialog.from_dip(12));

    let body = StaticText::builder(&dialog).with_label(help).build();
    body.set_foreground_color(t.ink_primary);
    let width = dialog.from_dip(422);
    body.wrap(width);
    body.set_min_size(Size::new(width, -1));
    column.add(
        &body,
        0,
        SizerFlag::Expand | SizerFlag::Bottom,
        dialog.from_dip(22),
    );

    let close = Button::builder(&dialog)
        .with_id(ID_CANCEL)
        .with_label(text.close())
        .with_size(Size::new(64, 36))
        .build();
    close.on_click(move |_| dialog.end_modal(ID_CANCEL));
    column.add(&close, 0, SizerFlag::AlignRight, 0);
    let outer = BoxSizer::builder(Orientation::Vertical).build();
    outer.add_sizer(
        &column,
        1,
        SizerFlag::Expand | SizerFlag::All,
        dialog.from_dip(24),
    );
    dialog.set_sizer_and_fit(outer, true);
    dialog.set_escape_id(ID_CANCEL);
    dialog.centre();
    dialog
}

pub(crate) fn setting_name(
    parent: &Panel,
    row: &BoxSizer,
    text: GuiText,
    title: &'static str,
    help: &'static str,
) {
    let label = StaticText::builder(parent).with_label(title).build();
    label.set_foreground_color(theme::theme().ink_primary);
    label.set_tooltip(help);
    row.add(
        &label,
        0,
        SizerFlag::AlignCenterVertical | SizerFlag::Right,
        parent.from_dip(6),
    );
    row.add(
        &info_button(parent, text, title, help),
        0,
        SizerFlag::AlignCenterVertical,
        0,
    );
}

pub(crate) fn info_button(
    parent: &Panel,
    text: GuiText,
    title: &'static str,
    help: &'static str,
) -> Button {
    let info = Button::builder(parent)
        .with_kind(ButtonKind::Info)
        .with_label(&format!(
            "{}{}",
            if text.locale == GuiLocale::ZhCn {
                "了解"
            } else {
                "About "
            },
            title
        ))
        .with_size(Size::new(26, 30))
        .build();
    info.set_name(&format!("{title} · ⓘ"));
    info.set_tooltip(help);
    let owner = *parent;
    info.on_click(move |_| {
        let dialog = setting_help(&owner, text, title, help);
        dialog.show_modal();
        dialog.destroy();
    });
    info
}
