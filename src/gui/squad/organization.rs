//! Account-scoped organization workbench; all writes retain server permissions.
use super::super::{
    controls::{Button, ButtonKind},
    squad_dialog::SquadDialog,
};
use super::*;
use crate::gui::controls::TextCtrl;

use super::super::squad_view::organization_data::{self as org_data, Section, sections};
mod assignment;
type OrgSlot = Arc<Mutex<Option<(u64, Result<Value, String>)>>>;

// These complete workbench views supply their own heading, scroll area and footer.
fn workspace_dialog(frame: &Frame, title: &str, preferred: Size) -> Dialog {
    let size = super::super::ai_gw_channel_dialog_size(frame, preferred);
    let dialog = Dialog::builder(frame, title)
        .with_size(size.width, size.height)
        .with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
        .build();
    super::super::motion::install_dialog(dialog);
    dialog.set_background_color(theme::theme().bg_app);
    dialog.set_foreground_color(theme::theme().ink_primary);
    dialog.set_font(&theme::font(theme::TextRole::Body));
    dialog_job::track_dialog(dialog);
    dialog
}

#[derive(Clone)]
struct Workspace {
    frame: Frame,
    dialog: Dialog,
    api: ApiClient,
    unit: Value,
    expected_account: Value,
    menu: String,
    sections: Vec<Section>,
    selection: Rc<Cell<usize>>,
    table: ListCtrl,
    rows: Rc<RefCell<Vec<Value>>>,
    data: Rc<RefCell<Value>>,
    status: StaticText,
    serial: Rc<Cell<u64>>,
    slot: OrgSlot,
    add: Button,
    edit: Button,
    remove: Button,
    more: Button,
    search: TextCtrl,
    page: Rc<Cell<usize>>,
    next: Button,
    previous: Button,
    batch: Button,
    view: super::super::squad_view::organization::Organization,
    money: crate::desktop::squad_money::Money,
    ready: Rc<Cell<bool>>,
    restore: Rc<Cell<Option<(u64, u64)>>>,
    loading: LoadingIndicator,
}
fn build(
    frame: &Frame,
    api: ApiClient,
    menu: &str,
    unit: &Value,
    money: crate::desktop::squad_money::Money,
    expected_account: Value,
) -> Option<Workspace> {
    let title = format!("{} · 组织工作台", unit["name"].as_str().unwrap_or("组织"));
    let dialog = workspace_dialog(frame, &title, Size::new(1120, 740));
    let entries = sections(menu);
    if entries.is_empty() {
        dialog_job::finish_dialog(dialog);
        dialog.destroy();
        return None;
    }
    let view = super::super::squad_view::organization::Organization::new(
        &dialog,
        unit["name"].as_str().unwrap_or("组织"),
        entries
            .iter()
            .map(|s| (s.name.into(), s.path.into()))
            .collect(),
    );
    let (table, status, add, edit, remove, more, batch, search, next, previous, details, reload) = (
        view.table,
        view.status,
        view.add,
        view.edit,
        view.remove,
        view.more,
        view.batch,
        view.search,
        view.next,
        view.previous,
        view.details,
        view.reload,
    );
    view.close.on_click(move |_| dialog.end_modal(ID_CANCEL));
    let outer = BoxSizer::builder(Orientation::Vertical).build();
    outer.add(
        &view.panel,
        1,
        SizerFlag::Expand | SizerFlag::All,
        dialog.from_dip(theme::PAGE_GUTTER),
    );
    dialog.set_sizer(outer, false);
    let ui = Workspace {
        frame: *frame,
        dialog,
        api,
        unit: unit.clone(),
        expected_account,
        menu: menu.into(),
        sections: entries,
        selection: Default::default(),
        table,
        rows: Default::default(),
        data: Default::default(),
        status,
        serial: Default::default(),
        slot: Default::default(),
        add,
        edit,
        remove,
        more,
        search,
        page: Default::default(),
        next,
        previous,
        batch,
        view: view.clone(),
        money,
        ready: Default::default(),
        restore: Default::default(),
        loading: LoadingIndicator::new(&view.panel, status),
    };
    let u = ui.clone();
    view.on_select(move |index| u.select_section(index));
    let u = ui.clone();
    table.on_size(move |e| {
        u.view.fit_columns();
        e.skip(true);
    });
    let u = ui.clone();
    table.on_item_selected(move |_| {
        if u.ready.get() {
            u.enable_actions();
        }
    });
    let u = ui.clone();
    table.on_item_deselected(move |_| {
        if u.ready.get() {
            u.enable_actions();
        }
    });
    for (action, b) in [
        ("add", add),
        ("edit", edit),
        ("edit", view.edit_department),
        ("remove", remove),
        ("more", more),
    ] {
        let u = ui.clone();
        b.on_click(move |_| {
            if !u.ready.get() || !b.is_shown() || !b.is_enabled() {
                return;
            }
            if action == "add" && matches!(u.section().path, "memberships" | "department-admins") {
                if assignment::show(&u) {
                    u.reload(false);
                }
                return;
            }
            if action == "edit"
                && matches!(u.section().path, "memberships" | "member-limit-details")
            {
                u.details();
                return;
            }
            u.action(action);
            if action != "remove" && u.ready.get() {
                u.reload(false);
            }
        });
    }
    let u = ui.clone();
    batch.on_click(move |_| u.batch_menu());
    let u = ui.clone();
    details.on_click(move |_| {
        u.details();
    });
    let u = ui.clone();
    table.on_item_activated(move |_| {
        u.details();
    });
    let u = ui.clone();
    reload.on_click(move |_| u.reload(true));
    let u = ui.clone();
    view.filter_bar.on_apply(move || {
        u.page.set(0);
        u.load();
    });
    let u = ui.clone();
    next.on_click(move |_| {
        u.page.set(u.page.get() + 1);
        u.load();
    });
    let u = ui.clone();
    previous.on_click(move |_| {
        u.page.set(u.page.get().saturating_sub(1));
        u.load();
    });
    Some(ui)
}
pub(super) fn show(
    frame: &Frame,
    api: ApiClient,
    menu: &str,
    unit: &Value,
    money: crate::desktop::squad_money::Money,
    expected_account: Value,
) {
    let Some(ui) = build(frame, api, menu, unit, money, expected_account) else {
        return;
    };
    let dialog = ui.dialog;
    let u = ui.clone();
    dialog.on_idle(move |event| {
        event.skip(true);
        let result = u.slot.lock().ok().and_then(|mut s| s.take());
        if let Some((serial, result)) = result {
            if serial == u.serial.get() {
                match result {
                    Ok(data) => u.render(data),
                    Err(error) => u.read_failed(&error),
                }
            }
        }
    });
    ui.load();
    dialog.centre();
    dialog.show_modal();
    dialog_job::finish_dialog(dialog);
    dialog.destroy();
}
fn row_identity(path: &str, row: &Value) -> Option<(u64, u64)> {
    let id = |key: &str| row[key].as_u64().filter(|id| *id > 0);
    match path {
        "memberships" | "departments" | "usage/details" => Some((id("id")?, 0)),
        "department-admins" => Some((id("user_id")?, id("department_id")?)),
        "member-limit-details" | "usage/members" => Some((id("user_id")?, 0)),
        _ => None,
    }
}

