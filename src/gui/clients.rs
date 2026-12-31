//! Native client workspace. Legacy editors keep their protected save services.
mod enhanced;
mod model_edits;

use super::{
    api::ApiClient,
    dialog_job,
    shell::{PageId, Shell},
    theme,
};
use super::{
    controls::Button,
    visual::{self, Canvas, ClientDiagram},
};
use crate::desktop::clients::ClientId;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use wxdragon::dc::GraphicsDC;
use wxdragon::{prelude::*, timer::Timer, widgets::SimpleBook};
enum ClientUpdate {
    Models(Result<Value, String>),
    Activity(Result<Value, String>),
}
type Slot = Arc<Mutex<Vec<ClientUpdate>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ClientTab {
    Overview,
    Models,
    Settings,
}

#[derive(Clone)]
pub(super) struct ClientPage {
    pub page: Panel,
    pub launch: Button,
    pub reload: Button,
    pub model_host: Panel,
    pub settings_host: Panel,
    pub(super) settings: super::client_header::ClientSettings,
    management: Option<super::client_management::Management>,
    workbuddy_share: Option<super::workbuddy_share_settings::ShareSettings>,
    id: ClientId,
    graph: Panel,
    state_label: StaticText,
    error: Option<StaticText>,
    model_error_reported: Rc<Cell<bool>>,
    enhanced: Option<Rc<enhanced::Overview>>,
    action_job: Rc<dialog_job::InlineJob>,
    model_list: super::model_list::ModelList,
    model_fields: Option<super::model_fields::ModelFields>,
    model_view: super::model_fields::ModelPage,
    editing_id: Rc<RefCell<Option<String>>>,
    draft: Rc<RefCell<Option<(Value, Value)>>>,
    editing_snapshot: Rc<RefCell<Option<(Value, Value)>>>,
    edits: Rc<RefCell<model_edits::ModelEdits>>,
    model_refresher: Rc<RefCell<Option<Rc<dyn Fn(bool)>>>>,
    model_adder: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    model_focuser: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
    model_saved: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    model_remover: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
    codex_selection: Rc<RefCell<Option<(Vec<String>, bool)>>>,
    models_render_pending: Rc<Cell<bool>>,
    models: Rc<RefCell<Value>>,
    activity: Rc<RefCell<Value>>,
    rows: Rc<RefCell<Vec<Value>>>,
    api: ApiClient,
    frame: Frame,
    active: Rc<Cell<bool>>,
    busy: Rc<Cell<bool>>,
    refresh_pending: Rc<Cell<bool>>,
    activity_busy: Arc<AtomicBool>,
    pending: Slot,
    timer: Rc<RefCell<Option<Timer<Panel>>>>,
    last: Rc<Cell<Instant>>,
    book: SimpleBook,
    tabs: Vec<Button>,
    hits: Rc<RefCell<Vec<(Rect, usize)>>>,
    fresh: Rc<Cell<Instant>>,
}
impl ClientPage {
    pub fn new(shell: &Shell, id: ClientId, frame: Frame, api: ApiClient) -> Self {
        let t = theme::theme();
        let page = Panel::builder(&shell.book).build();
        page.set_background_color(t.bg_app);
        let column = BoxSizer::builder(Orientation::Vertical).build();
        let state_label = shell.status;
        state_label.set_foreground_color(t.ink_secondary);
        let host = (id == ClientId::Codex)
            .then(super::client_management::Host::current)
            .flatten();
        let header = super::client_header::ClientHeader::with_management(&page, id, host.is_some());
        let reload = header.reload;
        let open = header.launch;
        let buttons = header.tabs;
        let header_row = BoxSizer::builder(Orientation::Vertical).build();
        header_row.add(
            &header.panel,
            0,
            SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
            page.from_dip(theme::PAGE_GUTTER),
        );
        column.add_sizer(
            &header_row,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(12),
        );
        let book = SimpleBook::builder(&page).build();
        let status_page = ScrolledWindow::builder(&book)
            .with_style(ScrolledWindowStyle::VScroll | ScrolledWindowStyle::HScroll)
            .build();
        status_page.set_scroll_rate(status_page.from_dip(8), status_page.from_dip(12));
        status_page.set_background_color(t.bg_app);
        let status_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let graph = Panel::builder(&status_page).build();
        let codex = id == ClientId::Codex;
        graph.set_min_size(if codex {
            visual::dip_size(&graph, 320, 210)
        } else {
            visual::dip_size(&graph, 620, 430)
        });
        graph.set_background_style(BackgroundStyle::Paint);
        visual::redraw_on_resize(graph);
        graph.set_background_color(t.bg_app);
        status_sizer.add(&graph, 0, SizerFlag::Expand, 0);
        let enhanced = codex.then(|| {
            enhanced::Overview::new(status_page, &status_sizer, frame, api.clone())
        });
        super::shell::inset_page_content(&status_page, status_sizer);
        book.add_page(&status_page, "状态概览", !cfg!(target_os = "linux"), None);
        let model_view = super::model_fields::ModelPage::new(&book, id);
        let add = model_view.add;
        add.enable(false);
        let generic = !matches!(
            id,
            ClientId::Codex | ClientId::WorkBuddy | ClientId::Tiangong
        );
        let (model_list, model_fields) = (
            model_view.workspace.list.clone(),
            Some(model_view.workspace.fields.clone()),
        );
        let model_host = model_view.legacy_host;
        book.add_page(&model_view.page, "模型", cfg!(target_os = "linux"), None);
        // Keep the settings and management indices stable without constructing hidden resource views.
        for title in ["Skill", "MCP"] {
            book.add_page(&Panel::builder(&book).build(), title, false, None);
        }
        let grouped_settings = super::client_header::grouped_settings(id);
        let settings_host = {
            let viewport = ScrolledWindow::builder(&book)
                .with_style(ScrolledWindowStyle::VScroll)
                .build();
            let host = if grouped_settings {
                super::setting_groups::settings_host(&viewport)
            } else {
                viewport.set_scroll_rate(0, viewport.from_dip(10));
                viewport.set_background_color(t.bg_app);
                let host = Panel::builder(&viewport).build();
                host.set_background_color(t.bg_app);
                host.set_sizer(BoxSizer::builder(Orientation::Vertical).build(), true);
                let layout = BoxSizer::builder(Orientation::Vertical).build();
                layout.add(&host, 1, SizerFlag::Expand, 0);
                super::shell::inset_page_content(&viewport, layout);
                host
            };
            book.add_page(&viewport, "接入设置", false, None);
            host
        };
        let settings = super::client_header::ClientSettings::new(&settings_host, id);
        let management = header
            .check_clients
            .zip(host)
            .map(|(check, host)| super::client_management::Management::new(&book, check, host, frame));
        if !grouped_settings && let Some(col) = settings_host.get_sizer() {
            col.add(
                &settings.panel,
                0,
                SizerFlag::Expand | SizerFlag::All,
                page.from_dip(18),
            );
        }
        let workbuddy_share = (id == ClientId::WorkBuddy && !cfg!(target_os = "linux")).then(|| {
            super::workbuddy_share_settings::ShareSettings::new(&settings_host, frame, api.clone())
        });
        column.add(&book, 1, SizerFlag::Expand, 0);
        let error = (!codex).then(|| {
            let error = StaticText::builder(&page).with_label("").build();
            error.set_foreground_color(t.error);
            error.hide();
            column.add(&error, 0, SizerFlag::Expand | SizerFlag::All, 10);
            error
        });
        let action_status = StaticText::builder(&page).with_label("").build();
        action_status.set_name("client-action-status");
        action_status.hide();
        column.add(
            &action_status,
            0,
            SizerFlag::Expand | SizerFlag::All,
            page.from_dip(10),
        );
        let action_job = Rc::new(dialog_job::InlineJob::new(page, action_status));
        page.set_sizer(column, true);
        shell.register_viewport(PageId::Client(id), &page);
        let ui = Self {
            page,
            launch: open,
            reload,
            model_host,
            settings_host,
            settings,
            management,
            workbuddy_share,
            id,
            graph,
            state_label,
            error,
            model_error_reported: Default::default(),
            enhanced,
            action_job,
            model_list,
            model_fields,
            model_view,
            editing_id: Default::default(),
            draft: Default::default(),
            editing_snapshot: Default::default(),
            edits: Default::default(),
            model_refresher: Default::default(),
            model_adder: Default::default(),
            model_focuser: Default::default(),
            model_saved: Default::default(),
            model_remover: Default::default(),
            codex_selection: Default::default(),
            models_render_pending: Default::default(),
            models: Default::default(),
            activity: Default::default(),
            rows: Default::default(),
            api,
            frame,
            active: Default::default(),
            busy: Default::default(),
            refresh_pending: Default::default(),
            activity_busy: Default::default(),
            pending: Default::default(),
            timer: Default::default(),
            last: Rc::new(Cell::new(Instant::now() - Duration::from_secs(30))),
            book,
            tabs: buttons.clone(),
            hits: Default::default(),
            fresh: Rc::new(Cell::new(Instant::now() - Duration::from_secs(60))),
        };
        ui.build_settings();
        for (index, button) in buttons.into_iter().enumerate() {
            let u = ui.clone();
            button.on_click(move |_| {
                u.select(index);
                if index != super::client_management::TAB {
                    u.fetch();
                }
            });
        }
        if !matches!(id, ClientId::WorkBuddy | ClientId::Tiangong) {
            let u = ui.clone();
            reload.on_click(move |_| {
                u.refresh_pending.set(true);
                u.refresh_legacy_models(true);
                u.fetch();
            });
        }
        let u = ui.clone();
        graph.on_paint(move |_| u.paint());
        let (u, nav) = (ui.clone(), shell.clone());
        graph.on_mouse_left_up(move |event| {
            let WindowEventData::MouseButton(e) = event else {
                return;
            };
            let Some(p) = e.get_position() else {
                return;
            };
            let hit = u
                .hits
                .borrow()
                .iter()
                .find(|(r, _)| {
                    p.x >= r.x && p.x < r.x + r.width && p.y >= r.y && p.y < r.y + r.height
                })
                .map(|(_, i)| *i);
            match hit {
                Some(0) => {
                    u.select(4);
                }
                Some(1) => {
                    u.select(1);
                }
                Some(2) => {
                    let sources = u.models.borrow();
                    let routes = sources["copies"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|r| r["client"] == u.id.key())
                        .collect::<Vec<_>>();
                    if routes.len() == 1 {
                        if let Some(route) = routes[0]["routeId"].as_str() {
                            nav.focus_source(route.into());
                        }
                    } else {
                        nav.navigate(PageId::Sources);
                    }
                }
                Some(5) => nav.navigate(PageId::Chat),
                _ => {}
            }
        });
        if generic {
            let u = ui.clone();
            open.on_click(move |_| {
                u.action(
                    "打开客户端",
                    "/api/desktop/client/open",
                    json!({"client":u.id}),
                    |_, _| {},
                );
            });
        }
        let u = ui.clone();
        add.on_click(move |_| u.add());
        let u = ui.clone();
        ui.model_list.on_remove(move |index| u.remove_at(index));
        let u = ui.clone();
        ui.model_view
            .back
            .on_click(move |_| u.model_view.show_draft(false));
        if let Some(fields) = &ui.model_fields {
            let u = ui.clone();
            ui.model_list.on_selection_changed(move |_| {
                u.fill_model();
                // Only an explicit click on a visible model should change the
                // candidate channel or clear an ongoing search.
                if let Some(row) = u.selected().filter(|r| r["codexCatalog"] == true)
                    && let (Some(focus), Some(model)) =
                        (u.model_focuser.borrow().clone(), row["model"].as_str())
                {
                    focus(model);
                }
            });
            let u = ui.clone();
            fields.save.on_click(move |_| u.save_model());
            let u = ui.clone();
            fields.reload.on_click(move |_| u.reload_model());
            if ui.keeps_edits() {
                let u = ui.clone();
                fields.on_edit_changed(move || u.remember_edit());
                let u = ui.clone();
                fields.discard.on_click(move |_| u.reload_model());
            }
        }
        let timer = Timer::new(&page);
        let u = ui.clone();
        timer.on_tick(move |_| {
            if !u.active.get() {
                return;
            }
            if u.models_render_pending.replace(false) {
                u.render();
            }
            u.apply_pending();
            if let Some(management) = &u.management {
                management.poll(
                    u.book.selection() == super::client_management::TAB as i32
                        && u.frame.is_shown()
                        && !u.frame.is_iconized(),
                );
            }
            if let Some(share) = &u.workbuddy_share {
                share.tick(u.book.selection() == 4 && u.frame.is_shown() && !u.frame.is_iconized());
            }
            if u.book.selection() != super::client_management::TAB as i32
                && u.last.get().elapsed() > Duration::from_secs(5)
            {
                u.fetch();
            }
            u.graph.refresh(false, None);
        });
        ui.timer.borrow_mut().replace(timer);
        ui
    }
    pub(super) fn invalidate_enhanced_checks(&self) {
        if let Some(overview) = &self.enhanced {
            overview.invalidate();
        }
    }
    pub(super) fn record_enhanced_launch(&self, success: bool, report: Option<&Value>) {
        if let Some(overview) = &self.enhanced {
            overview.record(success, report);
        }
    }
    pub fn attach_model<W: WxWidget>(&self, page: &W) {
        if let Some(sizer) = self.model_host.get_sizer() {
            sizer.add(page, 1, SizerFlag::Expand, 0);
        }
        self.model_host.layout();
    }
    pub fn on_model_refresh(&self, refresh: impl Fn(bool) + 'static) {
        *self.model_refresher.borrow_mut() = Some(Rc::new(refresh));
    }
    pub fn on_model_add(&self, add: impl Fn() + 'static) {
        *self.model_adder.borrow_mut() = Some(Rc::new(add));
    }
    pub fn on_model_focus(&self, focus: impl Fn(&str) + 'static) {
        *self.model_focuser.borrow_mut() = Some(Rc::new(focus));
    }
    pub fn on_model_remove(&self, remove: impl Fn(&str) + 'static) {
        *self.model_remover.borrow_mut() = Some(Rc::new(remove));
    }
    pub(super) fn enable_model_editor(&self, enabled: bool) {
        self.model_view.page.enable(enabled);
    }
    pub fn set_codex_selection(&self, models: Vec<String>, dirty: bool) {
        *self.codex_selection.borrow_mut() = Some((models, dirty));
        // A checkbox command is still running. Updating list rows in place is
        // safe, but defer focusing/rebuilding its originating checkbox panel.
        self.models_render_pending.set(true);
    }
    pub fn finish_codex_models(&self) {
        self.codex_selection.borrow_mut().take();
        self.draft.borrow_mut().take();
        self.editing_snapshot.borrow_mut().take();
        self.editing_id.borrow_mut().take();
        self.models_render_pending.set(true);
        self.refresh_pending.set(true);
        if self.active.get() {
            self.fetch();
        }
    }
    fn refresh_legacy_models(&self, rebase_draft: bool) {
        if let Some(refresh) = self.model_refresher.borrow().clone() {
            refresh(rebase_draft);
        }
    }
    fn build_settings(&self) {
        let host = self.settings_host;
        let Some(column) = host.get_sizer() else {
            return;
        };
        if self.id == ClientId::WebStorm {
            let export = Button::builder(&host)
                .with_label("导出 AI Assistant 辅助插件")
                .build();
            column.add(&export, 0, SizerFlag::Left | SizerFlag::Bottom, 18);
            let u = self.clone();
            export.on_click(move |_| {
                let picker = FileDialog::builder(&u.frame)
                    .with_message("保存 Hub 辅助插件")
                    .with_default_file("tiancai-hub-bridge.jar")
                    .with_wildcard("JetBrains 插件 (*.jar)|*.jar")
                    .with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
                    .build();
                let selected = (picker.show_modal() == ID_OK).then(|| picker.get_path()).flatten();
                picker.destroy();
                if let Some(path) = selected {
                    u.action("导出辅助插件", "/api/desktop/webstorm/plugin", json!({"path":path}), |u, _| {
                        u.action_job.feedback("插件已导出。在 WebStorm 设置 → 插件 → 从磁盘安装中选择此文件，重开 IDE 并打开项目；适配 AI Assistant 262.11879 系列。", false);
                    });
                }
            });
            let install = Button::builder(&host)
                .with_label("安装 / 修复 Air / ACP 组件")
                .build();
            column.add(&install, 0, SizerFlag::Left | SizerFlag::Bottom, 18);
            let u = self.clone();
            install.on_click(move |_| {
                u.action(
                    "安装 ACP 组件",
                    "/api/desktop/components/install",
                    json!({}),
                    |u, value| {
                        if value["opencode"]["installed"] == true {
                            u.action_job.feedback(
                                "ACP 组件已安装。到模型页选择 Air / ACP，再使用模型。",
                                false,
                            );
                        }
                    },
                );
            });
        }
        if let Some(download) = self.settings.download {
            super::tiangong_models::bind_download(download);
        }
        let executable = self.settings.program;
        let u = self.clone();
        executable.on_click(move |_| {
            #[cfg(target_os = "macos")]
            let selected = {
                let picker =
                    DirDialog::builder(&u.frame, "选择客户端 .app 程序包", "/Applications")
                        .with_style(DirDialogStyle::MustExist.bits())
                        .build();
                let selected = (picker.show_modal() == ID_OK)
                    .then(|| picker.get_path())
                    .flatten();
                picker.destroy();
                selected
            };
            #[cfg(not(target_os = "macos"))]
            let selected = {
                let picker = FileDialog::builder(&u.frame)
                    .with_message("选择客户端程序")
                    .with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
                    .build();
                let selected = (picker.show_modal() == ID_OK)
                    .then(|| picker.get_path())
                    .flatten();
                picker.destroy();
                selected
            };
            if let Some(path) = selected {
                u.action(
                    "保存程序位置",
                    "/api/desktop/client/open",
                    json!({"client":u.id,"path":path}),
                    |_, _| {},
                );
            }
        });
        let u = self.clone();
        self.settings.folder.on_click(move |_| {
            if let Some(path) = u.settings.directory() {
                if let Err(e) = super::resource_detail::open_directory(&path) {
                    super::show_error(&u.frame, &e);
                }
            }
        });
        host.layout();
    }
    fn action(
        &self,
        title: &str,
        path: &str,
        body: Value,
        saved: impl FnOnce(&Self, Value) + 'static,
    ) {
        if self.action_job.is_running() {
            return;
        }
        let previous = (
            self.model_view.page.is_enabled(),
            self.settings_host.is_enabled(),
            self.launch.is_enabled(),
            self.reload.is_enabled(),
        );
        let u = self.clone();
        if self
            .action_job
            .start(self.api.clone(), title, path, body, move |outcome| {
                u.model_view.page.enable(previous.0);
                u.settings_host.enable(previous.1);
                u.launch.enable(previous.2);
                u.reload.enable(previous.3);
                if let Ok(value) = outcome {
                    saved(&u, value);
                }
                u.fetch();
            })
        {
            self.model_view.page.enable(false);
            self.settings_host.enable(false);
            self.launch.enable(false);
            self.reload.enable(false);
        }
    }
    pub(super) fn client_id(&self) -> ClientId {
        self.id
    }

