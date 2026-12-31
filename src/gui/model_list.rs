//! Lightweight, borderless model navigation. Native buttons retain keyboard
//! focus and accessibility; selection changes are separate from data refreshes.
use super::{
    controls::{Button, ButtonKind},
    theme, visual,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wxdragon::prelude::*;

type Changed = Rc<dyn Fn(())>;
type Remove = Rc<dyn Fn(u32)>;

struct Row {
    panel: Panel,
    name: Button,
    remove: Button,
    label: String,
    action: Option<String>,
}

impl Row {
    fn set_label(&mut self, index: usize, label: &str) {
        if self.label != label {
            self.label = label.to_owned();
            self.name.set_label(label);
            self.name.set_name(&format!("client-model-{index}"));
            self.name.set_tooltip(label);
            self.update_action();
        }
    }

    fn update_action(&self) {
        self.remove.enable(self.action.is_some());
        if let Some(action) = &self.action {
            let label = format!("{action} · {}", self.label);
            self.remove.set_label(&label);
            self.remove.set_tooltip(&label);
        } else {
            self.remove.set_label("");
            self.remove.set_tooltip("");
        }
    }
}

pub(super) fn confirm_model_removal(
    parent: &dyn WxWidget,
    text: super::text::GuiText,
    client_name: &str,
    model_name: &str,
    source: Option<&str>,
) -> bool {
    use super::text::GuiLocale;
    let name = match source.filter(|s| !s.is_empty()) {
        Some(source) => format!("{model_name} · {source}"),
        None => model_name.to_owned(),
    };
    let (title, message, action, cancel) = match text.locale {
        GuiLocale::ZhCn => (
            format!("从 {client_name} 移除模型？"),
            format!("将移除「{name}」及其 Hub 专用渠道。来源渠道和其他模型会保留。"),
            "移除模型",
            "取消",
        ),
        GuiLocale::EnUs => (
            format!("Remove model from {client_name}?"),
            format!(
                "This removes “{name}” and its dedicated Hub channel. Its source channel and other models are kept."
            ),
            "Remove model",
            "Cancel",
        ),
    };
    super::feedback::confirm_removal(parent, &title, &message, action, cancel)
}

#[derive(Clone)]
pub(super) struct ModelList {
    page: ScrolledWindow,
    rows: Rc<RefCell<Vec<Row>>>,
    selected: Rc<Cell<Option<u32>>>,
    changed: Rc<RefCell<Option<Changed>>>,
    remove: Rc<RefCell<Option<Remove>>>,
}
impl ModelList {
    pub fn new(parent: &dyn WxWidget) -> Self {
        let page = ScrolledWindow::builder(parent)
            .with_style(ScrolledWindowStyle::VScroll)
            .build();
        page.set_background_color(theme::theme().bg_app);
        page.set_scroll_rate(0, page.from_dip(10));
        page.show_scroll_indicators(false);
        page.set_min_size(visual::dip_size(&page, 170, 120));
        page.set_max_size(visual::dip_size(&page, 206, -1));
        page.set_sizer(BoxSizer::builder(Orientation::Vertical).build(), true);
        Self {
            page,
            rows: Default::default(),
            selected: Default::default(),
            changed: Default::default(),
            remove: Default::default(),
        }
    }
    fn make_row(&self, index: u32, label: &str) -> Row {
        let panel = Panel::builder(&self.page).build();
        panel.set_background_color(theme::theme().bg_app);
        let line = BoxSizer::builder(Orientation::Horizontal).build();
        let name = Button::builder(&panel)
            .with_label(label)
            .with_kind(ButtonKind::ModelName)
            .with_size(Size::new(0, 38))
            .build();
        name.set_tooltip(label);
        name.set_name(&format!("client-model-{index}"));
        let list = self.clone();
        name.on_click(move |_| {
            list.set_selection(index, true);
            let changed = list.changed.borrow().clone();
            if let Some(changed) = changed {
                changed(());
            }
        });
        let remove = Button::builder(&panel)
            .with_kind(ButtonKind::ModelRemove)
            .with_size(Size::new(32, 38))
            .build();
        remove.enable(false);
        let handler = self.remove.clone();
        remove.on_click(move |_| {
            let handler = handler.borrow().clone();
            if let Some(handler) = handler {
                handler(index);
            }
        });
        // Keep both hit targets in the tab order. Only the glyph changes on
        // hover or keyboard focus; neither row geometry nor selection changes.
        for (button, peer) in [(name, remove), (remove, name)] {
            button.on_mouse_enter(move |e| {
                peer.set_peer_hovered(true);
                e.skip(true);
            });
            button.on_mouse_leave(move |e| {
                peer.set_peer_hovered(false);
                e.skip(true);
            });
        }
        line.add(&name, 1, SizerFlag::Expand, 0);
        line.add(&remove, 0, SizerFlag::Expand, 0);
        panel.set_sizer(line, true);
        if let Some(s) = self.page.get_sizer() {
            s.add(
                &panel,
                0,
                SizerFlag::Expand | SizerFlag::Bottom,
                self.page.from_dip(4),
            );
        }
        Row {
            panel,
            name,
            remove,
            label: label.to_owned(),
            action: None,
        }
    }

    pub fn replace(&self, labels: &[String]) {
        let mut rows = self.rows.borrow_mut();
        let resized = rows.len() != labels.len();
        for (i, label) in labels.iter().enumerate() {
            if let Some(row) = rows.get_mut(i) {
                row.set_label(i, label);
            } else {
                rows.push(self.make_row(i as u32, label));
            }
        }
        if !resized {
            return;
        }
        // A draft may disappear from inside its own native command event.
        // Remove it from layout now and release its controls after dispatch.
        for row in rows.drain(labels.len()..) {
            row.name.set_name("");
            row.remove.enable(false);
            let panel = row.panel;
            panel.hide();
            call_after(Box::new(move || {
                if panel.is_valid() {
                    panel.destroy();
                }
            }));
        }
        if self
            .selected
            .get()
            .is_some_and(|i| i as usize >= labels.len())
        {
            self.selected.set(None);
        }
        drop(rows);
        self.page.layout();
        self.page.fit_inside();
    }

    pub fn set_selection(&self, index: u32, select: bool) {
        let rows = self.rows.borrow();
        let next = (select && (index as usize) < rows.len()).then_some(index);
        let previous = self.selected.replace(next);
        if previous == next {
            return;
        }
        for i in [previous, next].into_iter().flatten() {
            if let Some(row) = rows.get(i as usize) {
                row.name.set_selected(Some(i) == next);
                row.remove.set_selected(Some(i) == next);
            }
        }
    }

    pub fn set_row_label(&self, index: usize, label: &str) {
        if let Some(row) = self.rows.borrow_mut().get_mut(index) {
            row.set_label(index, label);
        }
    }

    pub fn on_remove(&self, remove: impl Fn(u32) + 'static) {
        *self.remove.borrow_mut() = Some(Rc::new(remove));
    }

    pub fn set_remove_action(&self, index: u32, action: Option<&str>) {
        if let Some(row) = self.rows.borrow_mut().get_mut(index as usize)
            && row.action.as_deref() != action
        {
            row.action = action.map(str::to_owned);
            row.update_action();
        }
    }

    #[cfg(all(test, windows))]
    pub fn review_remove(&self, index: u32) -> Button {
        let rows = self.rows.borrow();
        for (i, row) in rows.iter().enumerate() {
            row.remove.set_peer_hovered(i == index as usize);
            row.name.set_peer_hovered(i == index as usize);
        }
        rows[index as usize].remove
    }

    pub fn get_selection(&self) -> Option<u32> {
        self.selected.get()
    }
    pub fn on_selection_changed(&self, changed: impl Fn(()) + 'static) {
        *self.changed.borrow_mut() = Some(Rc::new(changed));
    }
}
impl WxWidget for ModelList {
    fn handle_ptr(&self) -> *mut wxdragon::ffi::wxd_Window_t {
        self.page.handle_ptr()
    }
    fn is_valid(&self) -> bool {
        self.page.is_valid()
    }
}
