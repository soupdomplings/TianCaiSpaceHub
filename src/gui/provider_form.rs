//! The provider editor's real field layout, independently renderable without
//! configuration, credentials, network, or a modal event loop.
use super::{
    CustomDataViewVirtualListModel, DataViewAlign, DataViewColumnFlags, DataViewCtrl, GuiText,
    ModelMappingModel, ModelMappingRows, Variant, apply_dataview_theme, dataview_table_style,
    model_mapping_cell, table_cell_attr,
};
use super::{controls::TextCtrl, theme, visual};
use std::{cell::RefCell, rc::Rc};
use wxdragon::prelude::*;

fn set_cell(rows: &ModelMappingRows, row: usize, col: usize, value: &Variant) -> bool {
    let mut rows = rows.borrow_mut();
    if let (2, Some(model), Some(on)) = (col, rows.get_mut(row), value.get_bool()) {
        model.multimodal = on;
        return true;
    }
    false
}

pub(super) fn model_table(
    parent: &Panel,
    layout: &BoxSizer,
    text: GuiText,
    switches: bool,
) -> (DataViewCtrl, ModelMappingRows, ModelMappingModel) {
    let rows: ModelMappingRows = Rc::new(RefCell::new(Vec::new()));
    let model = Rc::new(RefCell::new(CustomDataViewVirtualListModel::new(
        0,
        rows.clone(),
        model_mapping_cell,
        Some(set_cell),
        Some(|_: &ModelMappingRows, row, _| table_cell_attr(row)),
        None::<fn(&ModelMappingRows, usize, usize) -> bool>,
    )));
    let list = DataViewCtrl::builder(parent)
        .with_style(dataview_table_style(false))
        .with_size(visual::dip_size(parent, -1, 190))
        .build();
    apply_dataview_theme(&list);
    list.set_min_size(visual::dip_size(parent, 420, 160));
    for (i, title) in [
        text.ai_gw_upstream_model(),
        text.ai_gw_codex_model_aliases(),
    ]
    .iter()
    .enumerate()
    {
        list.append_text_column(
            title,
            i,
            parent.from_dip(150),
            DataViewAlign::Left,
            DataViewColumnFlags::Resizable,
        );
    }
    let switch_width = if switches { parent.from_dip(114) } else { 0 };
    if switches {
        let t = theme::theme();
        list.append_switch_column(
            text.ai_gw_multimodal(),
            2,
            switch_width,
            if t.is_dark {
                Colour::rgb(66, 148, 242)
            } else {
                Colour::rgb(20, 107, 206)
            },
            Colour::rgb(129, 140, 155),
        );
        list.set_row_height(parent.from_dip(38));
    }
    list.associate_model(&*model.borrow());
    list.on_size(move |event| {
        let width = list.get_client_size().width - switch_width - list.from_dip(20);
        if width > 0 {
            list.set_column_width(0, width / 2);
            list.set_column_width(1, width - width / 2);
        }
        event.skip(true);
    });
    let flags = SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top;
    layout.add(&list, 1, flags, 18);
    (list, rows, model)
}

pub(super) struct ProviderFields {
    pub grid: FlexGridSizer,
    pub inputs: [TextCtrl; 6],
    pub name_error: StaticText,
    pub chat_disable_reasoning: CheckBox,
}