    pub(super) fn open_tab(&self, tab: ClientTab) {
        self.select(match tab {
            ClientTab::Overview => 0,
            ClientTab::Models => 1,
            ClientTab::Settings => 4,
        });
    }

    pub fn enter(&self, page: PageId) {
        let active = page == PageId::Client(self.id);
        let entering = active && !self.active.get();
        self.active.set(active);
        if let Some(timer) = self.timer.borrow().as_ref() {
            if active {
                // Consume a read completed while hidden before requesting its
                // replacement; a hidden page must not keep its busy flag set.
                self.apply_pending();
                if entering {
                    if self.book.selection() == 0
                        && let Some(overview) = &self.enhanced
                    {
                        overview.reflow();
                    }
                    self.refresh_pending.set(true);
                    self.refresh_legacy_models(false);
                    if let Some(share) = &self.workbuddy_share {
                        share.read();
                    }
                }
                timer.start(160, false);
                self.fetch();
            } else {
                timer.stop();
            }
        }
    }
    pub fn configuration_changed(&self) {
        self.refresh_pending.set(true);
        if self.active.get() {
            self.refresh_legacy_models(false);
            self.fetch_models();
        }
    }
    fn fetch(&self) {
        self.last.set(Instant::now());
        self.fetch_models();
        // Only the visible overview needs a separate process activity snapshot.
        if self.book.get_page(0).is_some_and(|page| page.is_shown()) {
            self.fetch_activity();
        }
    }
    fn fetch_models(&self) {
        if self.busy.replace(true) {
            return;
        }
        self.refresh_pending.set(false);
        let (api, slot) = (self.api.clone(), self.pending.clone());
        std::thread::spawn(move || {
            let result = api.get_with_timeout("/api/desktop/models", Duration::from_secs(8));
            if let Ok(mut messages) = slot.lock() {
                messages.push(ClientUpdate::Models(result));
            }
            wxdragon::wake_up_idle();
        });
    }
    fn fetch_activity(&self) {
        let flag = self.activity_busy.clone();
        if flag.swap(true, Ordering::SeqCst) {
            return;
        }
        let (api, slot) = (self.api.clone(), self.pending.clone());
        std::thread::spawn(move || {
            let update = ClientUpdate::Activity(
                api.get_with_timeout("/api/desktop/activity", Duration::from_secs(5)),
            );
            if let Ok(mut messages) = slot.lock() {
                messages.push(update);
            }
            flag.store(false, Ordering::SeqCst);
            wxdragon::wake_up_idle();
        });
    }
    fn apply_pending(&self) {
        let messages = self
            .pending
            .lock()
            .map(|mut messages| std::mem::take(&mut *messages))
            .unwrap_or_default();
        let mut render = false;
        for message in messages {
            match message {
                ClientUpdate::Models(result) => {
                    self.busy.set(false);
                    if self.refresh_pending.replace(false) {
                        // A save happened during this read. Discard its stale
                        // model view and read once more, without losing drafts.
                        self.fetch_models();
                        continue;
                    }
                    match result {
                        Ok(value) => {
                            render |= *self.models.borrow() != value;
                            *self.models.borrow_mut() = value;
                            self.model_view
                                .add
                                .enable(!self.models.borrow()["revision"].is_null());
                            self.model_error_reported.set(false);
                            if let Some(label) = self.error {
                                label.hide();
                            }
                        }
                        Err(error) => {
                            if let Some(label) = self.error {
                                label.set_label(&error);
                                label.wrap(700);
                                label.show(true);
                            } else if self.active.get()
                                && self.page.is_shown()
                                && self.frame.is_shown()
                                && !self.frame.is_iconized()
                                && !self.model_error_reported.replace(true)
                            {
                                super::feedback::error(
                                    &self.frame,
                                    &format!("读取 ChatGPT 模型配置失败：{error}"),
                                );
                            }
                        }
                    }
                }
                ClientUpdate::Activity(result) => {
                    if let Ok(value) = result {
                        *self.activity.borrow_mut() = value;
                        self.fresh.set(Instant::now());
                        render = true;
                    }
                }
            }
        }
        if render {
            self.render();
        }
    }
    fn render(&self) {
        self.settings.set_targets(&self.models.borrow(), self.id);
        let old_index = self.model_list.get_selection();
        let selected = old_index.and_then(|i| {
            self.rows
                .borrow()
                .get(i as usize)
                .and_then(|r| r["id"].as_str())
                .map(str::to_string)
        });
        let mut rows = self.models.borrow()["copies"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|r| r["client"] == self.id.key())
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if self.id == ClientId::Codex {
            // Keep unsaved choices, but let assistant/API saves appear as soon
            // as the client snapshot arrives, independently of dashboard timing.
            let selected = self
                .codex_selection
                .borrow()
                .clone()
                .and_then(|(models, dirty)| {
                    // Rechecking a visible ID can change its source without
                    // changing the set of IDs. Follow the picker's draft.
                    (dirty || self.models.borrow().get("codexVisibleModels").is_none())
                        .then_some(models)
                })
                .unwrap_or_else(|| {
                    self.models.borrow()["codexVisibleModels"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                });
            rows.extend(selected.into_iter().map(|id|json!({"id":format!("codex-visible:{id}"),"model":id,"label":id,"codexCatalog":true,"using":true})));
        }
        for row in &mut rows {
            row["sourceName"] = self.models.borrow()["sources"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|s| s["routeId"] == row["sourceRoute"])
                .map(|s| Value::String(source_label(s)))
                .unwrap_or_else(|| "独立配置".into());
        }
        self.reconcile_edits(&mut rows);
        if let Some((row, _)) = self.draft.borrow().as_ref() {
            rows.push(row.clone());
        }
        let labels = rows
            .iter()
            .map(|row| self.model_label(row))
            .collect::<Vec<_>>();
        self.model_list.replace(&labels);
        for (i, row) in rows.iter().enumerate() {
            self.model_list
                .set_remove_action(i as u32, self.remove_action(row));
        }
        if self.keeps_edits() || self.id == ClientId::Codex {
            // Clearing the last visible model is still a change to save.
            let pending = self
                .codex_selection
                .borrow()
                .as_ref()
                .is_some_and(|(_, dirty)| *dirty);
            self.model_view.add.set_primary(rows.is_empty() && !pending);
        }
        let index = selected
            .and_then(|id| rows.iter().position(|r| r["id"] == id))
            .unwrap_or(0);
        if !rows.is_empty() {
            self.model_list.set_selection(index as u32, true);
        }
        *self.rows.borrow_mut() = rows;
        let id = self
            .selected()
            .and_then(|r| r["id"].as_str().map(str::to_string));
        let draft_choices_changed = self.editing_snapshot.borrow().as_ref().is_some_and(
            |(row, view)| {
                let current = self.models.borrow();
                row["draft"] == true
                    && (view["targets"] != current["targets"] || view["sources"] != current["sources"])
            },
        );
        if *self.editing_id.borrow() != id
            || draft_choices_changed
            || (id.is_none() && old_index.is_some())
            || self.should_refresh_saved_model()
            || (self.id == ClientId::Codex && old_index != self.model_list.get_selection())
        {
            self.fill_model();
        }
        self.update_edit_status();
        let data = self.activity.borrow();
        let state = data["clients"]
            .as_array()
            .and_then(|a| a.iter().find(|r| r["client"] == self.id.key()));
        let opened = state.and_then(|r| r["opened"].as_bool());
        let requests = state
            .and_then(|r| r["requests"].as_array())
            .map(Vec::len)
            .unwrap_or(0);
        self.state_label.set_label(&format!(
            "{}{}",
            match opened {
                Some(true) => "已打开",
                Some(false) => "未打开",
                None => "运行状态未知",
            },
            if requests > 0 {
                format!(" · {requests} 个请求进行中")
            } else {
                String::new()
            }
        ));
        self.graph.refresh(false, None);
        self.page.layout();
    }
    fn selected(&self) -> Option<Value> {
        self.model_list
            .get_selection()
            .and_then(|i| self.rows.borrow().get(i as usize).cloned())
    }
    fn fill_model(&self) {
        self.remember_edit();
        if let (Some((mut previous, _)), Some(fields)) =
            (self.editing_snapshot.borrow().clone(), &self.model_fields)
        {
            if previous["draft"] == true {
                previous["draftFields"] = fields.draft_snapshot();
                if let Some((row, _)) = self.draft.borrow_mut().as_mut() {
                    *row = previous.clone();
                }
                if let Some(row) = self
                    .rows
                    .borrow_mut()
                    .iter_mut()
                    .find(|r| r["draft"] == true)
                {
                    *row = previous;
                }
            }
        }
        let row = self.selected();
        *self.editing_snapshot.borrow_mut() = if row.as_ref().is_some_and(|r| r["draft"] == true) {
            let current = self.models.borrow();
            self.draft.borrow_mut().as_mut().map(|(row, base)| {
                // A catalog refresh can advance an additive draft. Keep the
                // old guard if the observed client entries or targets changed.
                if base["revision"] == current["revision"]
                    || (base["sources"] != current["sources"]
                        && base["targets"] == current["targets"]
                        && same_saved_model_rows(&base["copies"], &current["copies"])
                        && current["revision"].is_string())
                {
                    *base = current.clone();
                }
                let mut view = current.clone();
                view["revision"] = base["revision"].clone();
                if let Some(fields) = &self.model_fields {
                    fields.prepare_draft(&view, self.id);
                }
                (row.clone(), view)
            })
        } else {
            row.as_ref().map(|r| self.saved_snapshot(r))
        };
        *self.editing_id.borrow_mut() = row
            .as_ref()
            .and_then(|r| r["id"].as_str().map(str::to_string));
        if let Some(fields) = &self.model_fields
            && self.id != ClientId::Codex
        {
            let snapshot = self.editing_snapshot.borrow();
            let native = snapshot.as_ref().is_some_and(|(r, view)| {
                view["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|t| t["id"] == r["targetId"] && t["modelMode"] == "native")
            });
            fields.fill(snapshot.as_ref().map(|(row, _)| row), native);
            if let Some((row, _)) = snapshot.as_ref() {
                if row["draft"] == true {
                    fields.restore_draft(&row["draftFields"]);
                } else {
                    self.restore_edit(row);
                }
            }
            self.update_edit_status();
        }
        if self.id == ClientId::Codex {
            let draft = row.as_ref().is_some_and(|r| r["draft"] == true);
            self.model_view.show_draft(draft);
        }
    }
    fn reload_model(&self) {
        // This is an explicit discard-and-reload action. Background refreshes
        // keep the draft's original revision so a later save cannot silently
        // overwrite configuration changed elsewhere.
        if let Some(mut row) = self.selected().filter(|r| r["draft"] == true) {
            let view = self.models.borrow().clone();
            row.as_object_mut().unwrap().remove("draftFields");
            if let Some(current) = self
                .rows
                .borrow_mut()
                .iter_mut()
                .find(|r| r["draft"] == true)
            {
                *current = row.clone();
            }
            self.editing_snapshot.borrow_mut().take();
            *self.draft.borrow_mut() = Some((row, view));
        } else if self.keeps_edits()
            && let Some(row) = self.selected()
        {
            self.forget_edit(&row);
            self.render();
            return;
        }
        self.fill_model();
    }
    fn save_model(&self) {
        if self.stale_saved_model() {
            self.action_job
                .feedback("配置已更新，当前修改已保留。请先核对。", true);
            return;
        }
        let (Some((row, view)), Some(fields)) =
            (self.editing_snapshot.borrow().clone(), &self.model_fields)
        else {
            return;
        };
        let mut body = match fields.body(&row, &view, self.id) {
            Ok(body) => body,
            Err(error) => {
                self.action_job.feedback(&error, true);
                return;
            }
        };
        let legacy = matches!(
            self.id,
            ClientId::Codex | ClientId::WorkBuddy | ClientId::Tiangong
        );
        body["client"] = serde_json::to_value(self.id).unwrap();
        self.action(
            "保存客户端模型",
            if legacy {
                "/api/desktop/models/copy"
            } else {
                "/api/desktop/models/use"
            },
            body,
            move |u, result| {
                u.model_saved_locally(&row, &view, &result);
                if let Some(saved) = u.model_saved.borrow().clone() {
                    saved();
                }
                if legacy {
                    u.model_view.show_draft(false);
                    u.refresh_legacy_models(true);
                }
            },
        );
    }
    fn begin_model_draft(&self) {
        if self.models.borrow()["revision"].is_null() {
            self.fetch();
            return;
        }
        self.model_view.show_draft(true);
        if self.draft.borrow().is_some() {
            let last = self.rows.borrow().len().saturating_sub(1);
            self.model_list.set_selection(last as u32, true);
            if self.editing_id.borrow().as_deref() != Some("__draft__") {
                self.fill_model();
            }
            return;
        }
        let view = self.models.borrow().clone();
        let row = json!({"id":"__draft__","draft":true,"label":"新建模型","model":"新建模型","capabilities":{}});
        *self.draft.borrow_mut() = Some((row, view));
        self.render();
        self.model_list
            .set_selection((self.rows.borrow().len() - 1) as u32, true);
        self.fill_model();
    }
    pub fn on_model_saved(&self, saved: impl Fn() + 'static) {
        *self.model_saved.borrow_mut() = Some(Rc::new(saved));
    }
    fn add(&self) {
        self.select(1);
        if let Some(add) = self.model_adder.borrow().clone() {
            add();
            self.model_view.show_draft(false);
        } else {
            self.begin_model_draft();
        }
    }
    fn remove_action(&self, row: &Value) -> Option<&'static str> {
        if row["draft"] == true {
            return Some("放弃新建");
        }
        if self.id == ClientId::Codex {
            return (row["codexCatalog"] == true)
                .then_some("从可见列表移除（保存后生效，不删除来源模型）");
        }
        if row["removed"] == true || self.edit_conflicts(row) {
            return None;
        }
        Some("移除模型")
    }

    fn remove_at(&self, index: u32) {
        let Some(row) = self.rows.borrow().get(index as usize).cloned() else {
            return;
        };
        if self.remove_action(&row).is_none() {
            return;
        }
        if row["draft"] == true {
            self.draft.borrow_mut().take();
            self.forget_edit(&row);
            self.model_view.show_draft(false);
            self.render();
            return;
        }
        if self.id == ClientId::Codex {
            if let (Some(model), Some(remove)) =
                (row["model"].as_str(), self.model_remover.borrow().clone())
            {
                remove(model);
            }
            return;
        }

        // Capture the clicked destination and revision before entering a
        // modal loop: selection and the list can change during confirmation.
        let (row, view) = self.saved_snapshot(&row);
        let name = row["label"].as_str().unwrap_or("此模型");
        let source = row["sourceName"].as_str().unwrap_or("独立配置");
        if !super::feedback::confirm_removal(
            &self.frame,
            &format!("从 {} 移除模型？", self.id.name()),
            &format!("将移除「{name} · {source}」及其客户端配置。来源模型和其他条目会保留。"),
            "移除模型",
            "取消",
        ) {
            return;
        }
        let body = json!({"revision":view["revision"],"targetId":row["targetId"],"id":row["id"],"using":false});
        self.action(
            "移除此客户端模型",
            "/api/desktop/models/use",
            body,
            move |u, result| u.model_saved_locally(&row, &view, &result),
        );
    }
    fn paint(&self) {
        let base = AutoBufferedPaintDC::new(&self.graph);
        let dc = GraphicsDC::new(&base);
        let t = theme::theme();
        dc.set_background(t.bg_card);
        dc.clear();
        dc.set_font(&theme::font(theme::TextRole::Body));
        self.hits.borrow_mut().clear();
        let size = self.graph.get_client_size();

        let runtime = self.activity.borrow();
        let fresh = self.fresh.get().elapsed() < Duration::from_secs(12);
        let client = runtime["clients"]
            .as_array()
            .and_then(|a| a.iter().find(|v| v["client"] == self.id.key()));
        let opened = if fresh {
            client.and_then(|c| c["opened"].as_bool())
        } else {
            None
        };
        let configured = if fresh {
            client.and_then(|c| c["configured"].as_bool())
        } else {
            None
        };
        let empty = Vec::new();
        let requests = client
            .and_then(|c| c["requests"].as_array())
            .unwrap_or(&empty);
        let now =
            runtime["at"].as_i64().unwrap_or(0) + self.fresh.get().elapsed().as_millis() as i64;
        let flowing = fresh
            && theme::motion_enabled()
            && requests.iter().any(|r| {
                r["phase"] != "waiting"
                    && now.saturating_sub(r["lastEvidenceAt"].as_i64().unwrap_or(0)) < 5000
            });
        let phase = (self.fresh.get().elapsed().as_secs_f64() * 0.55) % 1.;
        let execution = if !fresh {
            "执行状态未知"
        } else {
            match self.id {
                ClientId::Codex => {
                    let r = &runtime["execution"]["codex"];
                    if r["connected"] == true
                        && r["initialized"] == true
                        && r["healthy"] == true
                        && r["stale"] != true
                    {
                        "执行就绪"
                    } else {
                        "执行未就绪"
                    }
                }
                ClientId::Tiangong => {
                    match runtime["overview"]["gmclaw"]["bridge"]["state"].as_str() {
                        Some("connected") => "执行就绪",
                        Some("not_configured") => "未启用外部执行",
                        Some("auth_failed" | "error") => "执行需处理",
                        _ => "执行待连接",
                    }
                }
                ClientId::WorkBuddy => "支持模型接入",
                _ => "在客户端中使用",
            }
        };
        let model_label = match configured {
            Some(true) => {
                if requests.is_empty() {
                    "使用中".into()
                } else {
                    format!("{} 个请求中", requests.len())
                }
            }
            Some(false) => "未使用".into(),
            None => "状态未知".into(),
        };
        let channel_label = if fresh && !requests.is_empty() {
            requests
                .first()
                .and_then(|r| r["channel"].as_str())
                .unwrap_or("正在路由")
        } else {
            "查看模型渠道"
        };
        let chat_count = runtime["chat"]["accounts"].as_array().map(|a| {
            a.iter()
                .filter(|r| r["connected"] == true && r["enabled"] == true)
                .count()
        });
        let chat_label: String = match self.id {
            ClientId::WorkBuddy => "外部执行待接通".into(),
            ClientId::Codex | ClientId::Tiangong => chat_count
                .map(|n| {
                    if n > 0 {
                        format!("{n} 个账号在线")
                    } else {
                        "未接入".into()
                    }
                })
                .unwrap_or("待读取".into()),
            _ => "由客户端管理".into(),
        };
        let scale = visual::scale(&self.graph);
        let c = Canvas::new(&dc, scale);
        let view = ClientDiagram {
            id: self.id,
            opened: match opened {
                Some(true) => "已打开",
                Some(false) => "未打开",
                None => "运行状态未知",
            },
            execution,
            model: &model_label,
            channel: channel_label,
            chat: &chat_label,
            opened_state: opened,
            model_state: configured,
            chat_state: None,
            hub: if fresh { Some(true) } else { None },
            flowing,
        };
        *self.hits.borrow_mut() = visual::draw_client(
            &c,
            Size::new(
                (size.width as f64 / scale) as i32,
                (size.height as f64 / scale) as i32,
            ),
            &view,
            phase,
        );
    }
    fn select(&self, index: usize) {
        if matches!(index, 2 | 3) {
            return;
        }
        self.book.change_selection(index);
        if let Some(management) = &self.management {
            management.set_visible(index == super::client_management::TAB, self.launch);
        }
        if index == 0
            && let Some(overview) = &self.enhanced
        {
            overview.reflow();
        } else if index == 1 {
            let draft = self.selected().is_some_and(|r| r["draft"] == true);
            self.model_view.show_draft(draft);
        } else if index == 4 {
            self.settings.set_targets(&self.models.borrow(), self.id);
            if let Some(share) = &self.workbuddy_share {
                share.read();
            }
        }
        for (i, tab) in self.tabs.iter().enumerate() {
            tab.set_selected(i == index);
        }
        self.launch.set_kind(if index == 0 {
            super::controls::ButtonKind::Primary
        } else {
            super::controls::ButtonKind::Secondary
        });
    }
}

#[cfg(all(test, windows))]
#[test]
fn four_access_pages_keep_actions_aligned_and_configuration_details_local() {
    use super::{
        native_model_review::{capture, click},
        text::{GuiLocale, GuiText},
    };
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let text = GuiText::new(GuiLocale::ZhCn);
        let frame = Frame::builder()
            .with_title("hidden client settings")
            .build();
        frame.set_font(&theme::font(theme::TextRole::Body));
        let root = Panel::builder(&frame).build();
        let shell = Shell::new(&root, &frame);
        let col = BoxSizer::builder(Orientation::Vertical).build();
        col.add(&shell.panel, 1, SizerFlag::Expand, 0);
        root.set_sizer(col, false);
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add(&root, 1, SizerFlag::Expand, 0);
        frame.set_sizer(outer, false);
        for id in [
            ClientId::WorkBuddy,
            ClientId::Tiangong,
            ClientId::DeepSeekHarness,
            ClientId::ZCode,
        ] {
            let ui = ClientPage::new(&shell, id, frame, ApiClient::new(String::new(), text));
            *ui.models.borrow_mut() = json!({"targets":[{"id":"example","client":id.key(),"label":"合成位置","root":"C:/Example"}]});
            let actions = Some((ui.launch, ui.reload));
            match id {
                ClientId::WorkBuddy => {
                    let tab = super::workbuddy::create_with_settings(
                        &ui.model_host,
                        text,
                        Some(&ui.settings_host),
                        actions,
                    );
                    ui.attach_model(&tab.page);
                    ui.workbuddy_share.as_ref().unwrap().review_ready();
                    assert!(
                        !ui.settings_host
                            .find_window_by_name("workbuddy-restore")
                            .unwrap()
                            .is_shown()
                    );
                }
                ClientId::Tiangong => {
                    let tab = super::gmclaw::create_with_settings(
                        &ui.model_host,
                        text,
                        Some(&ui.settings_host),
                        actions,
                    );
                    ui.attach_model(&tab.page);
                    assert!(
                        ui.settings_host
                            .find_window_by_name("tiangong-local-assistance")
                            .unwrap()
                            .is_shown()
                    );
                }
                _ => {}
            }
            // Change the hidden book directly: real tab selection refreshes WorkBuddy.
            shell.navigate(PageId::Client(id));
            ui.book.change_selection(4);
            for (index, tab) in ui.tabs.iter().enumerate() {
                tab.set_selected(index == 4);
            }
            ui.launch.set_primary(false);
            ui.settings.set_targets(&ui.models.borrow(), id);
            let files = ui.settings.view_files;
            let folder = ui.settings.folder.get_parent().unwrap();
            assert!(!folder.is_shown());
            for width in [1190, 900] {
                frame.set_client_size(visual::dip_size(&frame, width, 740));
                frame.layout();
                root.layout();
                shell.panel.layout();
                ui.page.layout();
                ui.book.layout();
                ui.settings_host.layout();
                assert!(!ui.active.get() && !frame.is_shown());
                capture(&ui.page, &format!("{}-access-{}", id.key(), width));
                let right = files.get_position().x + files.get_size().width;
                assert!(right <= ui.settings.files.get_client_size().width);
                if id != ClientId::WorkBuddy {
                    let first = ui.settings.download.unwrap_or(ui.settings.program);
                    assert_eq!(first.get_position().x + first.get_size().width, right);
                    assert!(first.get_position().y < files.get_position().y);
                }
            }
            click(&files);
            assert!(folder.is_shown() && ui.settings.folder.is_enabled());
            assert_eq!(ui.settings.directory(), Some("C:/Example".into()));
            click(&files);
            assert!(!folder.is_shown());
            if id == ClientId::Tiangong {
                let more = ui
                    .settings_host
                    .find_window_by_name("tiangong-maintenance-more")
                    .unwrap();
                let undo = ui
                    .settings_host
                    .find_window_by_name("tiangong-restore")
                    .unwrap();
                click(&more);
                assert!(undo.get_parent().unwrap().is_shown() && !undo.is_shown());
                click(&more);
                assert!(!undo.get_parent().unwrap().is_shown());
            }
        }
        frame.destroy();
    }).unwrap();
}

