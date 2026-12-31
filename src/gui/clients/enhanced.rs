//! ChatGPT overview: one volatile record, separate from the live connection graph.
mod summary;
#[cfg(test)]
mod tests;

use crate::gui::{
    api::ApiClient,
    controls::{Button, ButtonKind},
    feedback, theme,
    visual::{self, Canvas, Icon},
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
use summary::{GROUPS, PER_GROUP, Row, Snapshot, State, TOTAL};
use wxdragon::{dc::GraphicsDC, prelude::*, timer::Timer, widgets::action_button::ActionButton};

const AUTO_SECONDS: [u64; 3] = [3, 10, 30];
type Reply = Result<Option<Value>, String>;

struct Check {
    manual: bool,
    rx: Receiver<Reply>,
}

struct Rechecks {
    launch_id: String,
    started: Instant,
    next: usize,
    pending: Option<Check>,
}

enum ResultEvent {
    Updated(Value),
    Disconnected,
    Retry,
}

impl Rechecks {
    fn new(success: bool, report: Option<&Value>, now: Instant) -> Option<Self> {
        let id = report?["launchId"].as_str()?;
        (success && !id.trim().is_empty()).then(|| Self {
            launch_id: id.to_owned(),
            started: now,
            next: 0,
            pending: None,
        })
    }

    fn delay(&self, now: Instant) -> Option<Duration> {
        if self.pending.is_some() {
            return Some(Duration::from_millis(120));
        }
        AUTO_SECONDS.get(self.next).map(|seconds| {
            Duration::from_secs(*seconds)
                .saturating_sub(now.saturating_duration_since(self.started))
        })
    }

    fn poll(
        &mut self,
        now: Instant,
        manual: bool,
        start: impl FnOnce(&str) -> Receiver<Reply>,
    ) -> Option<ResultEvent> {
        // A manual check in flight also satisfies any deadline it crosses.
        // Waking after a sleep consumes missed deadlines in one request.
        let previous = self.next;
        while AUTO_SECONDS.get(self.next).is_some_and(|sec| {
            now.saturating_duration_since(self.started) >= Duration::from_secs(*sec)
        }) {
            self.next += 1;
        }
        if let Some(check) = self.pending.as_mut() {
            check.manual |= manual;
            let event = match check.rx.try_recv() {
                Err(TryRecvError::Empty) => return None,
                Ok(Ok(Some(report)))
                    if report["launchId"].as_str() == Some(self.launch_id.as_str()) =>
                {
                    Some(ResultEvent::Updated(report))
                }
                Ok(Ok(None)) => Some(ResultEvent::Disconnected),
                _ if check.manual => Some(ResultEvent::Retry),
                _ => None,
            };
            self.pending = None;
            return event;
        }
        if manual || self.next != previous {
            self.pending = Some(Check {
                manual,
                rx: start(&self.launch_id),
            });
        }
        None
    }
}

pub(super) struct Overview {
    panel: Panel,
    page: ScrolledWindow,
    api: ApiClient,
    timer: Timer<Panel>,
    checks: RefCell<Option<Rechecks>>,
    notice: Cell<&'static str>,
    recheck: Button,
    all: Button,
    toggles: [Button; GROUPS.len()],
    expanded: Cell<[bool; GROUPS.len()]>,
    items: [ActionButton; TOTAL],
    snapshot: RefCell<Option<Rc<Snapshot>>>,
    layout: RefCell<Layout>,
    resizing: Cell<bool>,
}

impl Overview {
    pub(super) fn new(
        page: ScrolledWindow,
        sizer: &BoxSizer,
        frame: Frame,
        api: ApiClient,
    ) -> Rc<Self> {
        let t = theme::theme();
        let panel = Panel::builder(&page)
            .with_style(PanelStyle::TabTraversal)
            .build();
        panel.set_background_style(BackgroundStyle::Paint);
        panel.set_background_color(t.bg_app);
        panel.set_font(&theme::font(theme::TextRole::Body));
        panel.set_min_size(visual::dip_size(&panel, 320, 124));
        panel.set_name("增强启动");
        sizer.add(&panel, 0, SizerFlag::Expand, 0);
        let recheck = Button::builder(&panel)
            .with_label("重新检测")
            .with_kind(ButtonKind::Secondary)
            .with_icon(Icon::Refresh)
            .with_size(Size::new(110, 34))
            .build();
        recheck.hide();
        let all = Button::builder(&panel)
            .with_label("全部详情")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(84, 34))
            .build();
        all.set_foreground_color(t.accent);
        all.hide();
        let toggles = GROUPS.map(|group| {
            let button = Button::builder(&panel)
                .with_kind(ButtonKind::Ghost)
                .with_label("展开全部")
                .with_size(Size::new(84, 34))
                .build();
            button.set_name(group);
            button.set_foreground_color(t.accent);
            button.hide();
            button
        });
        let items = std::array::from_fn(|_| {
            let button = ActionButton::new(&panel, ID_ANY as i32, "");
            button.set_background_color(t.bg_card);
            button.hide();
            button
        });
        let view = Rc::new(Self {
            panel,
            page,
            api,
            timer: Timer::new(&panel),
            checks: RefCell::default(),
            notice: Cell::new(""),
            recheck,
            all,
            toggles,
            expanded: Cell::default(),
            items,
            snapshot: RefCell::default(),
            layout: RefCell::default(),
            resizing: Cell::default(),
        });
        let weak = Rc::downgrade(&view);
        view.timer.on_tick(move |_| {
            if let Some(view) = weak.upgrade() {
                view.check(false);
            }
        });
        let weak = Rc::downgrade(&view);
        recheck.on_click(move |_| {
            if let Some(view) = weak.upgrade() {
                view.check(true);
            }
        });
        let weak = Rc::downgrade(&view);
        panel.on_size(move |event| {
            if let Some(view) = weak.upgrade() {
                view.reflow();
            }
            event.skip(true);
        });
        let weak = Rc::downgrade(&view);
        panel.on_paint(move |_| {
            let base = AutoBufferedPaintDC::new(&panel);
            let dc = GraphicsDC::new(&base);
            if let Some(view) = weak.upgrade() {
                view.paint(&Canvas::new(&dc, visual::scale(&panel)));
            }
        });
        let weak = Rc::downgrade(&view);
        all.on_click(move |_| {
            if let Some(view) = weak.upgrade() {
                let message = view
                    .snapshot
                    .borrow()
                    .as_deref()
                    .map(|s| format!("{}\n\n{}", view.check_hint(), s.details()));
                if let Some(message) = message {
                    feedback::information(&frame, "增强启动详情", &message);
                }
            }
        });
        for (group, toggle) in toggles.into_iter().enumerate() {
            let weak = Rc::downgrade(&view);
            toggle.on_click(move |_| {
                if let Some(view) = weak.upgrade() {
                    let mut expanded = view.expanded.get();
                    expanded[group] = !expanded[group];
                    view.expanded.set(expanded);
                    view.reflow();
                }
            });
        }
        for (index, button) in items.into_iter().enumerate() {
            let weak = Rc::downgrade(&view);
            button.on_click(move |_| {
                let Some(view) = weak.upgrade() else {
                    return;
                };
                let snapshot = view.snapshot.borrow().clone();
                if let Some(snapshot) = snapshot {
                    let row = &snapshot.rows[index];
                    let detail = if row.state == State::Loading {
                        format!("{}\n\n{}", row.detail, view.check_hint())
                    } else {
                        row.detail.clone()
                    };
                    feedback::information(
                        &frame,
                        &format!("{} · {}", row.name, row.value),
                        &detail,
                    );
                }
            });
            let weak = Rc::downgrade(&view);
            button.on_paint(move |_| {
                let base = AutoBufferedPaintDC::new(&button);
                let dc = GraphicsDC::new(&base);
                if let Some(snapshot) = weak.upgrade().and_then(|v| v.snapshot.borrow().clone()) {
                    draw_item(
                        &Canvas::new(&dc, visual::scale(&button)),
                        button,
                        &snapshot.rows[index],
                    );
                }
            });
        }
        view
    }

    pub(super) fn record(&self, success: bool, report: Option<&Value>) {
        self.timer.stop();
        self.checks
            .replace(Rechecks::new(success, report, Instant::now()));
        self.notice.set(if !success {
            "启动未完成，无法复检"
        } else if self.checks.borrow().is_none() {
            "此记录不支持复检"
        } else {
            ""
        });
        let now = DateTime::now();
        let completed = format!(
            "{} 月 {} 日  {:02}:{:02}:{:02}",
            now.month(),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
        self.expanded.set([false; GROUPS.len()]);
        self.display(Snapshot::new(success, report, completed));
        self.arm();
    }

    // Each launch owns a separate receiver. Discard it on exit or replacement,
    // so even a late successful response cannot change a newer launch.
    pub(super) fn invalidate(&self) {
        self.timer.stop();
        if self.checks.take().is_some() {
            self.notice.set("已断开，保留原结果");
            self.update_button();
            self.reflow();
        }
    }

    fn arm(&self) {
        if let Some(delay) = self
            .checks
            .borrow()
            .as_ref()
            .and_then(|c| c.delay(Instant::now()))
        {
            self.timer.start(delay.as_millis().max(1) as i32, true);
        }
    }

    fn check(&self, manual: bool) {
        let event = {
            let mut checks = self.checks.borrow_mut();
            let Some(checks) = checks.as_mut() else {
                return;
            };
            checks.poll(Instant::now(), manual, |id| {
                let (tx, rx) = mpsc::channel();
                let id = id.to_owned();
                let api = self.api.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(api.recheck_enhanced_launch(&id));
                });
                rx
            })
        };
        match event {
            Some(ResultEvent::Updated(report)) => {
                let current = self.snapshot.borrow().clone();
                if let Some(current) = current {
                    self.notice.set("");
                    let now = DateTime::now();
                    let at = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
                    self.display(current.refreshed(&report, at));
                }
            }
            Some(ResultEvent::Disconnected) => return self.invalidate(),
            Some(ResultEvent::Retry) => {
                self.notice.set("检测失败，请重试");
                self.update_button();
                self.reflow();
            }
            None if manual => self.update_button(),
            None => (),
        }
        self.arm();
    }

    fn check_hint(&self) -> &'static str {
        if self.checks.borrow().is_some() {
            "启动成功后第 3、10、30 秒自动检测。打开对应功能后，可随时点“重新检测”。"
        } else {
            "当前记录无法重新检测。请完全退出 ChatGPT，再从新版 Hub 增强启动。"
        }
    }

    fn update_button(&self) {
        let checks = self.checks.borrow();
        let busy = checks
            .as_ref()
            .and_then(|c| c.pending.as_ref())
            .is_some_and(|c| c.manual);
        let enabled = checks.is_some() && !busy;
        self.recheck.enable(enabled);
        self.recheck
            .set_label(if busy { "检测中…" } else { "重新检测" });
        self.recheck.set_tooltip(self.check_hint());
    }

    fn display(&self, snapshot: Snapshot) {
        let snapshot = Rc::new(snapshot);
        self.snapshot.replace(Some(snapshot.clone()));
        self.recheck.show(true);
        self.update_button();
        self.all.show(true);
        self.all.set_name(&format!(
            "增强启动，{}，{}，全部详情",
            snapshot.outcome(),
            snapshot.timing
        ));
        for (button, row) in self.items.iter().zip(&snapshot.rows) {
            button.set_label(&format!(
                "{}，{}，{}，查看详情",
                row.name,
                row.value,
                row.state.label()
            ));
        }
        self.reflow();
    }

    pub(super) fn reflow(&self) {
        if self.resizing.replace(true) {
            return;
        }
        let panel = self.panel;
        let scale = visual::scale(&panel);
        let dip = |px: i32| (px as f64 / scale).ceil() as i32;
        let min_width = 320;
        let original_width = panel.get_client_size().width;
        let width = dip(original_width).max(min_width);
        let snapshot = self.snapshot.borrow().clone();
        let layout = Layout::measure(
            width,
            snapshot.as_deref(),
            self.expanded.get(),
            self.notice.get(),
            |s| dip(panel.get_text_extent(s).width),
            dip(panel.get_char_height()),
        );
        let height = layout.card.y + layout.card.height + 4;
        let position = |control: &dyn WxWidget, r: Rect| {
            control.set_size_with_pos(
                panel.from_dip(r.x),
                panel.from_dip(r.y),
                panel.from_dip(r.width),
                panel.from_dip(r.height),
            );
            control.refresh(false, None);
        };
        if snapshot.is_some() {
            position(&self.recheck, layout.recheck);
            position(&self.all, layout.all);
            for (i, button) in self.toggles.iter().enumerate() {
                let visible = layout.toggles[i].width > 0;
                if visible {
                    let caption = if self.expanded.get()[i] {
                        "收起"
                    } else {
                        "展开全部"
                    };
                    button.set_label(caption);
                    button.set_name(&format!(
                        "{}，{}，{caption}",
                        GROUPS[i], layout.summaries[i]
                    ));
                    position(button, layout.toggles[i]);
                }
                button.show(visible);
            }
            for (button, rect) in self.items.iter().zip(layout.items) {
                if rect.width > 0 {
                    position(button, rect);
                }
                button.show(rect.width > 0);
            }
        }
        self.layout.replace(layout);
        let min_size = visual::dip_size(&panel, min_width, height);
        if panel.get_min_size() != min_size {
            panel.set_min_size(min_size);
            self.page.layout();
            self.page.fit_inside();
        }
        panel.refresh(false, None);
        self.resizing.set(false);
        // Showing the outer scrollbar can synchronously reduce the available
        // width while the size event above is guarded against re-entry.
        if panel.get_client_size().width != original_width {
            self.reflow();
        }
    }

    fn paint(&self, c: &Canvas<'_>) {
        let t = theme::theme();
        c.clear(t.bg_app);
        let layout = self.layout.borrow();
        let card = layout.card;
        if card.width <= 0 {
            return;
        }
        let x = card.x;
        c.label(
            "增强启动",
            Rect::new(x, 8, 84, 34),
            18,
            true,
            t.ink_primary,
            false,
        );
        let snapshot = self.snapshot.borrow();
        let Some(snapshot) = snapshot.as_deref() else {
            c.rounded(card, 12, t.bg_app, Some(t.border));
            if card.width >= 456 {
                c.label(
                    "暂无记录。点击右上角「增强启动」后，可在这里查看结果。",
                    card,
                    14,
                    false,
                    t.ink_secondary,
                    true,
                );
            } else {
                c.label(
                    "暂无记录。点击右上角「增强启动」后，",
                    Rect::new(x, card.y + 12, card.width, 23),
                    14,
                    false,
                    t.ink_secondary,
                    true,
                );
                c.label(
                    "可在这里查看结果。",
                    Rect::new(x, card.y + 35, card.width, 23),
                    14,
                    false,
                    t.ink_secondary,
                    true,
                );
            }
            return;
        };
        let status = if snapshot.success { t.ok } else { t.error };
        c.dot(x + 88, 25, 4, status);
        c.label(
            snapshot.outcome(),
            Rect::new(x + 98, 8, 56, 34),
            14,
            true,
            status,
            false,
        );
        for ((state, label), rect) in snapshot.counts.iter().zip(&layout.counts) {
            let color = match state {
                State::Identified => t.accent,
                State::Attention => t.warn,
                State::Failed => t.error,
                _ => t.ink_secondary,
            };
            c.label(label, *rect, 13, false, color, false);
        }
        c.label(
            &snapshot.timing,
            layout.timing,
            13,
            false,
            t.ink_muted,
            false,
        );
        if let Some((rect, text)) = &layout.notice {
            c.label(
                text,
                *rect,
                13,
                false,
                if self.notice.get().is_empty() {
                    t.ink_muted
                } else {
                    t.warn
                },
                false,
            );
        }
        c.rounded(card, 12, t.bg_card, Some(t.divider));
        let icons = [Icon::Settings, Icon::Model, Icon::Channel];
        for (i, group) in layout.groups.iter().enumerate() {
            if i != 0 {
                let (a, b) = if layout.stacked {
                    (
                        Point::new(group.x + 16, group.y),
                        Point::new(group.x + group.width - 16, group.y),
                    )
                } else {
                    (
                        Point::new(group.x, group.y + 14),
                        Point::new(group.x, group.y + group.height - 14),
                    )
                };
                c.line(a, b, t.divider, false);
            }
            let left = group.x + (group.width / 18).clamp(12, 20) + 7;
            c.label(
                &layout.summaries[i],
                Rect::new(left, group.y + 37, group.width - 42, 24),
                13,
                false,
                t.ink_secondary,
                false,
            );
            c.icon(icons[i], Rect::new(left, group.y + 16, 18, 18), t.accent);
            c.label(
                GROUPS[i],
                Rect::new(
                    left + 26,
                    group.y + 12,
                    group.width - 65 - layout.toggles[i].width,
                    26,
                ),
                15,
                true,
                t.ink_primary,
                false,
            );
        }
    }
}