#[cfg(all(test, windows))]
#[test]
fn native_multimodal_switch_keeps_selection_and_survives_model_refresh() {
    use super::{
        append_model_mapping_rows, model_mapping_aliases_by_upstream, native_model_review::capture,
        replace_model_mapping_rows, text_only_models,
    };
    use windows_sys::Win32::{
        Foundation::POINT,
        UI::WindowsAndMessaging::{
            ChildWindowFromPointEx, SendMessageW, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
        },
    };
    wxdragon::app::render_offscreen(|| {
        for (mode, width, name) in [
            (theme::ThemeMode::Light, 800, "provider-multimodal"),
            (theme::ThemeMode::Dark, 520, "provider-multimodal-narrow"),
        ] {
            theme::init(mode);
            let frame = Frame::builder()
                .with_title("hidden provider models")
                .build();
            frame.set_font(&theme::font(theme::TextRole::Body));
            frame.set_size(visual::dip_size(&frame, width, 310));
            let panel = Panel::builder(&frame).build();
            panel.set_background_color(theme::theme().bg_card);
            let layout = BoxSizer::builder(Orientation::Vertical).build();
            let (list, rows, model) =
                model_table(&panel, &layout, GuiText::new(super::GuiLocale::ZhCn), true);
            panel.set_sizer(layout, false);
            let root = BoxSizer::builder(Orientation::Vertical).build();
            root.add(&panel, 1, SizerFlag::Expand, 0);
            frame.set_sizer(root, false);
            let ids = ["MiniMax-M4", "MiniMax-M3", "MiniMax-M3.1-Flash"].map(String::from);
            let aliases = [("vision".into(), ids[0].clone())].into();
            replace_model_mapping_rows(&list, &rows, &model, &ids, &aliases, &Default::default());
            frame.layout();
            panel.layout();
            list.layout();
            assert!(!frame.is_shown());
            assert!(text_only_models(&rows).is_empty());
            assert_eq!(list.get_column_count(), 3);
            let selected = list.get_selected_row();
            let x = list.get_client_size().width - list.from_dip(66);
            let y = list.from_dip(57);
            let body = unsafe {
                ChildWindowFromPointEx(
                    list.get_handle(),
                    POINT {
                        x,
                        y: list.from_dip(84),
                    },
                    0,
                )
            };
            assert!(!body.is_null() && body != list.get_handle());
            let pos = ((y << 16) | x) as isize;
            // Only send window messages to this hidden control, never to the desktop.
            unsafe {
                SendMessageW(body, WM_LBUTTONDOWN, 1, pos);
                SendMessageW(body, WM_LBUTTONUP, 0, pos);
                SendMessageW(body, WM_LBUTTONDBLCLK, 1, pos);
                SendMessageW(body, WM_LBUTTONUP, 0, pos);
            }
            assert_eq!(list.get_selected_row(), selected);
            let disabled = text_only_models(&rows);
            assert_eq!(disabled, [ids[1].clone()].into());
            capture(&panel, name);
            let aliases = model_mapping_aliases_by_upstream(&rows);
            replace_model_mapping_rows(
                &list,
                &rows,
                &model,
                &[ids[1].clone(), ids[0].clone(), "new".into()],
                &aliases,
                &disabled,
            );
            append_model_mapping_rows(
                &list,
                &rows,
                &model,
                ["manual".into(), ids[1].clone()],
                None,
            );
            assert_eq!(rows.borrow().len(), 4);
            assert_eq!(rows.borrow()[1].codex_models, ["vision"]);
            assert_eq!(text_only_models(&rows), disabled);
            assert!(set_cell(&rows, 0, 2, &true.into()));
            assert!(text_only_models(&rows).is_empty());
            frame.destroy();
        }
    })
    .unwrap();
}
impl ProviderFields {
    pub fn new(
        parent: &Panel,
        labels: [&str; 6],
        protocol: &str,
        reasoning: &str,
        models_help: &str,
        text: GuiText,
    ) -> Self {
        let grid = FlexGridSizer::builder(0, 2)
            .with_vgap(parent.from_dip(10))
            .with_hgap(parent.from_dip(14))
            .build();
        grid.add_growable_col(1, 1);
        let name_error = StaticText::builder(parent).build();
        name_error.set_foreground_color(theme::theme().error);
        name_error.set_font(&theme::font(theme::TextRole::Caption));
        name_error.set_min_size(Size::new(0, -1));
        name_error.hide();
        let inputs = std::array::from_fn(|i| {
            let label = StaticText::builder(parent).with_label(labels[i]).build();
            label.set_foreground_color(theme::theme().ink_secondary);
            label.wrap(parent.from_dip(118));
            if i == 0 {
                let row = BoxSizer::builder(Orientation::Horizontal).build();
                let info = super::setting_groups::info_button(
                    parent,
                    text,
                    text.ai_gw_api_protocol(),
                    text.ai_gw_protocol_help(),
                );
                row.add(&label, 0, SizerFlag::AlignCenterVertical, 0);
                row.add(&info, 0, SizerFlag::AlignCenterVertical, 0);
                grid.add_sizer(&row, 0, SizerFlag::AlignCenterVertical, 0);
            } else {
                grid.add(&label, 0, SizerFlag::AlignCenterVertical, 0);
            }
            let input = TextCtrl::builder(parent)
                .with_value(if i == 0 {
                    protocol
                } else if i == 5 {
                    "100"
                } else {
                    ""
                })
                .build();
            input.set_min_size(visual::dip_size(&input, 220, 36));
            if i == 1 {
                let name_stack = BoxSizer::builder(Orientation::Vertical).build();
                name_stack.add(&input, 0, SizerFlag::Expand, 0);
                name_stack.add(
                    &name_error,
                    0,
                    SizerFlag::Expand | SizerFlag::Top,
                    parent.from_dip(4),
                );
                grid.add_sizer(&name_stack, 1, SizerFlag::Expand, 0);
            } else {
                grid.add(&input, 1, SizerFlag::Expand, 0);
            }
            input
        });
        inputs[0].set_editable(false);
        inputs[3].set_tooltip(models_help);
        let spacer = StaticText::builder(parent).with_label("").build();
        grid.add(&spacer, 0, SizerFlag::default(), 0);
        let chat_disable_reasoning = CheckBox::builder(parent).with_label(reasoning).build();
        chat_disable_reasoning.set_foreground_color(theme::theme().ink_primary);
        grid.add(&chat_disable_reasoning, 0, SizerFlag::Expand, 0);
        Self {
            grid,
            inputs,
            name_error,
            chat_disable_reasoning,
        }
    }
}
