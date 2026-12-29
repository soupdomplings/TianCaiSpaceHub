use super::{
    Action, Host, Report, Tone,
    job::{Completion, Event, Job},
};
use crate::gui::{
    controls::{Button, ButtonKind, paint_surface},
    feedback,
    loading::LoadingIndicator,
    shell, theme,
    visual::{self, Canvas, Icon},
};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::mpsc,
    thread,
};
use wxdragon::{dc::GraphicsDC, prelude::*, widgets::SimpleBook};

#[cfg(windows)]
mod history;

#[derive(Clone)]
pub(in crate::gui) struct Management(Rc<View>);

struct View {
    page: ScrolledWindow,
    group: Panel,
    host: Host,
    check: Button,
    import: Button,
    job: RefCell<Option<Job>>,
    #[cfg(any(windows, target_os = "macos"))]
    external: RefCell<Option<Handoff>>,
    progress: LoadingIndicator,
    activity: StaticText,
    rows: Vec<Row>,
    pending: RefCell<Option<mpsc::Receiver<(usize, Report)>>>,
    online: Cell<bool>,
    loaded: Cell<bool>,
}

#[cfg(any(windows, target_os = "macos"))]
#[derive(Default)]
struct Handoff {
    target: Option<String>,
    resume: bool,
    probe: Option<mpsc::Receiver<Report>>,
    #[cfg(windows)]
    store: Option<mpsc::Receiver<super::desktop::store::Event>>,
}

#[cfg(any(windows, target_os = "macos"))]
impl Handoff {
    fn complete(&self, local: &Report) -> bool {
        !local.version.is_empty() && self.target.as_ref().is_none_or(|v| local.reached(v))
    }
}

struct Row {
    name: StaticText,
    version: StaticText,
    #[cfg(windows)]
    history: Option<Button>,
    status: StaticText,
    detail: StaticText,
    command: Button,
    message: RefCell<Option<(String, Tone)>>,
    report: RefCell<Report>,
}

fn label(parent: &impl WxWidget, title: &str, role: theme::TextRole, color: Colour) -> StaticText {
    let text = StaticText::builder(parent).with_label(title).build();
    text.set_font(&theme::font(role));
    text.set_foreground_color(color);
    text
}

impl Management {
    pub(in crate::gui) fn new(book: &SimpleBook, check: Button, host: Host, _frame: Frame) -> Self {
        let ui = Self::build(book, check, host, cfg!(target_os = "linux"));
        book.add_page(&ui.0.page, "客户端管理", false, None);
        #[cfg(any(windows, target_os = "macos"))]
        {
            let view = Rc::downgrade(&ui.0);
            _frame.on_activate(move |event| {
                if matches!(&event, WindowEventData::Activate(data) if data.is_active())
                    && let Some(v) = view.upgrade()
                    && let Some(handoff) = v.external.borrow_mut().as_mut()
                {
                    handoff.resume = true;
                }
                event.skip(true);
            });
        }
        ui
    }