#[derive(Default)]
struct Layout {
    card: Rect,
    recheck: Rect,
    all: Rect,
    timing: Rect,
    notice: Option<(Rect, String)>,
    counts: Vec<Rect>,
    stacked: bool,
    groups: [Rect; GROUPS.len()],
    toggles: [Rect; GROUPS.len()],
    summaries: [String; GROUPS.len()],
    items: [Rect; TOTAL],
}

impl Layout {
    // One coordinate set drives both the background and native hit targets.
    fn measure(
        width: i32,
        snapshot: Option<&Snapshot>,
        expanded: [bool; GROUPS.len()],
        notice: &str,
        measure: impl Fn(&str) -> i32,
        font_height: i32,
    ) -> Self {
        let content = width.min(visual::CLIENT_CONTENT_WIDTH);
        let left = (width - content) / 2 + 6;
        let inner = content - 12;
        let right = left + inner;
        let mut layout = Self {
            card: Rect::new(left, 50, inner, 70),
            ..Self::default()
        };
        let Some(snapshot) = snapshot else {
            return layout;
        };
        let timing_width =
            (measure(&snapshot.timing) + 10).max(if snapshot.timing.contains("用时") {
                202
            } else {
                130
            });
        let all_width = 84;
        let check_width = 110;
        let actions_x = right - all_width - check_width - 4;
        let actions_y = if actions_x >= left + 164 { 8 } else { 44 };
        layout.recheck = Rect::new(actions_x, actions_y, check_width, 34);
        layout.all = Rect::new(right - all_width, actions_y, all_width, 34);
        let time_inline = actions_x >= left + 164 + timing_width + 10;
        let line_h = font_height.max(22) + 2;
        layout.timing = if time_inline {
            Rect::new(actions_x - timing_width - 10, 8, timing_width, 34)
        } else {
            Rect::new(left, actions_y + 36, timing_width.min(inner), line_h)
        };
        let message = if notice.is_empty() {
            snapshot
                .updated
                .as_ref()
                .map(|time| format!("已更新 {time}"))
                .unwrap_or_else(|| "启动后 3、10、30 秒自动检测".to_owned())
        } else {
            notice.to_owned()
        };
        let (mut x, mut y) = (left, layout.timing.y + layout.timing.height);
        for (_, label) in &snapshot.counts {
            let width = (measure(label) + 6).max(72).min(inner);
            if x + width > right && x > left {
                x = left;
                y += line_h;
            }
            layout.counts.push(Rect::new(x, y, width, line_h));
            x += width + 10;
        }
        let w = (measure(&message) + 8).max(116).min(inner);
        let rect = if !time_inline && layout.timing.x + layout.timing.width + 8 <= right - w {
            Rect::new(right - w, layout.timing.y, w, line_h)
        } else if x <= right - w {
            Rect::new(right - w, y, w, line_h)
        } else {
            y += line_h;
            Rect::new(left, y, w, line_h)
        };
        layout.notice = Some((rect, message));
        let top = y + line_h + 8;
        let min_item = snapshot
            .rows
            .iter()
            .map(|row| measure(row.name) + measure(&row.value) + 58)
            .max()
            .unwrap_or(0);
        layout.stacked = content < 806 || inner / 3 - 36 < min_item;
        let groups_across = if layout.stacked { 1 } else { 3 };
        let cols = if layout.stacked && content >= 530 && inner / 2 - 28 >= min_item {
            2
        } else {
            1
        };
        let item_height = (font_height + 10).max(theme::CONTROL_HEIGHT);
        let mut group_y = top;
        let mut bottom = top;
        for (i, group) in layout.groups.iter_mut().enumerate() {
            let col = i as i32 % groups_across;
            let start = i * PER_GROUP;
            let rows = &snapshot.rows[start..start + PER_GROUP];
            let confirmed = rows.iter().filter(|r| r.state == State::Confirmed).count();
            let identified = rows.iter().filter(|r| r.state == State::Identified).count();
            layout.summaries[i] = if identified == 0 {
                format!("已确认 {confirmed} / {PER_GROUP} 项")
            } else {
                format!("已确认 {confirmed} 项 · 仅识别 {identified} 项")
            };
            // Sort the display slots only. Each native control still reads its own
            // original row for detail, assistive text and copy after a recheck.
            let mut order: [usize; PER_GROUP] = std::array::from_fn(|n| n);
            order.sort_by_key(|&n| match rows[n].state {
                State::Failed | State::Attention => 0,
                State::Loading | State::Pending => 1,
                State::Skipped | State::Unchecked => 2,
                State::Confirmed | State::Identified => 3,
            });
            let visible = if expanded[i] {
                PER_GROUP
            } else {
                PER_GROUP - confirmed - identified
            };
            let height = 66 + visible.div_ceil(cols as usize) as i32 * item_height + 10;
            *group = Rect::new(
                left + inner * col / groups_across,
                group_y,
                inner / groups_across,
                height,
            );
            if confirmed + identified > 0 {
                layout.toggles[i] = Rect::new(group.x + group.width - 94, group.y + 8, 84, 34);
            }
            let pad = (group.width / 18).clamp(12, 20);
            let item_width = (group.width - 2 * pad - (cols - 1) * 18) / cols;
            for (j, &index) in order[..visible].iter().enumerate() {
                layout.items[start + index] = Rect::new(
                    group.x + pad + j as i32 % cols * (item_width + 18),
                    group.y + 66 + j as i32 / cols * item_height,
                    item_width,
                    item_height,
                );
            }
            bottom = bottom.max(group.y + height);
            if layout.stacked {
                group_y = bottom;
            }
        }
        layout.card = Rect::new(left, top, inner, bottom - top);
        if !layout.stacked {
            for group in &mut layout.groups {
                group.height = layout.card.height;
            }
        }
        layout
    }
}