#[cfg(all(test, windows))]
pub(super) fn review_inline_draft(frame: &Frame, shell: &Shell, id: ClientId) {
    let api = ApiClient::new(
        "http://127.0.0.1:1".into(),
        super::text::GuiText::new(super::text::GuiLocale::ZhCn),
    );
    let ui = ClientPage::new(shell, id, *frame, api);
    let view = json!({"revision":"original-revision","targets":[{"id":"synthetic-target","client":id.key(),"label":"合成位置","modelMode":if id==ClientId::WebStorm {"acp"}else{"gateway"}}],"sources":[{"routeId":"source-a","name":"合成渠道","enabled":true,"models":["gpt-6","gpt-5.6"]}],"codexVisibleModels":["gpt-6"],"copies":if id == ClientId::Codex {json!([])} else {json!([{"id":"saved-entry","client":id.key(),"model":"gpt-6","label":"已有模型","sourceRoute":"source-a","targetId":"synthetic-target","using":true,"sourceChanged":false,"capabilities":{}}])}});
    *ui.models.borrow_mut() = view;
    if id == ClientId::Codex {
        let tab =
            super::codex_tab::create(&ui, super::text::GuiText::new(super::text::GuiLocale::ZhCn));
        ui.attach_model(&tab.page);
        super::codex_tab::bind_model_list(&tab, &ui);
        let focus = tab.clone();
        ui.on_model_focus(move |model| super::codex_tab::focus_model(&focus, model));
        let mut config = crate::ai_gateway::config::AiGatewayConfig::default();
        config.codex_visible_models = vec!["gpt-6".into()];
        config.providers = vec![crate::ai_gateway::config::ProviderConfig {
            name: "合成渠道".into(),
            models: vec!["gpt-6".into(), "gpt-5.6".into()],
            ..Default::default()
        }];
        super::codex_tab::initialize_visible_model_checks(&tab, &config);
        super::codex_tab::set_actions_enabled(&tab, true);
        let picker = super::codex_tab::review_picker(&tab);
        super::codex_tab::review_remote_model_updates(&tab, &mut config);
        ui.select(1);
        picker.review_recheck("gpt-6");
        assert!(picker.has_draft());
        config.codex_visible_models = vec!["gpt-5.6".into()];
        ui.models.borrow_mut()["codexVisibleModels"] = json!(["gpt-5.6"]);
        super::codex_tab::initialize_visible_model_checks(&tab, &config);
        ui.render();
        assert_eq!(ui.selected().unwrap()["model"], "gpt-6");
        super::native_model_review::click(&ui.model_list.review_remove(0));
        ui.render();
        assert!(picker.selected_models().is_empty());
        assert!(ui.rows.borrow().is_empty());
        super::codex_tab::reload_visible_models(&tab);
        ui.render();
        assert_eq!(ui.selected().unwrap()["model"], "gpt-5.6");
        assert_eq!(picker.selected_models(), ["gpt-5.6"]);
        config.codex_visible_models = vec!["gpt-6".into()];
        ui.models.borrow_mut()["codexVisibleModels"] = json!(["gpt-6"]);
        super::codex_tab::initialize_visible_model_checks(&tab, &config);
        ui.render();
        ui.model_view.add.enable(true);
        shell.navigate(PageId::Client(id));
        frame.layout();
        shell.panel.layout();
        ui.page.layout();
        let candidate_size = picker.page.get_client_size();
        assert!(candidate_size.width >= ui.page.from_dip(240));
        assert!(candidate_size.height >= ui.page.from_dip(120));
        for _ in 0..4 {
            super::native_model_review::click(&ui.model_view.add);
            assert_eq!(ui.selected().unwrap()["draft"], true);
            assert!(ui.model_host.is_shown());
            assert!(!ui.model_view.workspace.fields.page.is_shown());
            picker.show_discovered(0, &["discovered-model".into()]);
            assert_eq!(picker.selected_models(), vec!["gpt-6"]);
            picker.select_models(&["discovered-model".into()]);
            ui.render();
            assert_eq!(ui.rows.borrow().len(), 3);
            let index = ui
                .rows
                .borrow()
                .iter()
                .position(|r| r["model"] == "discovered-model")
                .unwrap();
            let previous = ui.selected().unwrap();
            let remove = ui.model_list.review_remove(index as u32);
            assert!(remove.get_label().contains("从可见列表移除"));
            assert!(remove.get_label().contains("discovered-model"));
            assert_ne!(previous["model"], "discovered-model");
            super::native_model_review::click(&remove);
            ui.render();
            assert_eq!(picker.selected_models(), vec!["gpt-6"]);
            assert_eq!(ui.selected().unwrap()["id"], previous["id"]);
            assert!(picker.has_visible_candidate("gpt-5.6"));
            super::native_model_review::click(&ui.model_list.review_remove(1));
            assert!(ui.draft.borrow().is_none());
            assert!(ui.model_host.is_shown());
        }
        picker.remove_model("gpt-6");
        ui.render();
        assert!(ui.rows.borrow().is_empty());
        assert!(picker.selected_models().is_empty());
        assert!(ui.model_host.is_shown());
        super::native_model_review::capture(
            &ui.page,
            &format!(
                "codex-candidates-empty-{}",
                if theme::theme().is_dark {
                    "dark"
                } else {
                    "light"
                }
            ),
        );
        picker.select_models(&["discovered-model".into()]);
        ui.render();
        ui.model_list.review_remove(0);
        super::native_model_review::capture(
            &ui.page,
            &format!(
                "codex-candidates-ready-{}",
                if theme::theme().is_dark {
                    "dark"
                } else {
                    "light"
                }
            ),
        );
        let previous_size = frame.get_client_size();
        ui.models.borrow_mut()["targets"][0]["root"] = json!("C:/Example");
        ui.select(4);
        super::codex_tab::review_access(&ui, &tab, |name, width, height| {
            frame.set_client_size(visual::dip_size(frame, width, height));
            frame.layout();
            shell.panel.layout();
            ui.page.layout();
            ui.book.layout();
            ui.settings_host.layout();
            assert!(!ui.active.get() && !frame.is_shown());
            let mode = if theme::theme().is_dark {
                "dark"
            } else {
                "light"
            };
            super::native_model_review::capture(&ui.page, &format!("codex-access-{name}-{mode}"));
        });
        frame.set_client_size(previous_size);
        ui.select(1);
        frame.layout();
        return;
    }
    ui.render();
    ui.model_view.add.enable(true);
    shell.navigate(PageId::Client(id));
    if id == ClientId::Codex {
        let label = StaticText::builder(&ui.model_host)
            .with_label("已有模型 · 原渠道可见列表（合成）")
            .build();
        ui.model_host
            .get_sizer()
            .unwrap()
            .add(&label, 0, SizerFlag::All, 10);
    }
    let fields = ui.model_fields.as_ref().unwrap();
    if ui.keeps_edits() {
        ui.review_model_edits();
    }
    for _ in 0..4 {
        super::native_model_review::click(&ui.model_view.add);
        super::native_model_review::click(&ui.model_view.add);
        assert_eq!(ui.rows.borrow().len(), 2);
        assert_eq!(ui.selected().unwrap()["draft"], true);
        fields.restore_draft(&json!({"source":"source-a","model":"gpt-5.6","label":"我的模型","context":"200000","output":"16000","efforts":"max","image":1,"protocol":2,"parameters":false}));
        super::native_model_review::click(
            &ui.model_list.find_window_by_name("client-model-0").unwrap(),
        );
        assert_ne!(ui.selected().unwrap()["draft"], true);
        if id == ClientId::Codex {
            assert!(ui.model_host.is_shown());
        }
        super::native_model_review::click(&ui.model_view.add);
        assert_eq!(fields.draft_snapshot()["label"], "我的模型");
        assert_eq!(fields.draft_snapshot()["model"], "gpt-5.6");
        assert_eq!(fields.draft_snapshot()["context"], "200000");
        ui.models.borrow_mut()["revision"] = "external-change".into();
        ui.render();
        let (row, snapshot) = ui.editing_snapshot.borrow().clone().unwrap();
        let body = fields.body(&row, &snapshot, id).unwrap();
        assert_eq!(body["revision"], "original-revision");
        assert_eq!(body["model"], "gpt-5.6");
        ui.reload_model();
        let (row, snapshot) = ui.editing_snapshot.borrow().clone().unwrap();
        assert_eq!(
            fields.body(&row, &snapshot, id).unwrap()["revision"],
            "external-change"
        );
        assert_eq!(fields.draft_snapshot()["label"], "");
        super::native_model_review::click(&ui.model_list.review_remove(1));
        assert!(ui.draft.borrow().is_none());
        assert_eq!(ui.rows.borrow().len(), 1);
        ui.models.borrow_mut()["revision"] = "original-revision".into();
    }
    super::native_model_review::click(&ui.model_view.add);
    fields.restore_draft(&json!({"target":"synthetic-target","source":"source-a","model":"gpt-5.6","label":"我的模型"}));
    {
        let mut view = ui.models.borrow_mut();
        view["sources"].as_array_mut().unwrap().insert(0, json!({
            "routeId":"source-b","name":"另一渠道","enabled":true,"models":["other-model"]
        }));
        view["sources"][1]["models"] = json!(["gpt-6", "gpt-5.6", "discovered-model"]);
        view["copies"][0]["sourceChanged"] = true.into();
        view["revision"] = "catalog-refresh".into();
    }
    ui.render();
    let (row, snapshot) = ui.editing_snapshot.borrow().clone().unwrap();
    let body = fields.body(&row, &snapshot, id).unwrap();
    assert_eq!(body["sourceRoute"], "source-a");
    assert_eq!(body["targetId"], "synthetic-target");
    assert_eq!(body["model"], "gpt-5.6");
    assert_eq!(body["label"], "我的模型");
    assert_eq!(body["revision"], "catalog-refresh");

    super::native_model_review::click(
        &ui.model_list.find_window_by_name("client-model-0").unwrap(),
    );
    {
        let mut view = ui.models.borrow_mut();
        view["sources"][1]["models"] = json!(["gpt-6", "discovered-model"]);
        view["revision"] = "catalog-removal".into();
    }
    ui.render();
    super::native_model_review::click(&ui.model_view.add);
    assert!(fields.draft_snapshot()["model"].is_null());
    assert_eq!(fields.draft_snapshot()["label"], "我的模型");
    let (row, snapshot) = ui.editing_snapshot.borrow().clone().unwrap();
    assert!(fields.body(&row, &snapshot, id).is_err());
    fields.restore_draft(&json!({"model":"discovered-model","label":"我的模型"}));
    let body = fields.body(&row, &snapshot, id).unwrap();
    assert_eq!(body["model"], "discovered-model");
    assert_eq!(body["revision"], "catalog-removal");

    {
        let mut view = ui.models.borrow_mut();
        view["copies"][0]["label"] = "另存的名称".into();
        view["sources"][1]["models"] = json!(["discovered-model", "newer-model"]);
        view["revision"] = "concurrent-client-change".into();
    }
    ui.render();
    assert!(fields.reload.is_shown());
    let (row, snapshot) = ui.editing_snapshot.borrow().clone().unwrap();
    assert_eq!(fields.body(&row, &snapshot, id).unwrap()["revision"], "catalog-removal");
    frame.layout();
    ui.model_view.show_draft(true);
    assert!(!ui.model_view.back.is_shown());
    assert!(
        ui.model_list
            .find_window_by_name("client-model-0")
            .is_some()
    );
    assert!(
        ui.model_list
            .find_window_by_name("client-model-1")
            .is_some()
    );
    let viewport = fields.page.get_client_size();
    assert!(fields.page.get_virtual_size().height <= viewport.height + fields.page.from_dip(2));
    // No timer or network action is started: this uses synthetic in-memory state.
}
fn same_saved_model_rows(before: &Value, after: &Value) -> bool {
    if before == after {
        return true;
    }
    let (Some(before), Some(after)) = (before.as_array(), after.as_array()) else {
        return false;
    };
    before.len() == after.len()
        && before.iter().zip(after).all(|(old, new)| {
            let (Some(old), Some(new)) = (old.as_object(), new.as_object()) else {
                return false;
            };
            // Refreshing the original channel can change this derived flag
            // without changing the client's saved entry.
            old.len() == new.len()
                && old
                    .iter()
                    .all(|(key, value)| key == "sourceChanged" || new.get(key) == Some(value))
        })
}

fn source_label(source: &Value) -> String {
    let name = source["name"].as_str().unwrap_or("来源");
    if let Some(client) = ClientId::ALL.iter().find(|c| source["client"] == c.key()) {
        format!("{} · {name}", visual::client_short(*client))
    } else {
        name.into()
    }
}

pub(super) fn add_field<W: WxWidget, P: WxWidget>(
    parent: &P,
    grid: &FlexGridSizer,
    label: &str,
    field: &W,
) {
    let text = StaticText::builder(parent).with_label(label).build();
    text.set_foreground_color(theme::theme().ink_secondary);
    grid.add(&text, 0, SizerFlag::AlignCenterVertical, 0);
    grid.add(field, 1, SizerFlag::Expand, 0);
}