#[cfg(all(test, windows))]
#[test]
fn hidden_organization_actions_and_refresh_follow_current_identities() {
    use crate::gui::{
        native_model_review::capture,
        text::{GuiLocale, GuiText},
        visual,
    };
    wxdragon::app::render_offscreen(|| {
        theme::init(theme::ThemeMode::Light);
        let frame = Frame::builder().with_title("hidden organization").build();
        frame.set_client_size(visual::dip_size(&frame,1140,770));
        let ui = build(
            &frame, ApiClient::new(String::new(), GuiText::new(GuiLocale::ZhCn)),
            "organization-admin",&json!({"name":"示例组织","id":1,"can_manage":true}),Default::default(),
            json!({"userId":7,"generation":"fixture-session"}),
        ).unwrap();
        let render = |index, data| {
            ui.selection.set(index);
            ui.prepare_load(false);
            ui.render(data);
        };
        let select = |index| ui.table.set_item_state(index,ListItemState::Selected,ListItemState::Selected);
        let a = json!({"id":1,"username":"小林","user_email":"a@example.invalid","department_name":"设计","status":"active"});
        let b = json!({"id":2,"username":"小林","user_email":"b@example.invalid","department_name":"产品","status":"active"});
        ui.prepare_load(false);
        assert!(ui.table.is_shown() && !ui.table.is_enabled());
        assert_eq!(ui.table.get_column_count(), 4);
        assert!(ui.add.is_shown() && !ui.add.is_enabled());
        ui.page.set(2);
        ui.search.change_value("小林");
        let serial = ui.serial.get();
        ui.select_section(0);
        assert_eq!(ui.serial.get(), serial);
        assert_eq!(ui.page.get(), 2);
        let request = ui.list_request(false).unwrap();
        assert_eq!(request["expected_account"], json!({"userId":7,"generation":"fixture-session"}));
        assert_eq!(request["query"], json!([["page","3"],["page_size","50"],["search","小林"]]));
        assert!(request.get("force_refresh").is_none());
        assert_eq!(ui.list_request(true).unwrap()["force_refresh"],true);
        ui.read_failed("示例读取失败");
        assert!(!ui.table.is_shown() && ui.view.summary.panel.is_shown());
        assert!(ui.view.reload.is_enabled() && !ui.add.is_enabled());
        ui.view.filter_bar.clear_search();
        for width in [760, 1080] {
            ui.dialog.set_client_size(visual::dip_size(&ui.dialog,width,660));
            ui.dialog.layout();
            ui.page.set(0);
            render(0, json!({"items":[a,b]}));
            assert!(ui.add.is_enabled() && ui.batch.is_shown() && !ui.view.heading.is_shown());
            assert!(!ui.remove.is_shown() && !ui.view.details.is_shown());
            select(1);
            assert!(ui.remove.is_shown() && ui.remove.is_enabled());
            let serial = ui.serial.get();
            ui.select_section(0);
            assert_eq!(ui.serial.get(), serial);
            assert_eq!(ui.selected().unwrap()["id"], 2);
            ui.prepare_load(true);
            assert!(!ui.ready.get() && !ui.remove.is_enabled() && ui.table.is_shown());
            assert_eq!(ui.selected().unwrap()["id"],2);
            ui.render(json!({"items":[b,a]}));
            assert_eq!(ui.selected().unwrap()["id"],2);
            assert!(ui.view.selected_object.get_label().contains("b@example.invalid"));
            capture(&ui.view.panel,&format!("org-members-{width}"));
            ui.prepare_load(true);
            ui.render(json!({"items":[a]}));
            assert!(!ui.remove.is_shown() && !ui.view.details.is_enabled());
            render(0, json!({"items":[]}));
            assert!(!ui.table.is_shown() && ui.view.summary.panel.is_shown() && ui.selected().is_none());

            ui.selection.set(1);
            ui.prepare_load(false);
            assert_eq!(ui.add.get_label(),"新建部门");
            assert!(ui.add.is_shown() && !ui.add.is_enabled());
            assert!(ui.table.is_shown() && ui.table.get_item_count() == 0 && ui.selected().is_none());
            capture(&ui.view.panel,&format!("org-departments-loading-{width}"));
            ui.render(json!([{"id":3,"name":"产品","code":"PD","month_usage":10}]));
            assert!(ui.add.is_primary() && !ui.view.edit_department.is_primary());
            select(0);
            assert!(ui.view.edit_department.is_shown() && ui.batch.is_shown());
            assert!(!ui.add.is_primary() && ui.view.edit_department.is_primary());
            ui.prepare_load(true);
            assert!(!ui.add.is_primary() && !ui.view.edit_department.is_primary());
            ui.render(json!([{"id":4,"name":"产品"}]));
            assert!(ui.add.is_primary() && !ui.view.edit_department.is_primary());
            render(1,json!([{"name":"缺少标识"}]));
            select(0);
            assert!(ui.add.is_primary() && !ui.view.edit_department.is_enabled());
            render(2,json!([{"department_id":3,"department_name":"产品","user_id":2,"email":"b@example.invalid","username":"小林"}]));
            select(0);
            assert_eq!(ui.remove.get_label(),"撤销管理员");
            assert!(!ui.batch.is_shown() && !ui.view.edit_department.is_shown());
            render(4,json!([{"user_id":3,"username":"示例成员","email":"member.with.long.name@example.invalid","daily_limit":0,"weekly_limit":100,"monthly_limit":1000}]));
            assert!(ui.table.get_column_width(0)>ui.table.get_column_width(2));
            capture(&ui.view.panel,&format!("org-limits-{width}"));
            ui.selection.set(5);
            ui.prepare_load(false);
            let summary = ui.view.summary.panel;
            let metric = |name| summary.find_window_by_name(name).unwrap();
            let y = |name| metric(name).client_to_screen(Point::new(0,0)).y;
            assert!(summary.is_shown() && !ui.table.is_shown());
            assert_eq!(metric("累计扣费").get_label().as_deref(),Some("—"));
            ui.render(json!({"total_cost":20,"total_tokens":54000,"total_requests":200}));
            ui.prepare_load(true);
            assert!(!ui.ready.get() && summary.is_shown());
            assert_eq!(metric("累计扣费").get_label().as_deref(),Some("¥20.00"));
            ui.render(json!({"total_cost":20,"total_tokens":54000,"total_requests":200}));
            assert_eq!(metric("累计扣费").get_label().as_deref(), Some("¥20.00"));
            assert_eq!(metric("累计用量").get_label().as_deref(), Some("54.0K"));
            assert_eq!(y("累计扣费"), y("累计用量"));
            assert!(ui.view.filters.client_to_screen(Point::new(0,0)).y < y("累计扣费"));
            capture(&ui.view.panel,&format!("org-summary-{width}"));
            if width == 1080 {
                ui.dialog.set_client_size(visual::dip_size(&ui.dialog,540,680));
                ui.dialog.layout();
                assert!(y("累计扣费") < y("累计用量"));
                capture(&ui.view.panel,"org-summary-compact");
                ui.dialog.set_client_size(visual::dip_size(&ui.dialog,width,660));
                ui.dialog.layout();
                assert_eq!(y("累计扣费"), y("累计用量"));
            }
            render(5,json!({"summary":{"total_actual_cost":0,"total_requests":0}}));
            assert_eq!(metric("累计扣费").get_label().as_deref(),Some("¥0.00"));
            assert_eq!(metric("累计用量").get_label().as_deref(),Some("—"));
            render(6,json!({"items":[{"username":"小林","departments":[{"name":"设计"},"产品"],"total_cost":0,"total_tokens":253}],"total":1}));
            assert_eq!(ui.table.get_item_text(0,1),"设计、产品");
            assert_eq!(ui.table.get_item_text(0,2),"¥0.00");
            assert_eq!(ui.status.get_label(),"第 1 页 · 共 1 条");
            capture(&ui.view.panel,&format!("org-usage-{width}"));
            ui.page.set(1);
            render(7,json!({"items":[{"id":5,"created_at":"2026-12-01 08:30:00","user_email":"b@example.invalid","model":"示例模型","actual_cost":0.25}]}));
            assert_eq!(ui.status.get_label(),"第 2 页");
            assert!(ui.previous.is_enabled() && !ui.next.is_enabled());
            select(0);
            assert!(ui.view.details.is_shown() && ui.view.details.is_enabled());
            capture(&ui.view.panel,&format!("org-detail-{width}"));
            ui.page.set(0);
            render(8,json!({"lines":[{"department_name":"产品设计与运营部","starts_at":"2026-11-01","ends_at":"2026-11-30","closed":true,"due_cents":123456789,"paid_cents":0,"outstanding_cents":123456789}]}));
            assert_eq!(ui.table.get_item_text(0,3),"¥1234567.89");
            capture(&ui.view.panel,&format!("org-settlement-{width}"));
        }
        dialog_job::finish_dialog(ui.dialog);
        ui.dialog.destroy();
        assignment::review_form(&frame);
        super::super::squad_view::member::review_edits(&frame);
        frame.destroy();
    }).unwrap();
}
impl Workspace {
    fn select_section(&self, index: usize) {
        if self.selection.get() == index {
            return;
        }
        self.view.filter_bar.clear_search();
        self.selection.set(index);
        self.page.set(0);
        self.load();
    }
    fn section(&self) -> Section {
        self.sections[self.selection.get()]
    }
    fn prefix(&self) -> String {
        format!("/organization-admin/business-units/{}", self.unit["id"])
    }
    fn path(&self) -> String {
        format!("{}/{}", self.prefix(), self.section().path)
    }
    fn selected(&self) -> Option<Value> {
        let i = self
            .table
            .get_next_item(-1, ListNextItemFlag::All, ListItemState::Selected);
        if i < 0 {
            None
        } else {
            self.rows.borrow().get(i as usize).cloned()
        }
    }
    fn prepare_load(&self, refresh: bool) {
        let keep = refresh && !self.data.borrow().is_null();
        self.ready.set(false);
        self.serial.set(self.serial.get() + 1);
        self.loading.finish();
        self.view.reload.enable(false);
        self.add.set_primary(false);
        self.view.edit_department.set_primary(false);
        for button in [
            self.add,
            self.edit,
            self.remove,
            self.more,
            self.batch,
            self.view.details,
            self.view.edit_department,
            self.previous,
            self.next,
        ] {
            button.enable(false);
            if !keep {
                button.hide();
            }
        }
        if keep {
            self.restore.set(
                self.selected()
                    .and_then(|row| row_identity(self.section().path, &row)),
            );
            self.table.enable(false);
        } else {
            let section = self.section();
            self.restore.set(None);
            self.rows.borrow_mut().clear();
            self.data.replace(Value::Null);
            self.view.panel.freeze();
            self.table.enable(false);
            self.view.select(self.selection.get());
            self.show_actions(&Value::Null);
            self.view
                .set_metrics(&org_data::metrics(section.path, &Value::Null));
            let summary = section.path == "usage/summary";
            self.table.show(!summary);
            self.view.summary.panel.show(summary);
            if summary {
                self.table.delete_all_items();
                self.view.summary.render_usage(&Value::Null, self.money);
            } else {
                self.view.populate(section.columns, &[], self.money);
            }
            self.view.selected_object.set_label("");
            self.view.selected_object.set_tooltip("");
            self.view.details.set_tooltip("");
            self.status.set_label("");
        }
        self.loading.start("正在读取…");
        self.view.panel.layout();
        if !keep {
            self.view.fit_columns();
            self.view.panel.thaw();
        }
    }
    fn read_failed(&self, error: &str) {
        self.loading.finish();
        self.view.reload.enable(true);
        let reason = super::super::squad_browser::friendly_error(error);
        // A table of headers is a placeholder, not a previous successful result.
        if !self.data.borrow().is_null() {
            self.table.enable(true);
            crate::gui::feedback::error(
                &self.dialog,
                &format!("{}未刷新：{reason}", self.section().name),
            );
        } else {
            self.table.hide();
            self.view.set_metrics(&[]);
            self.view.summary.panel.show(true);
            self.view
                .summary
                .render(self.section().name, &json!({"message":reason}), self.money);
            self.view.panel.layout();
        }
    }
    fn load(&self) {
        self.prepare_load(false);
        self.request_list(false);
    }
    fn reload(&self, manual: bool) {
        self.prepare_load(true);
        self.request_list(manual);
    }
    fn list_request(&self, manual: bool) -> Result<Value, &'static str> {
        let (start, end) = if self.section().path.starts_with("usage/") {
            self.view.filter_bar.applied_dates()
        } else {
            Default::default()
        };
        super::super::squad_view::filters::validate(&start, &end)?;
        let search = if self.search.is_shown() {
            self.search.get_value()
        } else {
            String::new()
        };
        let mut query = vec![
            ("page", (self.page.get() + 1).to_string()),
            ("page_size", org_data::PAGE_SIZE.to_string()),
            ("search", search),
        ];
        for (key, value, suffix) in [
            ("start_time", start, "T00:00:00+08:00"),
            ("end_time", end, "T23:59:59+08:00"),
        ] {
            if !value.trim().is_empty() {
                query.push((key, format!("{}{suffix}", value.trim())));
            }
        }
        let mut request = json!({
            "method":"GET", "path":self.path(), "query":query, "expected_account":self.expected_account,
        });
        if manual {
            request["force_refresh"] = true.into();
        }
        Ok(request)
    }
    fn request_list(&self, manual: bool) {
        let request = match self.list_request(manual) {
            Ok(request) => request,
            Err(error) => return self.read_failed(error),
        };
        let (api, slot, serial) = (self.api.clone(), self.slot.clone(), self.serial.get());
        std::thread::spawn(move || {
            let result = api.desktop_post("/api/desktop/squad/request", &request);
            if let Ok(mut slot) = slot.lock() {
                if slot.as_ref().is_none_or(|(old, _)| *old <= serial) {
                    *slot = Some((serial, result));
                }
            }
            wxdragon::wake_up_idle();
        });
    }
    fn show_actions(&self, data: &Value) {
        let section = self.section();
        let manage = self.menu == "organization-admin" && self.unit["can_manage"] == true;
        let members = self.menu == "organization-admin"
            && (manage || self.unit["can_manage_members"] == true);
        self.add.show(
            members && section.path == "memberships"
                || manage && matches!(section.path, "departments" | "department-admins"),
        );
        self.edit.show(
            manage && section.path == "allocation-policy"
                || section.path == "settlement/prepayment" && data["can_adjust"] == true
                || manage && section.path == "settlement" && section.rows == "policies",
        );
        self.more.show(
            section.path == "settlement/prepayment"
                || section.path == "settlement" && section.rows == "lines",
        );
        self.batch.show(
            members && section.path == "memberships"
                || manage && section.path == "member-limit-details"
                || manage && section.path == "departments",
        );
        self.add.set_label(if section.path == "memberships" {
            "添加成员"
        } else if section.path == "departments" {
            "新建部门"
        } else {
            "添加管理员"
        });
        self.batch.set_label("更多…");
        self.batch.set_tooltip(if section.path == "departments" {
            "调整部门排序"
        } else {
            "批量设置成员"
        });
        self.edit.set_label(if section.path == "allocation-policy" {
            "设置分配"
        } else if section.path == "settlement" {
            "编辑清账规则"
        } else {
            "编辑"
        });
        self.more
            .set_label(if section.path == "settlement/prepayment" {
                "充值"
            } else {
                "账单与清账"
            });
    }
    fn render(&self, data: Value) {
        self.loading.finish();
        self.view.reload.enable(true);
        self.table.enable(true);
        let section = self.section();
        let payload = if section.rows.is_empty() {
            &data
        } else {
            &data[section.rows]
        };
        let is_list = payload.is_array() || payload["items"].is_array();
        let rows = if section.path == "allocation-policy" {
            org_data::allocation_rows(&data)
        } else {
            payload
                .as_array()
                .or_else(|| payload["items"].as_array())
                .cloned()
                .unwrap_or_default()
        };
        self.view
            .set_metrics(&org_data::metrics(section.path, &data));
        self.table.show(is_list && !rows.is_empty());
        self.view.summary.panel.show(!is_list || rows.is_empty());
        if !is_list && section.path == "usage/summary" {
            self.view.summary.render_usage(payload, self.money);
        } else if !is_list {
            self.view.summary.render(section.name, payload, self.money);
        } else if rows.is_empty() {
            let message = if section.path == "allocation-policy" && data["configured"] != true {
                "请先在主站配置组织额度，再分配成员额度"
            } else {
                "暂无记录"
            };
            self.view
                .summary
                .render(section.name, &json!({"message":message}), self.money);
        }
        if is_list && !rows.is_empty() {
            self.view.populate(section.columns, &rows, self.money);
        } else {
            self.table.delete_all_items();
        }
        self.show_actions(&data);
        let (label, previous, next) = org_data::page_info(&data, self.page.get(), rows.len());
        let paginated = is_list && (previous || next);
        self.previous.enable(previous);
        self.next.enable(next);
        self.previous.show(paginated);
        self.next.show(paginated);
        self.status
            .set_foreground_color(theme::theme().ink_secondary);
        self.status.set_label(
            if is_list && (paginated || section.path.starts_with("usage/")) {
                &label
            } else {
                ""
            },
        );
        let restore = self.restore.take().and_then(|key| {
            rows.iter()
                .position(|row| row_identity(section.path, row) == Some(key))
        });
        self.rows.replace(rows);
        self.data.replace(data);
        if let Some(index) = restore {
            self.table.set_item_state(
                index as i64,
                ListItemState::Selected,
                ListItemState::Selected,
            );
            self.table.ensure_visible(index as i64);
        }
        self.ready.set(true);
        self.enable_actions();
        self.dialog.layout();
        self.view.fit_columns();
    }
    fn enable_actions(&self) {
        let section = self.section();
        let row = self.selected();
        let selected = row.is_some();
        let ready = self.ready.get();
        let manage = self.menu == "organization-admin" && self.unit["can_manage"] == true;
        let edit_department = manage
            && section.path == "departments"
            && row
                .as_ref()
                .and_then(|r| row_identity(section.path, r))
                .is_some();
        self.add
            .set_primary(ready && self.add.is_shown() && !edit_department);
        self.view
            .edit_department
            .set_primary(ready && edit_department);
        self.add.enable(ready);
        self.batch.enable(ready);
        self.remove.show(
            selected
                && (manage && section.path == "department-admins"
                    || section.path == "memberships"
                        && self.menu == "organization-admin"
                        && (manage || self.unit["can_manage_members"] == true)),
        );
        self.remove
            .set_label(if section.path == "department-admins" {
                "撤销管理员"
            } else {
                "移除成员"
            });
        self.remove.enable(ready && selected);
        self.view
            .edit_department
            .show(manage && selected && section.path == "departments");
        self.view.edit_department.enable(ready && edit_department);
        self.edit.enable(
            ready && (!(section.path == "settlement" && section.rows == "policies") || selected),
        );
        self.more.enable(ready && selected);
        self.view.details.show(selected && self.table.is_shown());
        self.view.details.set_label(
            if matches!(section.path, "memberships" | "member-limit-details") {
                "查看成员"
            } else {
                "查看详情"
            },
        );
        self.view.details.enable(ready && selected);
        let (title, description) = if let Some(row) = row {
            let title = match section.path {
                "memberships" | "department-admins" | "member-limit-details" => {
                    assignment::member_label(&row)
                }
                "departments" => org_data::cell("name", &row, self.money),
                "usage/members" => org_data::cell("username", &row, self.money),
                "usage/details" => org_data::cell("user_email", &row, self.money),
                _ => String::new(),
            };
            let values = section
                .columns
                .iter()
                .map(|key| {
                    format!(
                        "{}：{}",
                        org_data::column_label(key),
                        org_data::cell(key, &row, self.money)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            (title, values)
        } else {
            Default::default()
        };
        self.view.selected_object.set_label(&title);
        self.view.selected_object.set_tooltip(&description);
        self.view.details.set_tooltip(&description);
        self.view.panel.layout();
    }
    fn batch_menu(&self) {
        if !self.ready.get() || !self.batch.is_shown() || !self.batch.is_enabled() {
            return;
        }
        let departments = self.section().path == "departments";
        let actions: &'static [&str] = if departments {
            &["调整部门排序"]
        } else if self.unit["can_manage"] == true {
            &[
                "批量加入部门",
                "批量设置限额",
                "批量重置用量",
                "批量调整余额",
                "批量菜单权限",
            ]
        } else {
            &["批量加入部门", "批量调整余额", "批量菜单权限"]
        };
        const FIRST: i32 = 15_740;
        let mut menu = Menu::builder().build();
        for (i, label) in actions.iter().enumerate() {
            menu.append(FIRST + i as i32, label, "", ItemKind::Normal);
        }
        let ui = self.clone();
        let serial = ui.serial.get();
        menu.on_selected(move |event| {
            if !ui.ready.get() || ui.serial.get() != serial {
                return;
            }
            let Some(&action) = actions.get((event.get_id() - FIRST) as usize) else {
                return;
            };
            if departments {
                let rows = ui.rows.borrow().clone();
                if reorder_departments(&ui.frame, ui.api.clone(), &ui.prefix(), &rows) {
                    ui.reload(false);
                }
            } else {
                batch_members(&ui, action);
            }
        });
        let anchor = self
            .batch
            .client_to_screen(Point::new(0, self.batch.get_size().height));
        self.batch.popup_menu(&mut menu, Some(anchor));
    }
    fn details(&self) {
        if !self.ready.get() {
            return;
        }
        let Some(mut row) = self.selected() else {
            return;
        };
        if matches!(self.section().path, "memberships" | "member-limit-details") {
            if member(
                &self.frame,
                self.api.clone(),
                &self.prefix(),
                &row,
                self.unit["can_manage"] == true,
                self.unit["can_manage"] == true || self.unit["can_manage_members"] == true,
            ) {
                self.reload(false);
            }
        } else {
            if self.section().path == "usage/members" && row.is_object() {
                let departments = org_data::cell("departments", &row, self.money);
                if departments != "—" {
                    row["department_name"] = departments.into();
                }
            }
            forms::inspect_money(&self.frame, self.section().name, &row, self.money);
        }
    }
    fn action_request(
        &self,
        title: &str,
        body: Value,
        finished: impl FnOnce(&Self, Value) + 'static,
    ) {
        let ui = self.clone();
        let serial = self.serial.get();
        self.ready.set(false);
        self.enable_actions();
        if !dialog_job::run_async(
            &self.frame,
            self.api.clone(),
            title,
            "/api/desktop/squad/request",
            body,
            move |value| {
                if ui.serial.get() != serial {
                    return;
                }
                ui.ready.set(true);
                ui.enable_actions();
                if let Some(value) = value {
                    finished(&ui, value);
                }
                if ui.ready.get() {
                    ui.reload(false);
                }
            },
        ) {
            self.ready.set(true);
            self.enable_actions();
        }
    }
    fn save(&self, title: &str, method: &str, path: &str, fields: Value) {
        if fields.get("recipient_user_ids").is_some() {
            let (title, method, path) = (title.to_owned(), method.to_owned(), path.to_owned());
            self.action_request(
                "读取接收成员",
                json!({"method":"GET","path":format!("{}/memberships", self.prefix())}),
                move |ui, members| {
                    ui.save_loaded(&title, &method, &path, fields, Some(members));
                },
            );
        } else {
            self.save_loaded(title, method, path, fields, None);
        }
    }
    fn save_loaded(
        &self,
        title: &str,
        method: &str,
        path: &str,
        fields: Value,
        members: Option<Value>,
    ) {
        let mut options = enum_options();
        if let Some(members) = members {
            let mut choices = Vec::new();
            for row in members
                .as_array()
                .or_else(|| members["items"].as_array())
                .into_iter()
                .flatten()
            {
                let id = &row["user_id"];
                if id.is_number() && !choices.iter().any(|(_, v)| v == id) {
                    choices.push((
                        format!(
                            "{} · {}",
                            row["user_email"]
                                .as_str()
                                .or_else(|| row["email"].as_str())
                                .unwrap_or("成员"),
                            row["username"].as_str().unwrap_or("")
                        ),
                        id.clone(),
                    ));
                }
            }
            options.insert("recipient_user_ids".into(), choices);
        }
        if path.ends_with("/settlement/policy") {
            options.insert(
                "period_type".into(),
                vec![
                    ("每周".into(), "weekly".into()),
                    ("每月".into(), "monthly".into()),
                ],
            );
        }
        forms::edit_money(
            &self.frame,
            self.api.clone(),
            title,
            method,
            path,
            fields,
            options,
            self.money,
        );
    }
    fn send(&self, title: &str, method: &str, path: &str, body: Value) {
        self.action_request(
            title,
            json!({"method":method,"path":path,"body":body}),
            |_, _| {},
        );
    }
    fn action(&self, action: &str) {
        let section = self.section();
        let row = self.selected().unwrap_or(Value::Null);
        let prefix = self.prefix();
        let data = self.data.borrow().clone();
        let path = self.path();
        match (section.path, action) {
            ("departments", "add") => {
                self.save(
                    "添加部门",
                    "POST",
                    &path,
                    json!({"name":"","code":"","description":"","sort_order":0}),
                );
            }
            ("departments", "edit") if !row.is_null() => {
                self.save(
                    "编辑部门",
                    "PUT",
                    &format!("{path}/{}", row["id"]),
                    pick(
                        &row,
                        &["name", "code", "description", "sort_order", "status"],
                    ),
                );
            }
            ("memberships" | "department-admins", "remove") if !row.is_null() => {
                if let Some((title, message, action, suffix)) =
                    assignment::removal(section.path, &row)
                {
                    if crate::gui::feedback::confirm_removal(
                        &self.dialog,
                        &title,
                        &message,
                        action,
                        "取消",
                    ) {
                        self.send(action, "DELETE", &format!("{path}/{suffix}"), Value::Null);
                    }
                } else {
                    crate::gui::feedback::error(&self.dialog, "所选身份不完整，请刷新后重新选择。");
                }
            }
            ("allocation-policy", "edit") => {
                edit_allocation(&self.frame, self.api.clone(), &path, &data);
            }
            ("settlement", "edit") => {
                self.save("结算规则","PUT",&format!("{prefix}/settlement/policy"),json!({"period_type":row["period_type"].as_str().unwrap_or("monthly"),"boundary_day":row["boundary_day"].as_i64().unwrap_or(1),"timezone":row["timezone"].as_str().unwrap_or("Asia/Shanghai"),"grace_days":row["grace_days"].as_i64().unwrap_or(7),"enforcement_enabled":row["enforcement_enabled"].as_bool().unwrap_or(false)}));
            }
            ("settlement", "more") if !row.is_null() && section.rows == "lines" => {
                statement(self, &row)
            }
            ("settlement/prepayment", "edit") if !row.is_null() && data["can_adjust"] == true => {
                self.save("调整组织财务","POST",&format!("{path}/adjust"),json!({"kind":"balance","department_id":row["department_id"],"amount_cents":0,"reason":"","request_key":uuid::Uuid::new_v4().to_string()}));
            }
            ("settlement/prepayment", "more") if !row.is_null() => {
                payment::with_base(
                    &self.frame,
                    self.api.clone(),
                    json!({"order_type":"organization_prepayment","business_unit_id":self.unit["id"],"department_id":row["department_id"]}),
                );
            }
            _ => {}
        }
    }
}
pub(super) fn pick(data: &Value, keys: &[&str]) -> Value {
    keys.iter()
        .filter_map(|k| data.get(*k).map(|v| ((*k).into(), v.clone())))
        .collect::<serde_json::Map<String, Value>>()
        .into()
}
fn statement(ui: &Workspace, row: &Value) {
    let frame = &ui.frame;
    let api = ui.api.clone();
    let unit = &ui.unit;
    let Some(id) = row["statement_id"].as_u64() else {
        return;
    };
    let prefix = format!(
        "/organization-admin/business-units/{}/settlement",
        unit["id"]
    );
    let options = [
        json!({"name":"账单明细","id":0}),
        json!({"name":"下载账单 PDF","id":1}),
        json!({"name":"支付未结算金额","id":2}),
        json!({"name":"使用组织预存余额抵扣","id":3}),
        json!({"name":"发票与交付文件","id":4}),
    ];
    let Some(action) = choose(frame, "所选账单", &options, "name") else {
        return;
    };
    match action["id"].as_u64() {
        Some(0) => {
            ui.action_request(
                "账单明细",
                json!({"method":"GET","path":format!("{prefix}/statements/{id}")}),
                |ui, value| {
                    forms::inspect(&ui.frame, "账单明细", &value);
                },
            );
        }
        Some(1) => finance::download(
            frame,
            api,
            &format!("{prefix}/statements/{id}/pdf"),
            &format!("周期账单-{id}.pdf"),
        ),
        Some(2) => {
            if row["outstanding_cents"].as_i64().unwrap_or(0) > 0 {
                payment::with_base(
                    frame,
                    api,
                    json!({"order_type":"organization_settlement","business_unit_id":unit["id"],"department_id":row["department_id"],"settlement_items":[{"statement_id":id,"department_id":row["department_id"],"amount_cents":row["outstanding_cents"]}],"amount":row["outstanding_cents"].as_f64().unwrap_or(0.)/100.}),
                );
            }
        }
        Some(3) => {
            let row = row.clone();
            ui.action_request("读取预存余额", json!({"method":"GET","path":format!("{prefix}/prepayment")}), move |ui, wallets| {
            let frame = &ui.frame;
            let rows = wallets["wallets"].as_array().cloned().unwrap_or_default();
            let Some(wallet) = choose(frame, "选择抵扣资金的部门", &rows, "department_name")
            else {
                return;
            };
            let amount = row["outstanding_cents"]
                .as_i64()
                .unwrap_or(0)
                .min(wallet["available_cents"].as_i64().unwrap_or(0));
            if amount <= 0 {
                super::super::show_info(frame, "此账单没有待结算金额，或所选部门预存余额不足");
                return;
            }
            let body = json!({"source_department_id":wallet["department_id"],"items":[{"statement_id":id,"department_id":row["department_id"],"amount_cents":amount}],"request_key":uuid::Uuid::new_v4().to_string()});
            if super::super::external_import::confirm(
                frame,
                &format!(
                    "使用 {} 的预存余额抵扣 {:.2} 元？",
                    wallet["department_name"].as_str().unwrap_or("所选部门"),
                    amount as f64 / 100.
                ),
            ) {
                ui.send("预存抵扣", "POST", &format!("{prefix}/prepayment/repay"), body);
            }
            });
        }
        Some(4) => finance::invoices(
            frame,
            api,
            json!({"business_unit_id":unit["id"],"department_id":row["department_id"]}),
        ),
        _ => {}
    }
}
fn edit_allocation(frame: &Frame, api: ApiClient, path: &str, data: &Value) {
    let dialog = workspace_dialog(frame, "成员额度分配", Size::new(840, 700));
    let view = super::super::squad_view::allocation::Allocation::new(&dialog, data);
    let col = BoxSizer::builder(Orientation::Vertical).build();
    col.add(
        &view.panel,
        1,
        SizerFlag::Expand | SizerFlag::All,
        dialog.from_dip(theme::PAGE_GUTTER),
    );
    dialog.set_sizer(col, false);
    view.back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    let (v, path) = (view.clone(), path.to_string());
    let job = dialog_job::bind(dialog, view.save, view.status, api, move || {
        Ok((
            "/api/desktop/squad/request".into(),
            json!({"method":"PUT","path":path,"body":v.body()?}),
        ))
    });
    dialog.centre();
    dialog.show_modal();
    drop(job);
    dialog_job::finish_dialog(dialog);
    dialog.destroy();
}
pub(super) fn enum_options() -> std::collections::BTreeMap<String, Vec<(String, Value)>> {
    [
        ("status", vec![("启用", "active"), ("停用", "disabled")]),
        (
            "allocation_mode",
            vec![
                ("不预分配", "none"),
                ("按比例分配", "custom"),
                ("平均分配", "equal"),
            ],
        ),
        (
            "group_by",
            vec![
                ("不分组", "none"),
                ("按天", "day"),
                ("按周", "week"),
                ("按月", "month"),
                ("按模型", "model"),
            ],
        ),
        (
            "budget_mode",
            vec![("组织共享", "business_unit"), ("按部门", "department")],
        ),
        (
            "effective_mode",
            vec![
                ("下期生效", "next"),
                ("本期生效", "current"),
                ("取消待生效调整", "cancel"),
            ],
        ),
        (
            "period_type",
            vec![("按周", "week"), ("按月", "month"), ("累计", "total")],
        ),
        (
            "frequency",
            vec![("每天", "daily"), ("每周", "weekly"), ("每月", "monthly")],
        ),
        ("operation", vec![("增加", "add"), ("扣减", "subtract")]),
        (
            "kind",
            vec![("预存余额", "balance"), ("开票额度", "invoice_quota")],
        ),
    ]
    .into_iter()
    .map(|(k, rows)| {
        (
            k.into(),
            rows.into_iter()
                .map(|(a, b)| (a.into(), b.into()))
                .collect(),
        )
    })
    .collect()
}
pub(super) fn choose(frame: &Frame, title: &str, rows: &[Value], name: &str) -> Option<Value> {
    if rows.is_empty() {
        super::super::show_info(frame, "没有可选条目");
        return None;
    }
    let labels = rows
        .iter()
        .map(|v| v[name].as_str().unwrap_or("条目").to_string())
        .collect::<Vec<_>>();
    forms::select(frame, title, labels, false)
        .first()
        .and_then(|i| rows.get(*i))
        .cloned()
}

fn member(
    frame: &Frame,
    api: ApiClient,
    prefix: &str,
    row: &Value,
    manage: bool,
    editable: bool,
) -> bool {
    if row["user_id"].as_u64().is_none_or(|n| n == 0) {
        super::super::show_error(frame, "成员身份不完整，请重新读取");
        return false;
    }
    let dialog = workspace_dialog(frame, "成员详情", Size::new(820, 660));
    let view = super::super::squad_view::member::Member::new(&dialog, row, manage, editable);
    let col = BoxSizer::builder(Orientation::Vertical).build();
    col.add(
        &view.panel,
        1,
        SizerFlag::Expand | SizerFlag::All,
        dialog.from_dip(theme::PAGE_GUTTER),
    );
    dialog.set_sizer(col, false);
    view.back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    dialog.centre();
    if !editable {
        dialog.show_modal();
        dialog_job::finish_dialog(dialog);
        dialog.destroy();
        return false;
    }
    let base = format!("{prefix}/members/{}", row["user_id"]);
    let (v, a, f, b, r) = (view.clone(), api.clone(), *frame, base.clone(), row.clone());
    let load: Rc<dyn Fn(usize, bool)> = Rc::new(move |index, force| {
        if v.has(index) && !force {
            if v.current() != index {
                v.select(index);
                v.status.set_label("");
            }
            return;
        }
        let Some(&(suffix, _)) = v.sections.get(index) else {
            return;
        };
        let path = format!("{b}/{suffix}");
        let populated = v.clone();
        let loaded_path = path.clone();
        let populate = move |data: Value| {
            let v = populated;
            let path = loaded_path;
            let mut options = enum_options();
            let fields = match suffix {
                "profile" => json!({"username":data["username"]}),
                "balance" => json!({"balance":data["balance"]}),
                "limits" => {
                    let mut fields = pick(
                        &data,
                        &[
                            "daily_enabled",
                            "daily_limit",
                            "weekly_enabled",
                            "weekly_limit",
                            "monthly_enabled",
                            "monthly_limit",
                            "gradient",
                        ],
                    );
                    if !data["updated_at"].is_null() {
                        fields["expected_updated_at"] = data["updated_at"].clone();
                    }
                    fields
                }
                "menu-access" => pick(
                    &data,
                    &[
                        "can_view_structure",
                        "can_view_billing",
                        "can_view_accounts",
                    ],
                ),
                _ => {
                    options.insert(
                        "membership_id".into(),
                        data["memberships"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|m| {
                                (
                                    m["department_name"].as_str().unwrap_or("组织部门").into(),
                                    m["id"].clone(),
                                )
                            })
                            .collect(),
                    );
                    json!({"membership_id":data["active_department_membership_id"],"locked":data["control_mode"] == "admin_locked","reason":data["lock_reason"].as_str().unwrap_or("")})
                }
            };
            v.populate(index, &path, &fields, &options);
            v.status.set_label(if suffix == "balance" {
                "金额单位：人民币"
            } else {
                ""
            });
        };
        if suffix == "profile" {
            populate(r.clone());
        } else {
            v.set_loading(true);
            let loaded = v.clone();
            if !query_async(&f, a.clone(), "读取成员资料", &path, move |data| {
                loaded.set_loading(false);
                if let Some(data) = data {
                    populate(data);
                } else {
                    loaded
                        .status
                        .set_label("未能读取成员资料，可重新选择后重试");
                }
            }) {
                v.set_loading(false);
            }
        }
    });
    let l = load.clone();
    view.on_select(move |i| l(i, false));
    let changed = Rc::new(Cell::new(false));
    let committed = changed.clone();
    let (v, b) = (view.clone(), base.clone());
    let (saved, refresh) = (view.clone(), load.clone());
    let job = dialog_job::bind_open(
        dialog,
        view.save,
        view.status,
        api.clone(),
        move || {
            let suffix = v.sections[v.current()].0;
            Ok((
                "/api/desktop/squad/request".into(),
                json!({"method":if suffix == "profile" {"PATCH"} else {"PUT"},"path":format!("{b}/{suffix}"),"body":v.body()?}),
            ))
        },
        move |_| {
            committed.set(true);
            saved.mark_saved();
            if saved.sections[saved.current()].0 != "profile" {
                refresh(saved.current(), true);
            }
            saved.status.set_label("已保存");
            saved.status.set_foreground_color(theme::theme().ok);
        },
    );
    for (button, suffix, method, message) in [
        (
            view.reset,
            "limits/reset",
            "POST",
            "重置此成员本期已用额度？",
        ),
        (
            view.unlock,
            "billing-context-lock",
            "DELETE",
            "解除管理员设置的扣费身份锁定？",
        ),
    ] {
        let changed = changed.clone();
        let (f, a, b, l, v) = (
            *frame,
            api.clone(),
            base.clone(),
            load.clone(),
            view.clone(),
        );
        button.on_click(move |_| {
            let confirmed = if suffix == "limits/reset" {
                super::super::feedback::confirm_removal(
                    &f,
                    "重置本期用量",
                    message,
                    "重置用量",
                    "取消",
                )
            } else {
                super::super::external_import::confirm(&f, message)
            };
            if confirmed {
                let committed = changed.clone();
                let loaded = l.clone();
                let selected = v.clone();
                v.set_loading(true);
                v.status.set_label("正在更新成员资料…");
                if !dialog_job::run_async(
                    &f,
                    a.clone(),
                    "更新成员资料",
                    "/api/desktop/squad/request",
                    json!({"method":method,"path":format!("{b}/{suffix}"),"body":{}}),
                    move |result| {
                        selected.set_loading(false);
                        selected.status.set_label("");
                        if result.is_some() {
                            committed.set(true);
                            loaded(selected.current(), true);
                        }
                    },
                ) {
                    v.set_loading(false);
                    v.status.set_label("");
                }
            }
        });
    }
    load(0, false);
    dialog.show_modal();
    drop(job);
    dialog_job::finish_dialog(dialog);
    dialog.destroy();
    changed.get()
}

fn reorder_departments(frame: &Frame, api: ApiClient, prefix: &str, rows: &[Value]) -> bool {
    if rows.len() < 2 {
        super::super::show_info(frame, "至少需要两个部门才能调整排序");
        return false;
    }
    let items = Rc::new(RefCell::new(rows.to_vec()));
    let chrome = SquadDialog::new(
        frame,
        "部门排序",
        "选择部门，调整顺序后保存。",
        Size::new(580, 500),
    );
    let dialog = chrome.dialog;
    let (card, column) = chrome.section("部门顺序");
    let list = ListBox::builder(&card)
        .with_choices(
            rows.iter()
                .map(|r| r["name"].as_str().unwrap_or("部门").into())
                .collect(),
        )
        .build();
    list.set_background_color(theme::theme().bg_card);
    list.set_foreground_color(theme::theme().ink_primary);
    list.set_font(&theme::font(theme::TextRole::Body));
    list.set_min_size(Size::new(0, list.from_dip(200)));
    list.set_selection(0, true);
    column.add(&list, 1, SizerFlag::Expand, 0);
    let controls = BoxSizer::builder(Orientation::Horizontal).build();
    let save = Button::builder(&dialog).with_label("保存排序").build();
    let [up, down] = ["上移", "下移"].map(|label| {
        let button = Button::builder(&card).with_label(label).build();
        controls.add(&button, 0, SizerFlag::Right, card.from_dip(8));
        button
    });
    let original = rows.iter().map(|r| r["id"].clone()).collect::<Vec<_>>();
    let entries = items.clone();
    let update = Rc::new(move || {
        let rows = entries.borrow();
        let selected = list.get_selection().map(|index| index as usize);
        up.enable(selected.is_some_and(|index| index > 0));
        down.enable(selected.is_some_and(|index| index + 1 < rows.len()));
        save.set_primary(rows.iter().map(|r| &r["id"]).ne(original.iter()));
    });
    update();
    let changed = update.clone();
    list.on_selection_changed(move |_| changed());
    for (button, delta) in [(up, -1isize), (down, 1)] {
        let items = items.clone();
        let update = update.clone();
        button.on_click(move |_| {
            let Some(index) = list.get_selection().map(|n| n as usize) else {
                return;
            };
            let target = index as isize + delta;
            let mut rows = items.borrow_mut();
            if target < 0 || target >= rows.len() as isize {
                return;
            }
            rows.swap(index, target as usize);
            drop(rows);
            list.clear();
            for row in items.borrow().iter() {
                list.append(row["name"].as_str().unwrap_or("部门"));
            }
            list.set_selection(target as u32, true);
            update();
        });
    }
    column.add_sizer(
        &controls,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        card.from_dip(12),
    );
    let back = Button::builder(&dialog)
        .with_label("返回")
        .with_kind(ButtonKind::Ghost)
        .build();
    back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    chrome
        .actions
        .add(&back, 0, SizerFlag::Right, dialog.from_dip(8));
    chrome.actions.add(&save, 0, SizerFlag::default(), 0);
    let status = chrome.status;
    let path = format!("{prefix}/departments/reorder");
    let job = dialog_job::bind(dialog, save, status, api, move || {
        Ok((
            "/api/desktop/squad/request".into(),
            json!({"method":"PUT","path":path,"body":{"ordered_ids":items.borrow().iter().map(|r|r["id"].clone()).collect::<Vec<_>>()}}),
        ))
    });
    chrome.finish();
    let saved = dialog.show_modal() == ID_OK;
    drop(job);
    dialog_job::finish_dialog(dialog);
    dialog.destroy();
    saved
}
fn batch_members(ui: &Workspace, action: &'static str) {
    let frame = &ui.frame;
    let prefix = ui.prefix();
    let request = if action == "批量加入部门" {
        let term = forms::prompt(frame, "查找要加入的成员", "query", "");
        let Some(term) = term else {
            return;
        };
        json!({"method":"GET","path":format!("{prefix}/member-candidates"),"query":[["query",term],["limit","500"]]})
    } else {
        json!({"method":"GET","path":format!("{prefix}/memberships")})
    };
    ui.action_request("读取成员", request, move |ui, data| {
        let mut rows = Vec::new();
        for row in data
            .as_array()
            .or_else(|| data["items"].as_array())
            .into_iter()
            .flatten()
        {
            if !rows.iter().any(|r: &Value| r["user_id"] == row["user_id"]) {
                rows.push(row.clone());
            }
        }
        batch_members_loaded(ui, action, rows);
    });
}
fn batch_members_loaded(ui: &Workspace, action: &str, rows: Vec<Value>) {
    let frame = &ui.frame;
    let api = ui.api.clone();
    let prefix = ui.prefix();
    let money = ui.money;
    if rows.is_empty() {
        super::super::show_info(frame, "没有可选成员");
        return;
    }
    let labels = rows
        .iter()
        .map(|r| {
            format!(
                "{} · {}",
                r["user_email"]
                    .as_str()
                    .or_else(|| r["email"].as_str())
                    .unwrap_or("成员"),
                r["username"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>();
    let ids = forms::select(frame, action, labels, true)
        .into_iter()
        .filter_map(|i| rows.get(i).map(|r| r["user_id"].clone()))
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return;
    }
    if action == "批量加入部门" {
        ui.action_request("读取部门", json!({"method":"GET","path":format!("{prefix}/departments")}), move |ui, data| {
        let rows = data.as_array().or_else(|| data["items"].as_array()).cloned().unwrap_or_default();
        let Some(department) = choose(&ui.frame, "选择部门", &rows, "name").map(|row| row["id"].clone()) else { return };
        let body = json!({"items":ids.iter().map(|id|json!({"user_id":id,"department_id":department})).collect::<Vec<_>>()});
        if super::super::external_import::confirm(
            &ui.frame,
            &format!("将 {} 位成员加入所选部门？", ids.len()),
        ) {
            ui.action_request("批量加入部门", json!({"method":"POST","path":format!("{prefix}/memberships/batch"),"body":body}), |ui, result| {
                forms::inspect(&ui.frame, "批量加入结果", &result);
            });
        }
        });
        return;
    }
    if action == "批量重置用量" {
        if super::super::feedback::confirm_removal(
            frame,
            action,
            &format!("重置所选 {} 位成员本期已用额度？", ids.len()),
            "批量重置",
            "取消",
        ) {
            ui.send(
                action,
                "POST",
                &format!("{prefix}/members/limits/reset-batch"),
                json!({"user_ids":ids}),
            );
        }
        return;
    }
    let (suffix, method, mut body) = match action {
        "批量设置限额" => (
            "limits/batch",
            "PUT",
            json!({"daily_enabled":false,"daily_limit":0.0,"weekly_enabled":false,"weekly_limit":0.0,"monthly_enabled":false,"monthly_limit":0.0}),
        ),
        "批量调整余额" => (
            "balance/adjust-batch",
            "POST",
            json!({"operation":"add","amount":0.0}),
        ),
        _ => (
            "menu-access/batch",
            "PUT",
            json!({"can_view_structure":false,"can_view_billing":false,"can_view_accounts":false}),
        ),
    };
    body["user_ids"] = ids.clone().into();
    let f = *frame;
    let title = action.to_string();
    forms::edit_checked_money(
        frame,
        api,
        action,
        method,
        &format!("{prefix}/members/{suffix}"),
        body,
        enum_options(),
        money,
        move |_| {
            if super::super::external_import::confirm(
                &f,
                &format!("{}将应用到所选 {} 位成员，确认保存？", title, ids.len()),
            ) {
                Ok(())
            } else {
                Err("尚未提交，可继续编辑".into())
            }
        },
    );
}