fn draw_item(c: &Canvas<'_>, button: ActionButton, row: &Row) {
    let t = theme::theme();
    c.clear(t.bg_card);
    let size = button.get_client_size();
    let w = (size.width as f64 / c.scale).round() as i32;
    let h = (size.height as f64 / c.scale).round() as i32;
    let state = button.visual_state();
    let active = state & 3 != 0;
    let focused = state & 4 != 0;
    let color = match row.state {
        State::Confirmed => t.ok,
        State::Identified => t.accent,
        State::Attention => t.warn,
        State::Failed => t.error,
        _ => t.ink_muted,
    };
    let background = match row.state {
        State::Attention => t.warn_soft,
        State::Failed => t.error_soft,
        _ if active => t.bg_card_alt,
        _ => t.bg_card,
    };
    c.rounded(
        Rect::new(1, 1, w - 2, h - 2),
        6,
        background,
        (focused || active).then_some(t.accent),
    );
    c.font(13, false);
    let value_w =
        ((c.dc.get_text_extent(&row.value).0 as f64 / c.scale).ceil() as i32 + 2).min(w / 2);
    let value_x = w - 29 - value_w;
    c.label(
        row.name,
        Rect::new(7, 0, value_x - 14, h),
        14,
        false,
        if active || focused {
            t.accent
        } else {
            t.ink_secondary
        },
        false,
    );
    c.label(
        &row.value,
        Rect::new(value_x, 0, value_w, h),
        13,
        false,
        if row.state == State::Confirmed {
            t.ink_primary
        } else {
            color
        },
        false,
    );
    let x = w - 14;
    let y = h / 2;
    let line = |a, b, d, e| {
        c.line(
            Point::new(x + a, y + b),
            Point::new(x + d, y + e),
            color,
            false,
        )
    };
    if matches!(
        row.state,
        State::Attention | State::Identified | State::Failed | State::Pending | State::Loading
    ) {
        c.dot(x, y, 7, color);
        c.dot(x, y, 6, background);
    }
    match row.state {
        State::Confirmed => {
            line(-5, 0, -1, 4);
            line(-1, 4, 6, -4);
        }
        State::Identified => {
            c.dot(x, y - 3, 1, color);
            line(0, -1, 0, 4);
        }
        State::Attention => {
            line(0, -4, 0, 1);
            c.dot(x, y + 3, 1, color);
        }
        State::Failed => {
            line(-3, -3, 3, 3);
            line(-3, 3, 3, -3);
        }
        State::Pending | State::Loading => {
            line(0, -4, 0, 0);
            line(0, 0, 3, 2);
        }
        State::Skipped | State::Unchecked => line(-5, 0, 5, 0),
    }
}
