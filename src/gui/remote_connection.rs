//! Opt-in personal device networking. All operations use the trusted local API.
mod mobile;
use super::{
    api::ApiClient,
    controls::{Button, ButtonKind, Choice, TextCtrl},
    dialog_job::InlineJob,
    feedback,
    setting_groups::{divider, entry, settings_group},
    shell::{PageId, Shell, SlidingStrip},
    text::GuiText,
    theme,
    widgets::{apply_listctrl_theme, listctrl_report_style},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use wxdragon::{prelude::*, timer::Timer};

type ReadResult = Arc<Mutex<Option<(u64, Result<Value, String>)>>>;

#[derive(Clone)]
pub(super) struct RemotePage {
    frame: Frame,
    page: Panel,
    scroll: ScrolledWindow,
    tabs: SlidingStrip<3>,
    sections: [Panel; 3],
    selected_tab: Rc<Cell<usize>>,
    review_request: Button,
    api: ApiClient,
    text: GuiText,
    enabled: Button,
    display_content: [CheckBox; 4],
    device_name: TextCtrl,
    relay: TextCtrl,
    state_label: StaticText,
    network_label: StaticText,
    code: TextCtrl,
    code_status: StaticText,
    code_expiry: Rc<Cell<Option<u128>>>,
    copy: Button,
    join_code: TextCtrl,
    directories: Choice,
    remove_directory: Button,
    request_card: Panel,
    mobile: mobile::MobilePanel,
    pairing_hint: StaticText,
    devices: ListCtrl,
    requests: ListCtrl,
    create: Button,
    join: Button,
    open: Button,
    revoke: Button,
    approve: Button,
    reject: Button,
    save: Button,
    state: Rc<RefCell<Value>>,
    device_rows: Rc<RefCell<Vec<Value>>>,
    request_rows: Rc<RefCell<Vec<Value>>>,
    job: Rc<InlineJob>,
    pending: ReadResult,
    reading: Arc<AtomicBool>,
    read_generation: Arc<AtomicU64>,
    active: Rc<Cell<bool>>,
    loaded: Rc<Cell<bool>>,
    last_read: Rc<Cell<Instant>>,
    last_error: Rc<RefCell<String>>,
    timer: Rc<RefCell<Option<Timer<Panel>>>>,
}

impl RemotePage {
    pub fn new(frame: &Frame, shell: &Shell, api: ApiClient, text: GuiText) -> Self {
        let page = Panel::builder(&shell.book).build();
        page.set_background_color(theme::theme().bg_app);
        let root = BoxSizer::builder(Orientation::Vertical).build();
        let nav = Panel::builder(&page).build();
        nav.set_background_color(theme::theme().bg_app);
        let toolbar = BoxSizer::builder(Orientation::Horizontal).build();
        let tabs = SlidingStrip::new(nav, [("设备", 70), ("配对", 70), ("设置", 70)], 34, false);
        for key in tabs.keys() {
            toolbar.add(&key, 0, SizerFlag::AlignCenterVertical, 0);
        }
        toolbar.add_stretch_spacer(1);
        let review_request = button(&nav, "查看连接申请", ButtonKind::Secondary);
        toolbar.add(&review_request, 0, SizerFlag::AlignCenterVertical, 0);
        review_request.hide();
        nav.set_sizer(toolbar, false);
        root.add(
            &nav,
            0,
            SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
            page.from_dip(20),
        );
        let scroll = ScrolledWindow::builder(&page)
            .with_style(ScrolledWindowStyle::VScroll)
            .build();
        scroll.set_scroll_rate(0, scroll.from_dip(12));
        scroll.set_background_color(theme::theme().bg_app);
        let column = BoxSizer::builder(Orientation::Vertical).build();
        let views = std::array::from_fn(|index| {
            let panel = Panel::builder(&scroll).build();
            panel.set_background_color(theme::theme().bg_app);
            if index == 0 {
                column.add(&panel, 0, SizerFlag::Expand, 0);
            } else {
                panel.set_min_size(Size::new(scroll.from_dip(925), -1));
                column.add(&panel, 0, SizerFlag::AlignCenterHorizontal, 0);
            }
            panel
        });
        let [device_card, network, settings] = views;
        network.hide();
        settings.hide();
        let device_fields = BoxSizer::builder(Orientation::Vertical).build();
        let network_fields = BoxSizer::builder(Orientation::Vertical).build();
        network.set_sizer(network_fields, false);
        settings.set_sizer(BoxSizer::builder(Orientation::Vertical).build(), false);
        let pairing_hint = label(&network, "", theme::TextRole::Body);
        network_fields.add(
            &pairing_hint,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            network.from_dip(10),
        );
        let request_card = Panel::builder(&network).build();
        request_card.set_background_color(theme::theme().bg_app);
        let request_fields = BoxSizer::builder(Orientation::Vertical).build();
        let requests = table(&request_card, &[("设备", 300), ("状态", 230)], 96);
        request_fields.add(
            &requests,
            0,
            SizerFlag::Expand | SizerFlag::All,
            request_card.from_dip(10),
        );
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let approve = button(&request_card, "允许连接", ButtonKind::Secondary);
        let reject = button(&request_card, "拒绝", ButtonKind::Secondary);
        row.add(&approve, 0, SizerFlag::Right, request_card.from_dip(10));
        row.add(&reject, 0, SizerFlag::default(), 0);
        request_fields.add_sizer(&row, 0, SizerFlag::All, request_card.from_dip(10));
        request_card.set_sizer(request_fields, false);
        network_fields.add(
            &request_card,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            network.from_dip(8),
        );
        request_card.hide();
        let access = Panel::builder(&settings).build();
        let group = settings_group(&settings, access, "远程连接");
        let row = entry(&access, &group, 64);
        row.add(
            &label(&access, "启用远程连接", theme::TextRole::Body),
            0,
            SizerFlag::AlignCenterVertical,
            0,
        );
        row.add_stretch_spacer(1);
        let enabled = Button::switch(&access, "启用远程连接", "", Size::new(46, 34));
        enabled.enable(false);
        row.add(&enabled, 0, SizerFlag::AlignCenterVertical, 0);
        let state_label = label(&device_card, "正在读取设备状态…", theme::TextRole::Body);
        device_fields.add(
            &state_label,
            0,
            SizerFlag::Left | SizerFlag::Bottom,
            settings.from_dip(10),
        );
        let info = Panel::builder(&settings).build();
        let group = settings_group(&settings, info, "设备信息");
        let device_name = TextCtrl::builder(&info)
            .with_size(Size::new(-1, 34))
            .build();
        device_name.set_max_length(80);
        let relay = TextCtrl::builder(&info)
            .with_size(Size::new(-1, 34))
            .build();
        relay.set_hint("留空使用默认公共节点");
        for (name, input) in [("设备名称", device_name), ("连接节点", relay)] {
            let row = entry(&info, &group, 58);
            row.add(
                &label(&info, name, theme::TextRole::Body),
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Right,
                info.from_dip(20),
            );
            row.add(&input, 1, SizerFlag::AlignCenterVertical, 0);
            divider(&info, &group);
        }
        let row = entry(&info, &group, 58);
        let save = button(&info, "保存设置", ButtonKind::Secondary);
        row.add(
            &label(&info, "仅保存设备名称和连接节点", theme::TextRole::Caption),
            0,
            SizerFlag::AlignCenterVertical,
            0,
        );
        row.add_stretch_spacer(1);
        row.add(&save, 0, SizerFlag::AlignCenterVertical, 0);

        let content = Panel::builder(&settings).build();
        let group = settings_group(&settings, content, "显示内容（本机发送） · 勾选后自动保存");
        let row = entry(&content, &group, 58);
        let display_content = ["思考过程", "工具执行", "文件变更", "产物"].map(|name| {
            let checkbox = CheckBox::builder(&content).with_label(name).build();
            checkbox.set_foreground_color(theme::theme().ink_primary);
            checkbox.set_background_color(theme::theme().bg_card);
            checkbox.enable(false);
            row.add(
                &checkbox,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Right,
                content.from_dip(22),
            );
            checkbox
        });
        let display_hint = label(
            &content,
            "仅影响本机之后发送的内容，另一台电脑由对方设置。",
            theme::TextRole::Caption,
        );
        group.add(
            &display_hint,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            content.from_dip(14),
        );

        let workspace = Panel::builder(&settings).build();
        let group = settings_group(&settings, workspace, "Codex 工作目录 · 添加或移除后生效");
        let row = entry(&workspace, &group, 58);
        let directories = Choice::builder(&workspace).build();
        directories.set_name("已添加的本机目录");
        directories.set_tooltip("这里添加的目录可在已配对设备的新建会话窗口中选择。");
        row.add(&directories, 1, SizerFlag::AlignCenterVertical, 0);
        let add_directory = button(&workspace, "添加工作目录", ButtonKind::Secondary);
        let remove_directory = button(&workspace, "从列表移除", ButtonKind::Ghost);
        for b in [add_directory, remove_directory] {
            row.add(
                &b,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Left,
                workspace.from_dip(8),
            );
        }

        let computer = Panel::builder(&network).build();
        let group = settings_group(&network, computer, "电脑配对 · 任选一个方向");
        let row = entry(&computer, &group, 76);
        let caption = BoxSizer::builder(Orientation::Vertical).build();
        let code_status = label(&computer, "获取后 10 分钟内有效", theme::TextRole::Caption);
        caption.add(
            &label(&computer, "本机连接码", theme::TextRole::Body),
            0,
            SizerFlag::Bottom,
            computer.from_dip(3),
        );
        caption.add(&code_status, 0, SizerFlag::default(), 0);
        row.add_sizer(
            &caption,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            computer.from_dip(14),
        );
        let code = TextCtrl::builder(&computer)
            .with_style(TextCtrlStyle::ReadOnly)
            .with_size(Size::new(-1, 34))
            .build();
        code.set_hint("仅发送给自己的另一台电脑");
        row.add(&code, 1, SizerFlag::AlignCenterVertical, 0);
        let create = button(&computer, "获取本机连接码", ButtonKind::Secondary);
        let copy = button(&computer, "复制连接码", ButtonKind::Ghost);
        for action in [create, copy] {
            row.add(
                &action,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Left,
                computer.from_dip(8),
            );
        }
        divider(&computer, &group);
        let row = entry(&computer, &group, 64);
        row.add(
            &label(&computer, "另一台电脑的连接码", theme::TextRole::Body),
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            computer.from_dip(14),
        );
        let join_code = TextCtrl::builder(&computer)
            .with_size(Size::new(-1, 34))
            .build();
        join_code.set_hint("粘贴另一台 Hub 的连接码");
        let join = button(&computer, "加入并请求连接", ButtonKind::Secondary);
        row.add(
            &join_code,
            1,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            computer.from_dip(8),
        );
        row.add(&join, 0, SizerFlag::AlignCenterVertical, 0);

        let network_label = label(&computer, "", theme::TextRole::Caption);
        group.add(
            &network_label,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            computer.from_dip(14),
        );
        let mobile = mobile::MobilePanel::new(&network);
        let devices = table(
            &device_card,
            &[("设备", 250), ("连接", 150), ("授权", 130)],
            155,
        );
        device_fields.add(
            &devices,
            0,
            SizerFlag::Expand | SizerFlag::All,
            device_card.from_dip(10),
        );
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let open = button(&device_card, "打开会话网页", ButtonKind::Primary);
        let revoke = button(&device_card, "删除已授权设备…", ButtonKind::Ghost);
        let refresh = button(&device_card, "刷新", ButtonKind::Ghost);
        for item in [open, revoke, refresh] {
            row.add(&item, 0, SizerFlag::Right, device_card.from_dip(10));
        }
        device_fields.add_sizer(&row, 0, SizerFlag::All, device_card.from_dip(10));
        device_card.set_sizer(device_fields, false);
        let status = label(&scroll, "", theme::TextRole::Caption);
        status.hide();
        let inside = BoxSizer::builder(Orientation::Vertical).build();
        inside.add_sizer(
            &column,
            0,
            SizerFlag::Expand | SizerFlag::All,
            scroll.from_dip(20),
        );
        scroll.set_sizer(inside, false);
        root.add(&scroll, 1, SizerFlag::Expand, 0);
        page.set_sizer(root, false);
        shell.register_viewport(PageId::Remote, &page);

        let ui = Self {
            frame: *frame,
            page,
            scroll,
            tabs,
            sections: views,
            selected_tab: Default::default(),
            review_request,
            api,
            text,
            enabled,
            display_content,
            device_name,
            relay,
            state_label,
            network_label,
            code,
            code_status,
            code_expiry: Default::default(),
            copy,
            join_code,
            request_card,
            mobile,
            pairing_hint,
            directories,
            remove_directory,
            devices,
            requests,
            create,
            join,
            open,
            revoke,
            approve,
            reject,
            save,
            state: Default::default(),
            device_rows: Default::default(),
            request_rows: Default::default(),
            job: Rc::new(InlineJob::new(page, status)),
            pending: Default::default(),
            reading: Default::default(),
            read_generation: Default::default(),
            active: Default::default(),
            loaded: Default::default(),
            last_read: Rc::new(Cell::new(Instant::now() - Duration::from_secs(30))),
            last_error: Default::default(),
            timer: Default::default(),
        };
        let u = ui.clone();
        add_directory.on_click(move |_| {
            let dialog = DirDialog::builder(&u.frame, "选择在远程会话中使用的本机目录", "")
                .with_style(DirDialogStyle::MustExist.bits())
                .build();
            let selected = (dialog.show_modal() == ID_OK)
                .then(|| dialog.get_path())
                .flatten();
            dialog.destroy();
            if let Some(path) = selected {
                u.post("workspace", json!({"path":path}), "添加工作目录", |_| {});
            }
        });
        let u = ui.clone();
        remove_directory.on_click(move |_| {
            let path = u.directories.get_selection().and_then(|i| {
                u.state.borrow()["workspaceDirs"]
                    .get(i as usize)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            });
            if let Some(path) = path {
                u.post(
                    "workspace",
                    json!({"path":path,"remove":true}),
                    "从列表移除工作目录",
                    |_| {},
                );
            }
        });
        ui.bind(refresh);
        ui.controls();
        ui
    }

    fn bind(&self, refresh: Button) {
        self.mobile.bind(self);
        let ui = self.clone();
        self.join_code
            .on_text_changed(move |_| ui.pairing_emphasis());
        for field in [self.device_name, self.relay] {
            let ui = self.clone();
            field.on_text_changed(move |_| ui.settings_emphasis());
        }
        for checkbox in self.display_content {
            let ui = self.clone();
            checkbox.on_toggled(move |_| {
                let [reasoning, tool, file_change, artifact] = ui.display_content.map(|c| c.is_checked());
                let updated = ui.clone();
                ui.post(
                    "display-content",
                    json!({"reasoning":reasoning,"tool":tool,"fileChange":file_change,"artifact":artifact}),
                    "保存显示内容",
                    move |value| {
                        updated.state.borrow_mut()["displayContent"] = value["displayContent"].clone();
                        updated.render();
                    },
                );
            });
        }
        for (index, key) in self.tabs.keys().into_iter().enumerate() {
            let ui = self.clone();
            key.on_click(move |_| ui.select_tab(index));
        }
        let ui = self.clone();
        self.review_request.on_click(move |_| ui.select_tab(1));
        let ui = self.clone();
        self.enabled.on_click(move |_| {
            let enabled = ui.enabled.selected();
            ui.post(
                "settings",
                json!({"enabled":enabled}),
                "更新远程连接",
                |_| {},
            );
        });
        let ui = self.clone();
        self.save.on_click(move |_| {
            let saved = ui.clone();
            let name = ui.device_name.get_value();
            let relay = ui.relay.get_value();
            ui.post(
                "settings",
                json!({"enabled":ui.state.borrow()["enabled"] == true,"deviceName":name,"relayUrl":relay}),
                "保存连接设置",
                move |value| saved.settings_saved(&value, &name, &relay),
            );
        });
        let ui = self.clone();
        self.create.on_click(move |_| {
            let output = ui.clone();
            ui.post("create", json!({}), "获取连接码", move |result| {
                let code = result["code"].as_str().unwrap_or_default();
                match crate::remote_network::connection_code_expiry(code) {
                    Some(expiry) => output.show_code(code, expiry),
                    None => output.clear_code("连接码无效或已过期，请重新获取。"),
                }
            });
        });
        let ui = self.clone();
        self.copy.on_click(move |_| {
            ui.expire_code(crate::types::now_ms());
            if !ui.copy.is_enabled() || ui.code_expiry.get().is_none() {
                return;
            }
            let code = ui.code.get_value();
            if wxdragon::clipboard::Clipboard::get().set_text(&code) {
                feedback::success(&ui.page, "连接码已复制，请发给你自己的设备");
            } else {
                feedback::error(&ui.page, "无法复制，请直接选中连接码复制");
            }
        });
        let ui = self.clone();
        self.join.on_click(move |_| {
            let code = ui.join_code.get_value();
            if code.trim().is_empty() {
                feedback::error(&ui.page, "请粘贴另一台 Hub 的连接码");
                return;
            }
            let input = ui.join_code;
            ui.post(
                "join",
                json!({"code":code.trim()}),
                "请求连接",
                move |_| input.clear(),
            );
        });
        let ui = self.clone();
        self.open.on_click(move |_| {
            let device = ui.selected_device();
            let frame = ui.frame;
            let text = ui.text;
            ui.post(
                "open",
                json!({"deviceId":device.as_ref().and_then(|d|d["id"].as_str())}),
                "打开会话网页",
                move |result| {
                    if let Err(error) = open_session_page(&result, |url| {
                        super::browser::open_url_in_browser(text, url)
                    }) {
                        feedback::error(&frame, &error);
                    }
                },
            );
        });
        let ui = self.clone();
        self.revoke.on_click(move |_| {
            // Snapshot both labels and stable IDs. Polling continues in a modal dialog.
            let devices = authorized_devices(&ui.state.borrow());
            if devices.is_empty() {
                feedback::error(&ui.page, "没有可以删除的已授权设备");
                return;
            }
            let labels: Vec<_> = devices
                .iter()
                .map(|(id, name, online)| {
                    let link = if *online { "在线" } else { "离线" };
                    if devices.iter().filter(|(_, other, _)| other == name).count() > 1 {
                        format!("{name} · {link} · {id}")
                    } else {
                        format!("{name} · {link}")
                    }
                })
                .collect();
            let dialog = SingleChoiceDialog::builder(
                &ui.frame,
                "请选择要删除的设备。确认后将断开它的远程访问，再次连接需要重新授权。",
                "删除已授权设备",
                &labels.iter().map(String::as_str).collect::<Vec<_>>(),
            )
            .build();
            let selected_id = ui
                .selected_device()
                .and_then(|v| v["id"].as_str().map(String::from));
            if let Some(index) = devices
                .iter()
                .position(|(id, _, _)| Some(id) == selected_id.as_ref())
            {
                dialog.set_selection(index as i32);
            }
            let index = (dialog.show_modal() == ID_OK).then(|| dialog.get_selection() as usize);
            dialog.destroy();
            if let Some((id, _, _)) = index.and_then(|i| devices.get(i)) {
                let after = ui.clone();
                ui.post(
                    "revoke",
                    json!({"deviceId":id}),
                    "删除设备授权",
                    move |new_status| {
                        if new_status["devices"].is_array() {
                            *after.state.borrow_mut() = new_status;
                            after.render();
                        }
                    },
                );
            }
        });
        for (button, action, title) in [
            (self.approve, "pair/approve", "允许设备连接"),
            (self.reject, "pair/reject", "拒绝设备连接"),
        ] {
            let ui = self.clone();
            button.on_click(move |_| {
                if let Some(index) = selected(ui.requests) {
                    if let Some(request) = ui.request_rows.borrow().get(index) {
                        ui.post(
                            action,
                            json!({"requestId":request["requestId"]}),
                            title,
                            |_| {},
                        );
                    }
                } else {
                    feedback::error(&ui.page, "请先选择待确认设备");
                }
            });
        }
        let ui = self.clone();
        refresh.on_click(move |_| ui.fetch());
        for list in [self.devices, self.requests] {
            let ui = self.clone();
            list.on_item_selected(move |_| ui.controls());
            let ui = self.clone();
            list.on_item_deselected(move |_| ui.controls());
        }
        let ui = self.clone();
        let timer = Timer::new(&self.page);
        timer.on_tick(move |_| ui.poll());
        timer.start(200, false);
        self.timer.borrow_mut().replace(timer);
    }

    fn select_tab(&self, tab: usize) {
        if self.selected_tab.replace(tab) == tab {
            return;
        }
        self.tabs.select(tab);
        for (index, panel) in self.sections.iter().enumerate() {
            panel.show(index == tab);
        }
        self.review_request
            .show(tab != 1 && !self.request_rows.borrow().is_empty());
        self.page.layout();
        self.scroll.layout();
        self.scroll.fit_inside();
        self.scroll.scroll_coords(-1, 0);
    }

    pub fn enter(&self, page: PageId) {
        self.active.set(page == PageId::Remote);
        if self.active.get() {
            self.fetch();
        }
    }

    fn show_code(&self, code: &str, expiry: u128) {
        self.code_expiry.set(Some(expiry));
        self.code.change_value(code);
        self.create.set_label("获取本机连接码");
        self.code_status
            .set_label(&format!("有效至 {}", local_expiry_time(expiry)));
        self.scroll.layout();
        self.scroll.fit_inside();
    }

    fn clear_code(&self, message: &str) {
        self.code_expiry.set(None);
        self.code.change_value("");
        self.copy.enable(false);
        self.pairing_emphasis();
        self.create.set_label("重新获取");
        self.code_status.set_label(message);
        self.scroll.layout();
        self.scroll.fit_inside();
    }

    fn expire_code(&self, now: u128) {
        if self.code_expiry.get().is_some_and(|expiry| now >= expiry) {
            self.clear_code("连接码已过期，请重新获取。");
        }
    }

    fn post(&self, action: &str, body: Value, title: &str, complete: impl FnOnce(Value) + 'static) {
        self.read_generation.fetch_add(1, Ordering::SeqCst);
        let ui = self.clone();
        let changes_network = matches!(action, "settings" | "join");
        self.job.start_with_feedback(
            self.api.clone(),
            title,
            &format!("/api/remote-network/{action}"),
            body,
            !matches!(action, "create" | "open"),
            move |result| {
                if let Ok(value) = result {
                    if changes_network && ui.code_expiry.get().is_some() {
                        let previous = ui.state.borrow();
                        if value["enabled"] != true
                            || value["networkName"] != previous["networkName"]
                            || value["relayUrl"] != previous["relayUrl"]
                        {
                            ui.clear_code("网络设置已更改，请重新获取。");
                        }
                    }
                    complete(value);
                }
                ui.fetch();
                ui.controls();
            },
        );
        self.controls();
    }

    fn fetch(&self) {
        if self.reading.swap(true, Ordering::SeqCst) {
            return;
        }
        self.last_read.set(Instant::now());
        let generation = self.read_generation.load(Ordering::SeqCst);
        let (api, pending, reading) =
            (self.api.clone(), self.pending.clone(), self.reading.clone());
        std::thread::spawn(move || {
            let result = api
                .request_text(
                    api.http
                        .get(format!("{}/api/remote-network/status", api.base_url))
                        .header("x-tiancai-desktop", "1")
                        .timeout(Duration::from_secs(10)),
                )
                .map_err(|error| friendly_error(&error))
                .and_then(|text| {
                    serde_json::from_str(&text).map_err(|_| "远程连接状态无效".into())
                });
            if let Ok(mut slot) = pending.lock() {
                *slot = Some((generation, result));
            }
            reading.store(false, Ordering::SeqCst);
            wxdragon::wake_up_idle();
        });
    }

    fn poll(&self) {
        if self.code_expiry.get().is_some() {
            self.expire_code(crate::types::now_ms());
        }
        let result = self.pending.lock().ok().and_then(|mut slot| slot.take());
        if let Some((generation, result)) = result
            && generation == self.read_generation.load(Ordering::SeqCst)
        {
            match result {
                Ok(value) => {
                    if !self.loaded.replace(true) {
                        self.device_name
                            .change_value(value["deviceName"].as_str().unwrap_or(""));
                        self.relay
                            .change_value(value["relayUrl"].as_str().unwrap_or(""));
                    }
                    if self.state.borrow()["workspaceDirs"] != value["workspaceDirs"] {
                        let old_path = self.directories.get_selection().and_then(|i| {
                            self.state.borrow()["workspaceDirs"]
                                .get(i as usize)
                                .cloned()
                        });
                        self.directories.clear();
                        if let Some(dirs) = value["workspaceDirs"].as_array() {
                            for path in dirs.iter().filter_map(Value::as_str) {
                                self.directories.append(path);
                            }
                            if !dirs.is_empty() {
                                self.directories.set_selection(
                                    dirs.iter()
                                        .position(|v| Some(v) == old_path.as_ref())
                                        .unwrap_or(0) as u32,
                                );
                            }
                        }
                    }
                    *self.state.borrow_mut() = value;
                    self.render();
                }
                Err(error) if self.active.get() => self.report_error(&error),
                Err(_) => {}
            }
        }
        if self.active.get()
            && !self.job.is_running()
            && self.last_read.get().elapsed() >= Duration::from_secs(3)
        {
            self.fetch();
        }
    }

    fn report_error(&self, error: &str) {
        if !error.is_empty() && self.last_error.borrow().as_str() != error {
            *self.last_error.borrow_mut() = error.to_owned();
            feedback::error(&self.page, error);
        }
    }

    fn render(&self) {
        let state = self.state.borrow();
        let enabled = state["enabled"] == true;
        self.enabled.set_selected(enabled);
        for (checkbox, key) in
            self.display_content
                .into_iter()
                .zip(["reasoning", "tool", "fileChange", "artifact"])
        {
            checkbox.set_value(state["displayContent"][key] == true);
        }
        self.state_label
            .set_label(if state["runtimeReady"] != true {
                "内置组网暂不可用 · 请查看错误提示"
            } else if !enabled {
                "远程连接未启用。请在「设置」中开启。"
            } else if !state["networkName"].as_str().is_some_and(|s| !s.is_empty()) {
                "打开「配对」，连接自己的另一台电脑。"
            } else if state["connected"] == true {
                "网络已连接 · 可查看设备状态并打开会话"
            } else if state["lastError"].as_str().is_some_and(|s| !s.is_empty()) {
                "连接失败 · 请检查错误提示或更换节点"
            } else if state["networkReady"] == true {
                "正在连接网络 · 等待组网节点和自己的设备"
            } else {
                "网络尚未启动 · 请检查连接设置或重新启用"
            });
        self.network_label.set_label(
            &state["networkName"]
                .as_str()
                .filter(|name| !name.is_empty())
                .map(|name| format!("当前网络：{name}"))
                .unwrap_or_else(|| "还没有个人网络".into()),
        );
        self.pairing_hint.set_label(&pairing_guidance(&state));
        self.pairing_hint.wrap(
            (self.scroll.get_client_size().width - self.scroll.from_dip(52))
                .max(self.scroll.from_dip(260)),
        );
        let rows = state["devices"].as_array().cloned().unwrap_or_default();
        if *self.device_rows.borrow() != rows {
            let selected_id = self.selected_device().map(|d| d["id"].clone());
            self.devices.delete_all_items();
            for (index, row) in rows.iter().enumerate() {
                let index = index as i64;
                self.devices
                    .insert_item(index, row["name"].as_str().unwrap_or("未命名设备"), None);
                self.devices
                    .set_item_text_by_column(index, 1, connection_text(row));
                self.devices
                    .set_item_text_by_column(index, 2, authorization_text(row));
                if selected_id.as_ref() == Some(&row["id"]) {
                    self.devices.set_item_state(
                        index,
                        ListItemState::Selected,
                        ListItemState::Selected,
                    );
                }
            }
            *self.device_rows.borrow_mut() = rows;
        }
        let mut rows = state["pendingPairings"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if let Some(expiry) = self.code_expiry.get() {
            if !enabled || state["runtimeReady"] != true || state["networkReady"] == false {
                self.clear_code("连接码已失效，请重新获取。");
            } else if rows
                .iter()
                .any(|row| row["expiresAt"].as_u64().map(u128::from) == Some(expiry))
            {
                self.clear_code("连接码已使用。");
            }
        }
        rows.sort_by(|a, b| a["requestId"].as_str().cmp(&b["requestId"].as_str()));
        if *self.request_rows.borrow() != rows {
            let previous_id = selected(self.requests).and_then(|i| {
                self.request_rows
                    .borrow()
                    .get(i)
                    .map(|r| r["requestId"].clone())
            });
            let was_empty = self.request_rows.borrow().is_empty();
            let selection = rows
                .iter()
                .position(|r| Some(&r["requestId"]) == previous_id.as_ref())
                .or_else(|| (rows.len() == 1).then_some(0));
            self.requests.delete_all_items();
            for (index, row) in rows.iter().enumerate() {
                self.requests.insert_item(
                    index as i64,
                    row["deviceName"].as_str().unwrap_or("新设备"),
                    None,
                );
                self.requests.set_item_text_by_column(
                    index as i64,
                    1,
                    "请求访问本机 Codex / 天工会话",
                );
            }
            self.request_card.show(!rows.is_empty());
            self.review_request
                .set_label(&format!("查看连接申请（{}）", rows.len()));
            self.review_request
                .show(!rows.is_empty() && self.selected_tab.get() != 1);
            self.page.layout();
            if let Some(i) = selection {
                self.requests.set_item_state(
                    i as i64,
                    ListItemState::Selected,
                    ListItemState::Selected,
                );
            }
            if was_empty && !rows.is_empty() && self.active.get() && self.selected_tab.get() == 1 {
                self.scroll.scroll_coords(-1, 0);
            }
            *self.request_rows.borrow_mut() = rows;
        }
        if let Some(error) = state["lastError"].as_str() {
            if self.active.get() {
                self.report_error(error);
            }
        } else {
            self.last_error.borrow_mut().clear();
        }
        drop(state);
        self.controls();
        self.scroll.layout();
        self.scroll.fit_inside();
    }

    fn selected_device(&self) -> Option<Value> {
        selected(self.devices).and_then(|index| self.device_rows.borrow().get(index).cloned())
    }

    fn settings_saved(&self, result: &Value, name: &str, relay: &str) {
        // A reply may normalize the name or expand an empty relay to the default.
        // Do not replace edits made while that request was in flight.
        let mut state = self.state.borrow_mut();
        for (field, key, submitted) in [
            (self.device_name, "deviceName", name),
            (self.relay, "relayUrl", relay),
        ] {
            if let Some(saved) = result[key].as_str() {
                if submitted != saved && field.get_value() == submitted {
                    field.change_value(saved);
                }
                state[key] = result[key].clone();
            }
        }
    }

    fn settings_emphasis(&self) {
        let state = self.state.borrow();
        self.save.set_primary(
            self.save.is_enabled()
                && (self.device_name.get_value()
                    != state["deviceName"].as_str().unwrap_or_default()
                    || self.relay.get_value() != state["relayUrl"].as_str().unwrap_or_default()),
        );
    }

    fn pairing_emphasis(&self) {
        let join = self.join.is_enabled() && !self.join_code.get_value().trim().is_empty();
        self.join.set_primary(join);
        self.create
            .set_primary(!join && self.create.is_enabled() && !self.copy.is_enabled());
        self.copy.set_kind(if !self.copy.is_enabled() {
            ButtonKind::Ghost
        } else if join {
            ButtonKind::Secondary
        } else {
            ButtonKind::Primary
        });
    }

    fn controls(&self) {
        let state = self.state.borrow();
        let available = self.loaded.get() && !self.job.is_running();
        self.mobile.update(&state, available);
        let enabled = state["enabled"] == true;
        let ready = state["runtimeReady"] == true;
        self.enabled.enable(available);
        for checkbox in self.display_content {
            checkbox.enable(available);
        }
        self.save.enable(available);
        self.settings_emphasis();
        self.create.enable(available && enabled && ready);
        self.copy.enable(
            available
                && enabled
                && ready
                && self
                    .code_expiry
                    .get()
                    .is_some_and(|expiry| crate::types::now_ms() < expiry),
        );
        self.join.enable(available && enabled && ready);
        self.pairing_emphasis();
        self.remove_directory
            .enable(available && self.directories.get_selection().is_some());
        self.open.enable(
            available
                && enabled
                && ready
                && self
                    .selected_device()
                    .is_none_or(|d| d["paired"] == true || d["id"] == state["deviceId"]),
        );
        self.revoke
            .enable(available && !authorized_devices(&state).is_empty());
        self.approve
            .enable(available && selected(self.requests).is_some());
        self.reject
            .enable(available && selected(self.requests).is_some());
    }
}

fn open_session_page(
    response: &Value,
    open: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    let url = response["url"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("没有收到会话地址，请重试。")?;
    // The generic browser error includes a download URL. Avoid copying a
    // session link into a notification or its diagnostic details.
    open(url).map_err(|_| "无法打开浏览器，请检查系统默认浏览器后重试。".to_string())
}

#[test]
fn session_page_requires_an_address_and_successful_system_handoff() {
    for response in [json!({}), json!({"url":"  "})] {
        assert!(open_session_page(&response, |_| panic!("no address")).is_err());
    }
    let response = json!({"url":"https://example.invalid/session"});
    let error = open_session_page(&response, |s| Err(format!("failed: {s}"))).unwrap_err();
    assert!(!error.contains("example.invalid"));
    open_session_page(&response, |url| {
        assert_eq!(url, "https://example.invalid/session");
        Ok(())
    })
    .unwrap();
}

fn local_expiry_time(expiry: u128) -> String {
    let seconds = (expiry / 1000) as i64;
    rusqlite::Connection::open_in_memory()
        .and_then(|db| {
            db.query_row(
                "SELECT time(?1, 'unixepoch', 'localtime')",
                [seconds],
                |row| row.get::<_, String>(0),
            )
        })
        .unwrap_or_else(|_| crate::codex_app_config::format_rfc3339_utc(seconds as u64))
}

pub(super) fn friendly_error(error: &str) -> String {
    error
        .find('{')
        .and_then(|start| serde_json::from_str::<Value>(&error[start..]).ok())
        .and_then(|body| {
            body.pointer("/error/message")
                .and_then(Value::as_str)
                .filter(|message| !message.trim().is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| error.to_owned())
}

fn authorized_devices(state: &Value) -> Vec<(String, String, bool)> {
    state["devices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let id = row["id"].as_str()?;
            (row["paired"] == true
                && Some(id) != state["deviceId"].as_str()
                && row["connectionType"] != "local")
                .then(|| {
                    (
                        id.to_owned(),
                        row["name"].as_str().unwrap_or("未命名设备").to_owned(),
                        row["online"] == true,
                    )
                })
        })
        .collect()
}

#[cfg(test)]
#[test]
fn delete_choices_include_offline_pair_not_local_or_discovered_peer() {
    let state = json!({"deviceId":"here","devices":[
        {"id":"here","name":"本机","paired":true},{"id":"offline","name":"工作电脑","paired":true,"online":false},
        {"id":"online","name":"工作电脑","paired":true,"online":true},{"id":"discovered","paired":false}
    ]});
    assert_eq!(
        authorized_devices(&state),
        vec![
            ("offline".into(), "工作电脑".into(), false),
            ("online".into(), "工作电脑".into(), true)
        ]
    );
}

fn pairing_guidance(state: &Value) -> String {
    if state["pendingPairings"]
        .as_array()
        .is_some_and(|requests| !requests.is_empty())
    {
        return "有设备申请连接。核对名称后在本机允许，两台电脑即可互相访问。".into();
    }
    let outgoing = &state["outgoingPairing"];
    if let Some(name) = outgoing["deviceName"].as_str() {
        return if outgoing["delivered"] == true {
            format!("请求已送达「{name}」。请在那台电脑打开「远程连接 → 配对」，点「允许连接」。")
        } else {
            format!("正在联系「{name}」，请求尚未送达。请保持两端 Hub 在线。")
        };
    }
    if let Some(error) = state["pairingError"].as_str().filter(|s| !s.is_empty()) {
        return error.into();
    }
    if state["enabled"] != true {
        return "先在「设置」启用远程连接。".into();
    }
    "提供连接码的电脑需核对设备并允许连接。".into()
}

#[cfg(test)]
#[test]
fn pairing_rows_and_instructions_follow_actual_delivery() {
    let mut status =
        json!({"enabled":true,"outgoingPairing":{"deviceName":"办公室","delivered":false}});
    assert!(pairing_guidance(&status).contains("请求尚未送达"));
    status["outgoingPairing"]["delivered"] = json!(true);
    assert!(pairing_guidance(&status).contains("在那台电脑"));
    status["pendingPairings"] = json!([{"deviceName":"办公室","requestId":"incoming"}]);
    assert!(pairing_guidance(&status).contains("在本机允许"));
    assert_eq!(
        authorization_text(&json!({"online":true,"paired":false,"connectionType":"direct"})),
        "已发现，未配对"
    );
}

fn authorization_text(device: &Value) -> &'static str {
    if device["paired"] == true {
        return if device["connectionType"] == "local" {
            "—"
        } else {
            "已授权"
        };
    }
    match device["connectionType"].as_str() {
        Some("incoming") => "请在本机允许",
        Some("pairing") => "等对方允许",
        Some("sending") => "请求未送达",
        _ => "已发现，未配对",
    }
}

fn connection_text(device: &Value) -> &'static str {
    if device["online"] != true {
        "离线"
    } else {
        match device["connectionType"].as_str() {
            Some("local") => "本机",
            Some("direct") => "直连",
            Some("relay") => "中继",

            _ => "在线",
        }
    }
}
fn selected(list: ListCtrl) -> Option<usize> {
    let row = list.get_next_item(-1, ListNextItemFlag::All, ListItemState::Selected);
    (row >= 0).then_some(row as usize)
}

#[cfg(all(test, windows))]
#[test]
fn computer_code_copy_follows_expiry_and_reissue() {
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().build();
        let host = Panel::builder(&frame).build();
        let shell = Shell::new(&host, &frame);
        let text = GuiText::new(super::text::GuiLocale::ZhCn);
        let ui = RemotePage::new(&frame, &shell, ApiClient::new(String::new(), text), text);
        ui.loaded.set(true);
        *ui.state.borrow_mut() = json!({"runtimeReady":true,"enabled":true,"networkReady":true});
        ui.page
            .set_size(super::visual::dip_size(&ui.page, 780, 760));
        ui.render();
        let motion = theme::motion_enabled();
        theme::set_motion_enabled(false);
        ui.select_tab(2);
        assert!(ui.enabled.selected() && !ui.job.is_running());
        assert_eq!(ui.device_name.get_position().x, ui.relay.get_position().x);
        super::native_model_review::capture(&ui.page, "remote-settings");
        ui.page
            .set_size(super::visual::dip_size(&ui.page, 820, 530));
        ui.select_tab(1);
        theme::set_motion_enabled(motion);
        assert!(ui.create.is_primary() && !ui.join.is_primary());
        assert!(ui.create.is_enabled() && !ui.copy.is_enabled());
        let expiry = crate::types::now_ms() + 600_000;
        ui.show_code("示例一", expiry);
        ui.controls();
        ui.expire_code(expiry - 1);
        assert!(ui.copy.is_enabled());
        assert!(ui.copy.is_primary() && !ui.create.is_primary());
        assert!((ui.code.get_position().y - ui.copy.get_position().y).abs() < ui.page.from_dip(5));
        assert!(ui.join_code.get_position().y > ui.code.get_position().y);
        super::native_model_review::capture(&ui.page, "remote-copy");
        ui.join_code.set_value("另一台电脑的草稿");
        assert!(ui.join.is_primary() && !ui.copy.is_primary() && !ui.create.is_primary());
        super::native_model_review::capture(&ui.page, "remote-join");
        ui.join_code.clear();
        assert!(ui.copy.is_primary() && !ui.join.is_primary());
        assert!(ui.code_status.get_label().starts_with("有效至 "));
        ui.expire_code(expiry);
        assert!(ui.create.is_primary() && !ui.copy.is_primary());
        ui.controls();
        assert!(!ui.copy.is_enabled() && ui.code.get_value().is_empty());
        assert_eq!(ui.create.get_label(), "重新获取");
        ui.show_code("示例二", expiry + 1000);
        ui.controls();
        assert!(ui.copy.is_enabled());
        assert_eq!(ui.code.get_value(), "示例二");
        assert_eq!(ui.create.get_label(), "获取本机连接码");
        ui.join_code.set_value("另一台电脑的草稿");
        ui.state.borrow_mut()["pendingPairings"] =
            json!([{"requestId":"example", "expiresAt":expiry + 1000}]);
        ui.render();
        assert!(!ui.copy.is_enabled() && ui.code.get_value().is_empty());
        assert_eq!(ui.join_code.get_value(), "另一台电脑的草稿");
        assert!(ui.join.is_primary() && !ui.create.is_primary());
        frame.destroy();
    })
    .unwrap();
}