    fn build(parent: &dyn WxWidget, check: Button, host: Host, dependencies: bool) -> Self {
        let t = theme::theme();
        let page = ScrolledWindow::builder(parent)
            .with_style(ScrolledWindowStyle::VScroll)
            .build();
        page.set_scroll_rate(0, page.from_dip(12));
        page.set_background_color(t.bg_app);
        let body = BoxSizer::builder(Orientation::Vertical).build();
        let header = BoxSizer::builder(Orientation::Horizontal).build();
        let system = label(
            &page,
            &format!("{}  ·  {}", host.name, host.arch),
            theme::TextRole::Title,
            t.ink_primary,
        );
        header.add(&system, 0, SizerFlag::AlignCenterVertical, 0);
        header.add_stretch_spacer(1);
        let activity = label(
            &page,
            "读取本机版本…",
            theme::TextRole::Caption,
            t.ink_secondary,
        );
        header.add(&activity, 0, SizerFlag::AlignCenterVertical, 0);
        body.add_sizer(
            &header,
            0,
            SizerFlag::Expand | SizerFlag::All,
            page.from_dip(12),
        );

        let group = Panel::builder(&page).build();
        paint_surface(group, theme::SURFACE_RADIUS);
        let list = BoxSizer::builder(Orientation::Vertical).build();
        let mut rows = Vec::new();
        for (index, title) in ["ChatGPT 桌面版", "Codex CLI", "桌面版依赖"]
            .iter()
            .take(if dependencies { 3 } else { 2 })
            .enumerate()
        {
            if index != 0 {
                let divider = Panel::builder(&group).build();
                divider.set_min_size(Size::new(1, 1));
                divider.set_background_color(t.divider);
                list.add(
                    &divider,
                    0,
                    SizerFlag::Expand | SizerFlag::Left,
                    page.from_dip(72),
                );
            }
            rows.push(Row::new(
                &group,
                &list,
                title,
                index,
                !dependencies && cfg!(windows) && index == 0,
            ));
        }
        group.set_sizer(list, false);
        body.add(&group, 0, SizerFlag::Expand, 0);
        let footer = WrapSizer::builder(Orientation::Horizontal).build();
        let import = Button::builder(&page)
            .with_label("导入本地安装包…")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(138, 34))
            .build();
        import.set_foreground_color(t.accent);
        import.set_tooltip("选择与当前系统和架构匹配的官方安装包");
        footer.add(&import, 0, SizerFlag::AlignCenterVertical, 0);
        if dependencies {
            let note = label(
                &page,
                "依赖满足后，仍需实机验证兼容性。",
                theme::TextRole::Caption,
                t.ink_secondary,
            );
            footer.add(
                &note,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Left,
                page.from_dip(12),
            );
        }
        body.add_sizer(
            &footer,
            0,
            SizerFlag::Expand | SizerFlag::Top,
            page.from_dip(8),
        );
        shell::inset_page_content(&page, body);
        let ui = Self(Rc::new(View {
            page,
            group,
            host,
            check,
            import,
            job: RefCell::new(None),
            #[cfg(any(windows, target_os = "macos"))]
            external: RefCell::new(None),
            progress: LoadingIndicator::for_button(&page, check),
            activity,
            rows,
            pending: RefCell::new(None),
            online: Cell::new(false),
            loaded: Cell::new(false),
        }));
        let click = ui.clone();
        check.on_click(move |_| click.start(true, None));
        let pick = ui.clone();
        import.on_click(move |_| pick.pick());
        #[cfg(windows)]
        if let Some(button) = ui.0.rows[0].history {
            let click = ui.clone();
            button.on_click(move |_| click.history());
        }
        for (index, row) in ui.0.rows.iter().enumerate() {
            let click = ui.clone();
            row.command.on_click(move |_| click.act(index, None));
        }
        let resize = ui.clone();
        page.on_size(move |event| {
            event.skip(true);
            resize.reflow();
        });
        ui
    }
    pub(in crate::gui) fn set_visible(&self, visible: bool, launch: Button) {
        let v = &self.0;
        launch.show(!visible && !cfg!(target_os = "linux"));
        v.check.show(visible);
        if let Some(header) = launch.get_parent() {
            header.layout();
        }
        if visible && !v.loaded.get() {
            self.start(false, None);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if visible && let Some(handoff) = v.external.borrow_mut().as_mut() {
            handoff.resume = true;
        }
    }

    fn busy(&self, busy: bool) {
        let v = &self.0;
        v.check.enable(!busy);
        v.import.enable(!busy);
        #[cfg(windows)]
        if let Some(button) = v.rows[0].history {
            button.enable(!busy);
        }
        for row in &v.rows {
            row.command.enable(!busy);
        }
    }

    fn start(&self, online: bool, refresh: Option<usize>) {
        let v = &self.0;
        if v.pending.borrow().is_some() || v.job.borrow().is_some() {
            return;
        }
        if refresh.is_none() {
            for row in &v.rows {
                row.message.take();
            }
        }
        let (tx, rx) = mpsc::channel();
        v.pending.replace(Some(rx));
        v.online.set(online);
        self.busy(true);
        v.progress.start(if online { "检查中" } else { "读取中" });
        v.activity.set_label(if online {
            "正在检查更新…"
        } else {
            "读取本机版本…"
        });
        self.reflow();
        if refresh.is_none_or(|row| row == 1) {
            let cli_tx = tx.clone();
            thread::spawn(move || {
                let _ = cli_tx.send((1, super::cli::inspect(online)));
            });
        }
        if refresh != Some(1) {
            #[cfg(target_os = "linux")]
            let arch = v.host.arch;
            thread::spawn(move || {
                #[cfg(any(windows, target_os = "macos"))]
                let _ = tx.send((0, super::desktop::inspect(online)));
                #[cfg(target_os = "linux")]
                {
                    let (app, deps) = super::linux::inspect(online, arch);
                    let _ = tx.send((0, app));
                    let _ = tx.send((2, deps));
                }
            });
        }
    }

    fn pick(&self) {
        let desktop = if cfg!(windows) {
            "*.msix;*.msixbundle"
        } else if cfg!(target_os = "macos") {
            "*.dmg"
        } else {
            "*.deb"
        };
        let wildcard = format!(
            "官方安装包|{desktop};*.tar.gz|ChatGPT 桌面版|{desktop}|Codex CLI 完整包|*.tar.gz"
        );
        let dialog = FileDialog::builder(&self.0.page)
            .with_message("导入官方安装包")
            .with_wildcard(&wildcard)
            .with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
            .build();
        let selected = (dialog.show_modal() == ID_OK)
            .then(|| dialog.get_path())
            .flatten();
        dialog.destroy();
        if let Some(path) = selected {
            let index = usize::from(path.to_ascii_lowercase().ends_with(".tar.gz"));
            self.act(index, Some(path.into()));
        }
    }

    fn act(&self, index: usize, local: Option<PathBuf>) {
        let v = &self.0;
        let row = &v.rows[index];
        if v.pending.borrow().is_some() {
            return;
        }
        if let Some(job) = v.job.borrow().as_ref() {
            if job.row == index && !job.reviewing && !job.progress.applying() && local.is_none() {
                job.progress.cancel();
                row.command.enable(false);
            }
            return;
        }
        let action = {
            let report = row.report.borrow();
            if local.is_some() {
                if report.version.is_empty() {
                    Action::Install
                } else {
                    Action::Update
                }
            } else if let Some(action) = report.action {
                action
            } else {
                return;
            }
        };
        #[cfg(windows)]
        if index == 0 {
            let running = v
                .external
                .borrow()
                .as_ref()
                .is_some_and(|h| h.store.is_some());
            if local.is_none() {
                if running {
                    // Bring the product back into view without submitting it twice.
                    thread::spawn(super::desktop::store::show);
                } else {
                    row.message.take();
                    v.external.replace(Some(Handoff {
                        target: row.report.borrow().target.clone(),
                        store: Some(super::desktop::store::start(action)),
                        ..Default::default()
                    }));
                    self.reflow();
                }
                return;
            }
            if running {
                v.activity.set_label("请等待 Microsoft Store 完成操作");
                return;
            }
        }
        let job = Job::prepare(index, action, local, v.host.arch, &row.report.borrow());
        self.begin(job);
    }

    fn begin(&self, job: Job) {
        let v = &self.0;
        let row = &v.rows[job.row];
        self.busy(true);
        row.message
            .replace(Some((job.progress.message(), Tone::Normal)));
        v.job.replace(Some(job));
        row.show_action(Some("取消"));
        row.command.enable(true);
        v.activity.set_label("正在准备…");
        self.reflow();
    }

    // Modal dialogs run a nested wx event loop. Never borrow the job or
    // receiver across show_modal, and never prompt over another page.
    fn poll_job(&self) {
        let v = &self.0;
        let (index, event) = {
            let mut slot = v.job.borrow_mut();
            let Some(job) = slot.as_mut() else { return };
            let event = match job.events.try_recv() {
                Ok(e) => e,
                Err(mpsc::TryRecvError::Empty) if job.reviewing => return,
                Err(mpsc::TryRecvError::Empty) => {
                    let row = &v.rows[job.row];
                    if job.progress.applying() && row.command.is_enabled() {
                        row.show_action(row.report.borrow().action.map(Action::label));
                        row.command.enable(false);
                        v.activity.set_label("正在处理…");
                    }
                    let message = job.progress.message();
                    if row
                        .message
                        .borrow()
                        .as_ref()
                        .is_none_or(|(s, _)| s != &message)
                    {
                        row.message.replace(Some((message, Tone::Normal)));
                        drop(slot);
                        self.reflow();
                    }
                    return;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    Event::Finished(Err("操作意外中止，请重新检查。".into()))
                }
            };
            if matches!(event, Event::Review { .. }) {
                if job.progress.cancelled() {
                    return;
                }
                job.reviewing = true;
            }
            (job.row, event)
        };
        let row = &v.rows[index];
        if let Event::Review {
            title,
            detail,
            accept,
            decision,
        } = event
        {
            row.show_action(None);
            row.message
                .replace(Some(("等待确认…".into(), Tone::Normal)));
            v.activity.set_label("等待确认");
            self.reflow();
            let accepted = feedback::confirm(&v.page, &title, &detail, accept);
            let _ = decision.send(accepted);
            let status = if accepted {
                "正在执行…"
            } else {
                "正在取消…"
            };
            row.message.replace(Some((status.into(), Tone::Normal)));
            v.activity.set_label(status);
            self.reflow();
            return;
        }
        v.job.take();
        row.show_action(row.report.borrow().action.map(Action::label));
        self.busy(false);
        match event {
            Event::Cancelled => {
                row.message.take();
                v.activity.set_label("已取消");
            }
            Event::Finished(Err(error)) => {
                row.message.replace(Some((error, Tone::Attention)));
                v.activity.set_label("操作未完成");
            }
            Event::Finished(Ok(Completion::Applied {
                report,
                dependencies,
                message,
            })) => {
                #[cfg(any(windows, target_os = "macos"))]
                if index == 0 {
                    v.external.take();
                }
                row.apply(report);
                row.message
                    .replace((!message.is_empty()).then_some((message, Tone::Normal)));
                if let Some(deps) = dependencies {
                    v.rows[2].message.take();
                    v.rows[2].apply(deps);
                }
                v.activity.set_label("本机版本");
            }
            #[cfg(target_os = "macos")]
            Event::Finished(Ok(Completion::Finder { version })) => {
                row.message.replace(Some((
                    "请退出旧版，在 Finder 将应用拖入「应用程序」并推出镜像。".into(),
                    Tone::Normal,
                )));
                v.activity.set_label("等待 Finder");
                v.external.replace(Some(Handoff {
                    target: Some(version),
                    resume: true,
                    ..Default::default()
                }));
            }
            #[cfg(target_os = "linux")]
            Event::Finished(Ok(Completion::Repaired(message))) => {
                row.message.replace(Some((message, Tone::Normal)));
                self.start(true, Some(index));
                return;
            }
            Event::Review { .. } => unreachable!(),
        }
        self.reflow();
    }

    // A Store launch or a Finder selection is not an installation. Check the
    // local app once on return or after a submitted Store job, never on a timer.
    #[cfg(any(windows, target_os = "macos"))]
    fn poll_external(&self) {
        let v = &self.0;
        if v.pending.borrow().is_some() || v.job.borrow().as_ref().is_some_and(|j| j.row == 0) {
            return;
        }
        let mut external = v.external.borrow_mut();
        let Some(handoff) = external.as_mut() else {
            return;
        };
        let row = &v.rows[0];
        #[cfg(windows)]
        let mut changed = false;
        #[cfg(windows)]
        if let Some(store) = &handoff.store {
            use super::desktop::store::Event as StoreEvent;
            let event = store.try_iter().last();
            match event {
                Some(StoreEvent::Progress(percent)) => {
                    row.message.replace(Some((
                        format!("Microsoft Store  ·  {percent}%"),
                        Tone::Normal,
                    )));
                    changed = true;
                }
                Some(StoreEvent::Finished { opened, submitted }) => {
                    handoff.store = None;
                    handoff.resume |= submitted;
                    row.message.replace((!opened && !submitted).then(|| {
                        (
                            "无法打开 Microsoft Store，请检查系统商店或默认浏览器。".into(),
                            Tone::Attention,
                        )
                    }));
                    changed = true;
                }
                None => {}
            }
        }
        if let Some(probe) = &handoff.probe {
            match probe.try_recv() {
                Ok(local) if handoff.complete(&local) => {
                    let updated = row.report.borrow().action == Some(Action::Update);
                    external.take();
                    drop(external);
                    row.message.take();
                    row.apply(if updated { local.updated() } else { local });
                    #[cfg(target_os = "macos")]
                    v.activity.set_label("本机版本");
                    self.reflow();
                    return;
                }
                Ok(_) | Err(mpsc::TryRecvError::Disconnected) => handoff.probe = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if handoff.probe.is_none() && handoff.resume {
            handoff.resume = false;
            let (tx, rx) = mpsc::channel();
            handoff.probe = Some(rx);
            thread::spawn(move || {
                let _ = tx.send(super::desktop::inspect(false));
            });
        }
        drop(external);
        #[cfg(windows)]
        if changed {
            self.reflow();
        }
    }

    // Called by the existing client timer. Keep earlier rows visible while
    // waiting for the second source, including when the user switches panes.
    pub(in crate::gui) fn poll(&self, active: bool) {
        let v = &self.0;
        if active {
            self.poll_job();
            #[cfg(any(windows, target_os = "macos"))]
            self.poll_external();
        }
        let mut pending = v.pending.borrow_mut();
        if let Some(rx) = pending.as_ref() {
            let mut changed = false;
            loop {
                match rx.try_recv() {
                    Ok((index, report)) => {
                        #[cfg(any(windows, target_os = "macos"))]
                        if index == 0 {
                            let mut pending_store = v.external.borrow_mut();
                            if let Some(handoff) = pending_store.as_mut() {
                                // A manual check supersedes a pending local read.
                                handoff.probe = None;
                                handoff.resume = false;
                                if handoff.complete(&report) {
                                    pending_store.take();
                                } else if let Some(target) = &report.target {
                                    handoff.target = Some(target.clone());
                                } else if report.tone == Tone::Attention
                                    && v.rows[index].report.borrow().action == Some(Action::Update)
                                {
                                    // A failed manual recheck must not discard the
                                    // last actionable update after an external handoff.
                                    v.rows[index]
                                        .message
                                        .replace(Some((report.detail, Tone::Attention)));
                                    changed = true;
                                    continue;
                                }
                            }
                        }
                        v.rows[index].apply(report);
                        changed = true;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        v.loaded.set(true);
                        v.progress.finish();
                        self.busy(false);
                        if v.online.get() {
                            let dt = wxdragon::datetime::DateTime::now();
                            v.activity.set_label(&format!(
                                "上次检查  {:02}:{:02}",
                                dt.hour(),
                                dt.minute()
                            ));
                        } else {
                            v.activity.set_label("本机版本");
                        }
                        pending.take();
                        changed = true;
                        break;
                    }
                }
            }
            if changed {
                self.reflow();
            }
        }
    }

    fn reflow(&self) {
        let v = &self.0;
        let width = v.page.get_client_size().width - v.page.from_dip(theme::PAGE_GUTTER * 2 + 94);
        if width < v.page.from_dip(130) {
            return;
        }
        // wxMSW caches the original single-line size of the enclosing panel.
        let mut group_height = v.rows.len() as i32 - 1;
        for row in &v.rows {
            let report = row.report.borrow();
            let available = width
                - row.name.get_best_size().width
                - v.page.from_dip(22)
                - if row.command.is_shown() {
                    row.command.get_min_size().width + v.page.from_dip(10)
                } else {
                    0
                };
            let status = row.status.get_best_size().width;
            let compact = width < v.page.from_dip(420)
                || status + row.version.get_best_size().width > available;
            #[cfg(windows)]
            let history = row.history.filter(|button| {
                button.show(!report.version.is_empty());
                !report.version.is_empty()
            });
            #[cfg(not(windows))]
            let history: Option<Button> = None;
            let (compact, history_size) = if let Some(button) = history {
                let title = format!("{}  ▾", report.version);
                let compact =
                    button.get_text_extent(&title).width + v.page.from_dip(32) > available;
                let text = if compact { "回退" } else { &title };
                let size = Size::new(
                    button.get_text_extent(text).width + v.page.from_dip(32),
                    v.page.from_dip(28),
                );
                if button.get_label() != text {
                    button.set_label(text);
                    button.set_name(&format!("ChatGPT {} · 选择历史版本回退", report.version));
                    button.set_min_size(size);
                }
                (compact, size)
            } else {
                (compact, Size::new(0, 0))
            };
            row.version
                .show(history.is_none() && !compact && !report.version.is_empty());
            row.status.show(status + history_size.width <= available);
            let note = row.message.borrow();
            let mut parts = Vec::new();
            if compact && !report.version.is_empty() {
                parts.push(report.version.as_str());
            }
            if !row.status.is_shown() {
                parts.push(report.status.as_str());
            }
            let (detail, tone) = note
                .as_ref()
                .map(|(m, t)| (m.as_str(), *t))
                .unwrap_or((&report.detail, Tone::Normal));
            parts.push(detail);
            let text = parts.join("  ·  ");
            row.detail.set_foreground_color(if tone == Tone::Attention {
                theme::theme().warn
            } else {
                theme::theme().ink_secondary
            });
            let mut lines = vec![String::new()];
            for part in text.split_inclusive(['、', ' ', '\n']) {
                let token = part.trim_end_matches('\n');
                let line = lines.last_mut().unwrap();
                if !line.is_empty()
                    && row.detail.get_text_extent(&format!("{line}{token}")).width > width
                {
                    lines.push(String::new());
                }
                if row.detail.get_text_extent(token).width > width {
                    for c in token.chars() {
                        let line = lines.last_mut().unwrap();
                        if row.detail.get_text_extent(&format!("{line}{c}")).width > width {
                            lines.push(String::new());
                        }
                        lines.last_mut().unwrap().push(c);
                    }
                } else {
                    lines.last_mut().unwrap().push_str(token);
                }
                if part.ends_with('\n') {
                    lines.push(String::new());
                }
            }
            row.detail.set_label(&lines.join("\n"));
            let height = row.detail.get_text_extent("版本").height;
            let details = (height + 2) * lines.len() as i32;
            row.detail.set_min_size(Size::new(1, details));
            let heading = row
                .name
                .get_best_size()
                .height
                .max(row.status.get_best_size().height)
                .max(history_size.height)
                .max(if row.command.is_shown() {
                    row.command.get_min_size().height
                } else {
                    0
                });
            group_height += v.page.from_dip(20) * 2
                + (heading + v.page.from_dip(5) + details).max(v.page.from_dip(38));
        }
        v.group.set_min_size(Size::new(1, group_height));
        v.page.layout();
        v.group.layout();
        v.page.fit_inside();
    }
}

impl Row {
    fn new(group: &Panel, list: &BoxSizer, title: &str, index: usize, _has_history: bool) -> Self {
        let t = theme::theme();
        let line = BoxSizer::builder(Orientation::Horizontal).build();
        let mark = Panel::builder(group).build();
        mark.set_min_size(visual::dip_size(&mark, 38, 38));
        mark.set_background_style(BackgroundStyle::Paint);
        mark.on_paint(move |_| {
            let base = AutoBufferedPaintDC::new(&mark);
            let dc = GraphicsDC::new(&base);
            let c = Canvas::new(&dc, visual::scale(&mark));
            c.clear(t.bg_card);
            match index {
                0 => c.icon(Icon::Codex, Rect::new(1, 1, 36, 36), t.ink_primary),
                1 => {
                    c.rounded(Rect::new(2, 5, 34, 28), 6, t.ink_primary, None);
                    c.line(Point::new(10, 14), Point::new(15, 19), t.bg_card, false);
                    c.line(Point::new(15, 19), Point::new(10, 24), t.bg_card, false);
                    c.line(Point::new(18, 24), Point::new(27, 24), t.bg_card, false);
                }
                _ => c.icon(Icon::Settings, Rect::new(2, 2, 34, 34), t.ink_secondary),
            }
        });
        line.add(
            &mark,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            group.from_dip(14),
        );
        let column = BoxSizer::builder(Orientation::Vertical).build();
        let top = BoxSizer::builder(Orientation::Horizontal).build();
        let name = label(group, title, theme::TextRole::Title, t.ink_primary);
        let version = label(group, "", theme::TextRole::Body, t.ink_secondary);
        let status = label(group, "正在读取…", theme::TextRole::Body, t.ink_secondary);
        let command = Button::builder(group)
            .with_label("")
            .with_kind(ButtonKind::Secondary)
            .with_size(Size::new(72, 32))
            .build();
        command.set_foreground_color(t.accent);
        command.hide();
        top.add(
            &name,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            group.from_dip(10),
        );
        top.add(&version, 0, SizerFlag::AlignCenterVertical, 0);
        #[cfg(windows)]
        let history = _has_history.then(|| {
            let button = Button::builder(group)
                .with_kind(ButtonKind::Ghost)
                .with_size(Size::new(72, 28))
                .build();
            button.set_foreground_color(t.accent);
            button.set_tooltip("查看历史版本并回退 ChatGPT 桌面版");
            button.hide();
            top.add(&button, 0, SizerFlag::AlignCenterVertical, 0);
            button
        });
        top.add_stretch_spacer(1);
        top.add(&status, 0, SizerFlag::AlignCenterVertical, 0);
        top.add(
            &command,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Left,
            group.from_dip(10),
        );
        column.add_sizer(
            &top,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            group.from_dip(5),
        );
        let detail = label(group, "", theme::TextRole::Body, t.ink_secondary);
        column.add(&detail, 0, SizerFlag::Expand, 0);
        line.add_sizer(&column, 1, SizerFlag::AlignCenterVertical, 0);
        list.add_sizer(
            &line,
            0,
            SizerFlag::Expand | SizerFlag::All,
            group.from_dip(20),
        );
        Self {
            name,
            version,
            #[cfg(windows)]
            history,
            status,
            detail,
            command,
            message: RefCell::new(None),
            report: RefCell::new(Report::new("", "", "", Tone::Normal)),
        }
    }

    fn apply(&self, report: Report) {
        let t = theme::theme();
        self.version.set_label(&report.version);
        self.status.set_label(&report.status);
        self.status.set_foreground_color(match report.tone {
            Tone::Good => t.ok,
            Tone::Attention => t.warn,
            Tone::Normal => t.ink_secondary,
        });
        self.show_action(report.action.map(Action::label));
        self.report.replace(report);
    }
    fn show_action(&self, label: Option<&str>) {
        if let Some(text) = label {
            self.command.set_label(text);
            self.command
                .set_name(&format!("{} · {text}", self.name.get_label()));
            self.command.set_min_size(visual::dip_size(
                &self.command,
                if text.chars().count() > 3 { 106 } else { 72 },
                32,
            ));
        }
        self.command.show(label.is_some());
    }
}

#[cfg(all(test, windows))]
#[test]
fn native_client_management_fits_narrow_windows_and_restores_launch() {
    use crate::desktop::clients::ClientId;
    use crate::gui::{client_header::ClientHeader, native_model_review::capture};
    wxdragon::app::render_offscreen(|| {
        for (mode, width, suffix, linux) in [
            (theme::ThemeMode::Light, 820, "light", true),
            (theme::ThemeMode::Dark, 520, "dark", true),
            (theme::ThemeMode::Light, 730, "windows", false),
        ] {
            theme::init(mode);
            let frame = Frame::builder().build();
            frame.set_font(&theme::font(theme::TextRole::Body));
            frame.set_size(visual::dip_size(
                &frame,
                width,
                if linux { 515 } else { 420 },
            ));
            let panel = Panel::builder(&frame).build();
            panel.set_background_color(theme::theme().bg_app);
            let header = ClientHeader::with_management(&panel, ClientId::Codex, true);
            let check = header.check_clients.unwrap();
            let ui = Management::build(
                &panel,
                check,
                Host {
                    name: if linux { "银河麒麟 V10" } else { "Windows" },
                    arch: if linux { "arm64" } else { "x64" },
                },
                linux,
            );
            let col = BoxSizer::builder(Orientation::Vertical).build();
            col.add(
                &header.panel,
                0,
                SizerFlag::Expand | SizerFlag::All,
                panel.from_dip(theme::PAGE_GUTTER),
            );
            col.add(&ui.0.page, 1, SizerFlag::Expand, 0);
            panel.set_sizer(col, false);
            let root = BoxSizer::builder(Orientation::Vertical).build();
            root.add(&panel, 1, SizerFlag::Expand, 0);
            frame.set_sizer(root, false);
            header.tabs[0].set_selected(false);
            header.tabs[0].show(!linux);
            header.tabs[super::TAB].set_selected(true);
            ui.0.loaded.set(true);
            ui.0.online.set(true);
            ui.set_visible(true, header.launch);
            let (tx, rx) = mpsc::channel();
            ui.0.pending.replace(Some(rx));
            tx.send((
                0,
                Report::update(
                    "26.101.2401",
                    "26.109.3000",
                    if linux {
                        "OpenAI 软件源"
                    } else {
                        "Microsoft Store · 当前用户"
                    },
                ),
            ))
            .unwrap();
            tx.send((
                1,
                if linux {
                    Report::new("0.177.0", "未发现更新", "独立安装", Tone::Good)
                } else {
                    Report::new("", "未检测到", "官方独立版 0.179.0", Tone::Normal)
                        .action(Action::Install)
                },
            ))
            .unwrap();
            if linux {
                tx.send((
                    2,
                    Report::new(
                        "26.109.3000",
                        "需补装 3 项",
                        "libgtk-3-0、libxkbcommon0、libasound2",
                        Tone::Attention,
                    )
                    .action(Action::Repair),
                ))
                .unwrap();
            }
            drop(tx);
            frame.layout();
            panel.layout();
            ui.poll(true);
            assert!(!frame.is_shown() && !header.launch.is_shown() && check.is_shown());
            let active = header.tabs[super::TAB];
            assert!(
                active.get_position().y + active.get_size().height
                    <= header.panel.get_size().height
            );
            let first = &ui.0.rows[0];
            if let Some(button) = first.history {
                assert!(button.is_shown() && button.is_enabled());
                assert!(button.get_label().contains("26.101.2401"));
                assert!(!first.version.is_shown());
                assert!(
                    button.get_position().x + button.get_size().width
                        <= first.command.get_position().x
                );
            } else if first.version.is_shown() {
                assert!(
                    first.status.get_position().x
                        >= first.version.get_position().x + first.version.get_size().width
                );
            } else {
                assert!(first.detail.get_label().contains("26.101.2401"));
            }
            capture(&panel, &format!("clients-{suffix}"));
            assert!(ui.0.rows[0].command.is_shown());
            assert_eq!(ui.0.rows[0].command.get_label(), "更新");
            assert_eq!(ui.0.rows[1].command.is_shown(), !linux);
            if linux {
                let deps = ui.0.rows[2].detail;
                assert!(ui.0.rows[2].command.is_shown());
                assert_eq!(ui.0.rows[2].command.get_label(), "检查并修复");
                assert!(deps.get_label().ends_with("libasound2"));
                assert!(
                    deps.get_position().y + deps.get_min_size().height
                        <= ui.0.group.get_size().height
                );
                assert!(deps.get_size().height >= deps.get_min_size().height);
            } else {
                // Simulate activation, actual progress, and two returns from
                // the Store without opening the Store or probing this PC.
                use super::desktop::store::Event as StoreEvent;
                let (events, store) = mpsc::channel();
                let (versions, probe) = mpsc::channel();
                ui.0.external.replace(Some(Handoff {
                    target: first.report.borrow().target.clone(),
                    store: Some(store),
                    probe: Some(probe),
                    resume: false,
                }));
                let original = first.detail.get_label();
                let activity = ui.0.activity.get_label();
                events.send(StoreEvent::Progress(32)).unwrap();
                ui.poll(true);
                assert!(first.detail.get_label().contains("32%"));
                capture(&panel, "clients-store-progress");
                events
                    .send(StoreEvent::Finished {
                        opened: true,
                        submitted: false,
                    })
                    .unwrap();
                versions
                    .send(Report::new("26.101.2401", "已安装", "", Tone::Normal))
                    .unwrap();
                ui.poll(true);
                assert_eq!(first.status.get_label(), "可更新至 26.109.3000");
                assert_eq!(first.detail.get_label(), original);
                assert_eq!(ui.0.activity.get_label(), activity);
                assert!(first.command.is_shown() && first.command.is_enabled());
                assert_eq!(first.command.get_label(), "更新");
                assert!(ui.0.pending.borrow().is_none());
                capture(&panel, "clients-store-return");
                let (versions, probe) = mpsc::channel();
                ui.0.external.borrow_mut().as_mut().unwrap().probe = Some(probe);
                versions
                    .send(Report::new(
                        "26.109.3000",
                        "已安装",
                        "Microsoft Store · 当前用户",
                        Tone::Normal,
                    ))
                    .unwrap();
                ui.poll(true);
                assert!(!first.command.is_shown() && ui.0.external.borrow().is_none());
                assert_eq!(first.version.get_label(), "26.109.3000");
                assert_eq!(first.status.get_label(), "已更新");
                capture(&panel, "clients-store-installed");
                history::review(&ui.0.page);
                first.apply(Report::update(
                    "26.1215.2850.0",
                    "26.1215.5372.0",
                    "Microsoft Store · 当前用户",
                ));
                ui.reflow();
                capture(&panel, "clients-history-entry");
                frame.set_size(visual::dip_size(&frame, 500, 445));
                frame.layout();
                panel.layout();
                ui.reflow();
                let history = first.history.unwrap();
                assert!(
                    history.is_shown()
                        && history.get_position().x + history.get_size().width
                            <= first.command.get_position().x
                );
                assert!(
                    history.get_label().contains("26.1215.2850.0")
                        || first.detail.get_label().contains("26.1215.2850.0")
                );
                capture(&panel, "clients-history-narrow");
                assert_eq!(ui.0.rows[1].command.get_label(), "安装");
                let cli = &ui.0.rows[1];
                cli.message.replace(Some((
                    "正在下载  42%  ·  83.1 / 197.8 MB".into(),
                    Tone::Normal,
                )));
                cli.show_action(Some("取消"));
                ui.reflow();
                assert!(cli.detail.get_label().contains("42%"));
                assert!(
                    cli.command.get_position().x + cli.command.get_size().width
                        <= ui.0.group.get_size().width
                );
                capture(&panel, "clients-download");
            }
            ui.set_visible(false, header.launch);
            assert!(!check.is_shown() && header.launch.is_shown());
            frame.destroy();
        }
    })
    .unwrap();
}
