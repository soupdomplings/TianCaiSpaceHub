//! Shared account filters. Labels remain visible; hints are never request values.
use super::super::controls::Choice;
use super::*;
type Apply = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

pub(crate) use super::calendar::DateField;

#[derive(Clone)]
pub(crate) struct Filters {
    pub panel: Panel,
    pub search: TextCtrl,
    pub start: DateField,
    pub end: DateField,
    pub apply: Button,
    pub reset: Button,
    preset: Choice,
    search_group: Panel,
    captions: [StaticText; 3],
    searched: Rc<Cell<bool>>,
    date_groups: Vec<Panel>,
    actual_group: Panel,
    actual: StaticText,
    error: StaticText,
    // Only the account usage list commits manual calendar changes on Apply.
    applied: Option<Rc<RefCell<(String, String)>>>,
    callback: Apply,
}
impl Filters {
    pub fn new(parent: &dyn WxWidget) -> Self {
        Self::build(parent, false)
    }
    pub fn for_usage(parent: &dyn WxWidget) -> Self {
        Self::build(parent, true)
    }
    fn build(parent: &dyn WxWidget, track_dates: bool) -> Self {
        let panel = Panel::builder(parent).build();
        panel.set_background_color(theme::theme().bg_app);
        let col = BoxSizer::builder(Orientation::Vertical).build();
        let row = WrapSizer::builder(Orientation::Horizontal)
            .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
            .build();
        let (search_group, search_label, search_col) = group(&panel, "搜索");
        let search = TextCtrl::builder(&search_group)
            .with_size(Size::new(200, 36))
            .with_style(TextCtrlStyle::ProcessEnter)
            .build();
        search_col.add(&search, 0, SizerFlag::Expand, 0);
        search_group.set_sizer(search_col, false);
        let (range, _, range_col) = group(&panel, "日期范围");
        let options = ["不限日期", "今天", "近 7 天", "本月", "自定日期"];
        let preset = Choice::builder(&range)
            .with_choices(options.map(str::to_string).to_vec())
            .with_size(Size::new(102, 36))
            .build();
        let height = search.get_min_size().height.max(panel.from_dip(36));
        let width = options
            .iter()
            .map(|s| preset.get_text_extent(s).width)
            .max()
            .unwrap_or(0);
        preset.set_min_size(Size::new(width + panel.from_dip(46), height));
        preset.set_selection(1);
        range_col.add(&preset, 0, SizerFlag::Expand, 0);
        range.set_sizer(range_col, false);
        let (actual_group, _, actual_col) = group(&panel, "实际日期");
        let actual = StaticText::builder(&actual_group).build();
        actual.set_font(&theme::font(theme::TextRole::Body));
        actual.set_foreground_color(theme::theme().ink_secondary);
        let padding = ((height - actual.get_text_extent("日期").height) / 2).max(0);
        actual_col.add(&actual, 0, SizerFlag::Top | SizerFlag::Bottom, padding);
        actual_group.set_sizer(actual_col, false);
        let mut date_groups = vec![range];
        let mut dates = Vec::new();
        for label in ["开始日期", "结束日期"] {
            let (host, _, c) = group(&panel, label);
            let input = DateField::new(&host, label);
            input.set_min_size(Size::new(input.get_min_size().width, height));
            input.set_tooltip(&format!("选择{label}"));
            c.add(&input, 0, SizerFlag::Expand, 0);
            host.set_sizer(c, false);
            date_groups.push(host);
            dates.push(input);
        }
        for host in std::iter::once(&search_group)
            .chain(date_groups.iter())
            .chain([&actual_group])
        {
            row.add(
                host,
                0,
                SizerFlag::Right | SizerFlag::Bottom,
                panel.from_dip(8),
            );
        }
        let mut buttons = Vec::new();
        for (label, kind) in [("筛选", ButtonKind::Secondary), ("重置", ButtonKind::Ghost)] {
            let (host, caption, c) = group(&panel, " ");
            let b = Button::builder(&host)
                .with_label(label)
                .with_kind(kind)
                .build();
            b.set_min_size(Size::new(
                (b.get_text_extent(label).width + b.from_dip(32)).max(b.from_dip(64)),
                height,
            ));
            c.add(&b, 0, SizerFlag::default(), 0);
            host.set_sizer(c, false);
            row.add(
                &host,
                0,
                SizerFlag::Right | SizerFlag::Bottom,
                panel.from_dip(8),
            );
            buttons.push((b, caption));
        }
        let ((apply, apply_caption), (reset, reset_caption)) = (buttons[0], buttons[1]);
        col.add_sizer(&row, 0, SizerFlag::Expand, 0);
        let error = StaticText::builder(&panel).build();
        error.set_foreground_color(theme::theme().error);
        error.hide();
        col.add(
            &error,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            panel.from_dip(8),
        );
        panel.set_sizer(col, false);
        let ui = Self {
            panel,
            search,
            start: dates[0],
            end: dates[1],
            apply,
            reset,
            preset,
            search_group,
            captions: [search_label, apply_caption, reset_caption],
            searched: Default::default(),
            date_groups,
            actual_group,
            actual,
            error,
            applied: track_dates.then(Default::default),
            callback: Default::default(),
        };
        let u = ui.clone();
        apply.on_click(move |_| u.submit());
        let u = ui.clone();
        reset.on_click(move |_| {
            u.clear_search();
            if let Ok((start, end)) = current_period(1) {
                u.start.change_value(&start);
                u.end.change_value(&end);
            }
            u.preset.set_selection(1);
            u.refresh_dates();
            u.submit();
        });
        let u = ui.clone();
        search.on_text_changed(move |_| u.update_reset());
        let u = ui.clone();
        search.on_text_enter(move |_| u.submit());
        for input in [ui.start, ui.end] {
            let u = ui.clone();
            input.on_date_changed(move |_| {
                preset.set_selection(4);
                u.refresh_dates();
                if u.applied.is_some() {
                    u.show_date_note(None);
                }
            });
        }
        let u = ui.clone();
        preset.on_selection_changed(move |_| {
            let i = preset.get_selection().unwrap_or(0);
            if i == 4 {
                u.custom_dates();
                return;
            }
            match current_period(i) {
                Ok((start, end)) => {
                    u.start.change_value(&start);
                    u.end.change_value(&end);
                    u.refresh_dates();
                    u.submit();
                }
                Err(error) => u.show_date_note(Some(&error)),
            }
        });
        if let Ok((start, end)) = current_period(1) {
            ui.start.change_value(&start);
            ui.end.change_value(&end);
            if let Some(applied) = &ui.applied {
                applied.replace((start, end));
            }
        }
        ui.mode(None, true);
        ui
    }
    pub fn clear_search(&self) {
        self.search.change_value("");
        self.searched.set(false);
        self.update_reset();
    }
    fn update_reset(&self) {
        self.reset.enable(
            self.date_groups[0].is_shown()
                || self.searched.get()
                || !self.search.get_value().is_empty(),
        );
    }
    pub fn custom_dates(&self) {
        self.preset.set_selection(4);
        self.refresh_dates();
        self.start.set_focus();
    }
    fn refresh_dates(&self) {
        let enabled = self.date_groups[0].is_shown();
        let manual = enabled && self.preset.get_selection() == Some(4);
        for group in &self.date_groups[1..] {
            group.show(manual);
        }
        self.start.show(manual);
        self.end.show(manual);
        self.actual_group
            .show(enabled && !manual && self.preset.get_selection() != Some(0));
        let (start, end) = (self.start.get_value(), self.end.get_value());
        let range = if start == end {
            start
        } else {
            format!("{start} 至 {end}")
        };
        self.actual.set_label(&range);
        self.actual.set_min_size(Size::new(
            self.actual.get_text_extent(&range).width + self.panel.from_dip(6),
            -1,
        ));
        self.actual_group.set_min_size(Size::new(-1, -1));
        self.update_reset();
        self.panel.set_min_size(Size::new(-1, -1));
        self.panel.layout();
        if let Some(parent) = self.panel.get_parent() {
            parent.layout();
        }
    }
    pub fn applied_dates(&self) -> (String, String) {
        self.applied
            .as_ref()
            .map(|range| range.borrow().clone())
            .unwrap_or_else(|| (self.start.get_value(), self.end.get_value()))
    }
    pub fn on_apply(&self, f: impl Fn() + 'static) {
        self.callback.replace(Some(Rc::new(f)));
    }
    pub fn mode(&self, search: Option<(&str, &str)>, dates: bool) {
        self.search_group.show(search.is_some());
        self.search.show(search.is_some());
        for caption in self.captions {
            caption.show(dates);
        }
        if let Some((label, hint)) = search {
            self.captions[0].set_label(label);
            self.search.set_name(label);
            self.search.set_hint(hint);
            self.search.set_tooltip(hint);
        }
        self.date_groups[0].show(dates);
        self.panel.show(search.is_some() || dates);
        if self.applied.is_none() || (!dates && search.is_some()) {
            self.error.hide();
        }
        self.refresh_dates();
    }
    /// Give the wrapping row its actual width before the page asks for its
    /// height; a hidden book page may still carry the narrow creation width.
    pub fn reflow(&self, width: i32) {
        let height = self.panel.get_size().height;
        self.panel.set_size(Size::new(width.max(1), height));
        self.panel.layout();
        self.panel.set_min_size(Size::new(-1, -1));
    }
    fn show_date_note(&self, error: Option<&str>) {
        let changed = self.date_groups[0].is_shown()
            && self.applied.as_ref().is_some_and(|range| {
                *range.borrow() != (self.start.get_value(), self.end.get_value())
            });
        self.error
            .set_label(error.unwrap_or("日期有修改，点「筛选」后生效。"));
        let t = theme::theme();
        self.error.set_foreground_color(if error.is_some() {
            t.error
        } else {
            t.ink_secondary
        });
        self.error.show(error.is_some() || changed);
        self.panel.set_min_size(Size::new(-1, -1));
        self.panel.layout();
        if let Some(parent) = self.panel.get_parent() {
            parent.layout();
        }
    }
    fn submit(&self) {
        if self.date_groups[0].is_shown() {
            let range = (self.start.get_value(), self.end.get_value());
            if let Err(error) = validate(&range.0, &range.1) {
                self.show_date_note(Some(error));
                return;
            }
            if let Some(applied) = &self.applied {
                applied.replace(range);
            }
        }
        if self.search_group.is_shown() {
            self.searched
                .set(!self.search.get_value().trim().is_empty());
            self.update_reset();
        }
        self.show_date_note(None);
        if let Some(f) = self.callback.borrow().clone() {
            f();
        }
    }
}
fn group(parent: &Panel, name: &str) -> (Panel, StaticText, BoxSizer) {
    let host = Panel::builder(parent).build();
    host.set_background_color(parent.get_background_color());
    let col = BoxSizer::builder(Orientation::Vertical).build();
    let label = StaticText::builder(&host).with_label(name).build();
    label.set_font(&theme::font(theme::TextRole::Caption));
    label.set_foreground_color(theme::theme().ink_secondary);
    col.add(&label, 0, SizerFlag::Bottom, host.from_dip(4));
    (host, label, col)
}
pub(crate) fn validate(start: &str, end: &str) -> Result<(), &'static str> {
    let (start, end) = (start.trim(), end.trim());
    for s in [start, end] {
        if !s.is_empty() && !valid_date(s) {
            return Err("请选择有效日期");
        }
    }
    if !start.is_empty() && !end.is_empty() && start > end {
        return Err("开始日期不能晚于结束日期");
    }
    Ok(())
}
pub(super) fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, b)| i != 4 && i != 7 && !b.is_ascii_digit())
    {
        return false;
    }
    let y = s[..4].parse::<u32>().unwrap_or(0);
    let m = s[5..7].parse::<usize>().unwrap_or(0);
    let d = s[8..].parse::<u32>().unwrap_or(0);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    y > 0
        && m > 0
        && m <= 12
        && d > 0
        && d <= [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][m.saturating_sub(1).min(11)]
}
pub(super) fn current_period(index: u32) -> Result<(String, String), String> {
    let db = rusqlite::Connection::open_in_memory().map_err(|_| "无法确定日期范围".to_string())?;
    let today: String = db
        .query_row("SELECT date('now','localtime')", [], |r| r.get(0))
        .map_err(|_| "无法确定日期范围".to_string())?;
    period(index, &today)
}
fn period(index: u32, today: &str) -> Result<(String, String), String> {
    if index == 0 {
        return Ok((String::new(), String::new()));
    }
    let db = rusqlite::Connection::open_in_memory().map_err(|_| "无法确定日期范围".to_string())?;
    let modifier = match index {
        2 => "-6 days",
        3 => "start of month",
        _ => "+0 days",
    };
    let start: String = db
        .query_row("SELECT date(?1,?2)", [today, modifier], |r| r.get(0))
        .map_err(|_| "无法确定日期范围".to_string())?;
    Ok((start, today.into()))
}
#[cfg(all(test, windows))]
pub(super) fn review(suffix: &str) {
    let frame = Frame::builder()
        .with_title("hidden production filters")
        .build();
    frame.set_size(visual::dip_size(&frame, 700, 240));
    let ui = Filters::for_usage(&frame);
    ui.mode(None, true);
    let count = Rc::new(Cell::new(0));
    let calls = count.clone();
    ui.on_apply(move || calls.set(calls.get() + 1));
    let col = BoxSizer::builder(Orientation::Vertical).build();
    col.add(
        &ui.panel,
        0,
        SizerFlag::Expand | SizerFlag::All,
        frame.from_dip(20),
    );
    frame.set_sizer(col, false);
    frame.layout();
    let today = current_period(1).unwrap();
    assert_eq!((ui.start.get_value(), ui.end.get_value()), today);
    assert_eq!(ui.preset.get_selection(), Some(1));
    assert!(!ui.start.is_shown() && !ui.end.is_shown());
    assert_eq!(ui.actual.get_label(), today.0);
    ui.custom_dates();
    assert!(ui.start.is_shown() && ui.end.is_shown());
    assert!(!ui.actual_group.is_shown());
    assert_eq!(
        ui.start.get_min_size().height,
        ui.apply.get_min_size().height
    );
    assert_eq!(
        ui.end.get_min_size().height,
        ui.preset.get_min_size().height
    );
    super::calendar::review(suffix, ui.start);
    assert_eq!(ui.preset.get_selection(), Some(4));
    assert_eq!(count.get(), 0);
    assert_eq!(ui.applied_dates(), today);
    ui.start.change_value("2026-11-10");
    ui.end.change_value("2026-11-09");
    super::super::native_model_review::click(&ui.apply);
    assert_eq!(count.get(), 0);
    assert!(ui.error.is_shown());
    assert_eq!(ui.applied_dates(), today);
    ui.end.change_value("2026-11-12");
    super::super::native_model_review::click(&ui.apply);
    assert_eq!(
        ui.applied_dates(),
        ("2026-11-10".into(), "2026-11-12".into())
    );
    assert_eq!(count.get(), 1);
    super::super::native_model_review::click(&ui.reset);
    assert_eq!(count.get(), 2);
    assert!(!ui.start.is_shown() && ui.actual_group.is_shown());
    assert_eq!(ui.applied_dates(), today);
    assert!(!ui.error.is_shown());
    assert_eq!(
        (ui.start.get_value(), ui.end.get_value()),
        current_period(1).unwrap()
    );
    super::super::native_model_review::capture(
        &ui.panel,
        &format!("squad-filter-native-dates-{suffix}"),
    );
    ui.start.change_value("bad-date");
    ui.mode(Some(("成员", "搜索姓名、邮箱或用户名")), false);
    assert!(!ui.reset.is_enabled());
    ui.search.set_value("示例成员");
    assert!(ui.reset.is_enabled());
    super::super::native_model_review::click(&ui.apply);
    assert_eq!(count.get(), 3);
    ui.search.set_value("");
    assert!(ui.reset.is_enabled());
    ui.clear_search();
    assert!(!ui.reset.is_enabled());
    assert!(ui.search.is_shown() && !ui.start.is_shown());
    super::super::native_model_review::capture(&ui.panel, &format!("squad-filter-search-{suffix}"));
    frame.destroy();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn periods_and_manual_dates_keep_explicit_empty_and_inclusive_boundaries() {
        let today = "2026-11-09";
        assert_eq!(period(0, today).unwrap(), ("".into(), "".into()));
        assert_eq!(
            period(2, today).unwrap(),
            ("2026-11-03".into(), "2026-11-09".into())
        );
        assert_eq!(
            period(3, today).unwrap(),
            ("2026-11-01".into(), "2026-11-09".into())
        );
        for (s, e) in [("", ""), ("2024-02-29", ""), ("2026-11-09", "2026-11-09")] {
            assert!(validate(s, e).is_ok());
        }
        for (s, e) in [
            ("2026-02-29", ""),
            ("2026-1-3", ""),
            ("日期", ""),
            ("2026-11-09", "2026-11-08"),
        ] {
            assert!(validate(s, e).is_err());
        }
    }
}