#[cfg(all(test, windows))]
#[test]
fn pairing_tabs_preserve_draft_and_offer_review_without_auto_approval() {
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().build();
        let host = Panel::builder(&frame).build();
        let shell = Shell::new(&host, &frame);
        let text = GuiText::new(super::text::GuiLocale::ZhCn);
        let ui = RemotePage::new(&frame, &shell, ApiClient::new(String::new(), text), text);
        ui.loaded.set(true);
        let arrivals = |ids: &[&str]| {
            *ui.state.borrow_mut() = json!({"runtimeReady":true,"enabled":true,"pendingPairings":ids.iter().map(|id| json!({"deviceName":id,"requestId":id})).collect::<Vec<_>>()});
            ui.render();
        };
        arrivals(&[]);
        assert!(!ui.request_card.is_shown());
        ui.join_code.change_value("草稿");
        arrivals(&["device-b"]);
        assert_eq!(ui.selected_tab.get(), 0);
        assert!(ui.review_request.is_shown());
        ui.select_tab(1);
        assert!(!ui.review_request.is_shown());
        assert_eq!(ui.join_code.get_value(), "草稿");
        assert!(ui.request_card.is_shown() && ui.approve.is_enabled());
        assert!(!ui.approve.is_primary() && !ui.reject.is_primary());
        assert_eq!(selected(ui.requests), Some(0));
        arrivals(&["device-b", "device-a"]);
        assert_eq!(selected(ui.requests), Some(1));
        assert_eq!(ui.request_rows.borrow().len(), 2);
        assert!(!ui.job.is_running());
        arrivals(&[]);
        arrivals(&["device-b", "device-c"]);
        assert!(selected(ui.requests).is_none() && !ui.approve.is_enabled());
        ui.select_tab(2);
        ui.device_name.set_value(" 桌面 ");
        assert!(ui.save.is_primary());
        let reply = json!({"deviceName":"桌面","relayUrl":"示例默认节点"});
        ui.settings_saved(&reply, " 桌面 ", "");
        ui.controls();
        assert_eq!(ui.device_name.get_value(), "桌面");
        assert!(!ui.save.is_primary());
        ui.relay.set_value("提交期间的新输入");
        ui.settings_saved(&reply, "桌面", "");
        ui.controls();
        assert!(ui.save.is_primary());
        assert_eq!(ui.relay.get_value(), "提交期间的新输入");
        ui.relay.set_value("示例默认节点");
        assert!(!ui.save.is_primary());
        frame.destroy();
    }).unwrap();
}
fn label(parent: &impl WxWidget, text: &str, role: theme::TextRole) -> StaticText {
    let label = StaticText::builder(parent).with_label(text).build();
    label.set_foreground_color(if matches!(role, theme::TextRole::Caption) {
        theme::theme().ink_secondary
    } else {
        theme::theme().ink_primary
    });
    label.set_font(&theme::font(role));
    label
}
fn button(parent: &impl WxWidget, text: &str, kind: ButtonKind) -> Button {
    Button::builder(parent)
        .with_label(text)
        .with_kind(kind)
        .build()
}
fn table(parent: &impl WxWidget, columns: &[(&str, i32)], height: i32) -> ListCtrl {
    let list = ListCtrl::builder(parent)
        .with_style(listctrl_report_style())
        .with_size(Size::new(-1, parent.from_dip(height)))
        .build();
    for (index, (name, width)) in columns.iter().enumerate() {
        list.insert_column(
            index as i64,
            name,
            ListColumnFormat::Left,
            parent.from_dip(*width),
        );
    }
    apply_listctrl_theme(&list);
    list
}
