//! The production account workspace, shared with hidden native layout review.
//! No network, session storage or synthetic fallback data lives in this module.
use super::{
    controls::{Button, ButtonKind, TextCtrl},
    squad_browser::friendly_error,
    theme,
    visual::{self, Canvas, Icon},
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wxdragon::prelude::*;
use wxdragon::widgets::SimpleBook;
#[path = "squad_view/allocation.rs"]
pub(super) mod allocation;
#[path = "squad_view/calendar.rs"]
mod calendar;
#[path = "squad/dashboard.rs"]
mod dashboard;
#[path = "squad_view/data.rs"]
mod data;
#[path = "squad_view/detail.rs"]
pub(super) mod detail;
#[path = "squad_view/filters.rs"]
pub(super) mod filters;
#[path = "squad_view/member.rs"]
pub(super) mod member;
#[path = "squad_view/navigation.rs"]
mod navigation;
#[path = "squad_view/organization.rs"]
pub(super) mod organization;
#[path = "squad_view/organization_data.rs"]
pub(super) mod organization_data;
#[path = "squad_view/purchase.rs"]
mod purchase;
#[path = "squad_view/selection.rs"]
pub(super) mod selection;
#[path = "squad_view/summary.rs"]
mod summary;

// Keep page identities aligned when account features are added or removed.
#[repr(usize)]
enum BodyPage {
    Purchase,
    Dashboard,
    Summary,
    Table,
}

pub(super) fn organization_denied(state: &Value) -> bool {
    state["organizationUnknown"] != true
        && state["organization"]["can_manage_organization"] == false
        && state["organization"]["can_manage_department"] == false
}

#[derive(Clone)]
pub(super) struct Billing {
    panel: Panel,
    identity: StaticText,
    pub order: Button,
    pub invoice: Button,
    fallback: Button,
    confirmed: Rc<Cell<Option<bool>>>,
    locked: Rc<Cell<bool>>,
}
impl Billing {
    fn new(parent: &Panel) -> Self {
        use super::setting_groups::{divider, entry};

        let panel = Panel::builder(parent).build();
        super::controls::paint_surface_with_border(panel, 16, || Some(theme::theme().divider));
        let col = BoxSizer::builder(Orientation::Vertical).build();
        let body = BoxSizer::builder(Orientation::Vertical).build();
        col.add_sizer(
            &body,
            1,
            SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right,
            panel.from_dip(18),
        );
        let top = entry(&panel, &body, 46);
        let current = super::squad_dialog::field_label(&panel, "当前扣费身份");
        top.add(
            &current,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            panel.from_dip(12),
        );
        let identity = StaticText::builder(&panel)
            .with_style(StaticTextStyle::EllipsizeEnd | StaticTextStyle::AlignRight)
            .build();
        identity.set_font(&theme::font(theme::TextRole::Title));
        identity.set_foreground_color(theme::theme().ink_primary);
        identity.set_min_size(Size::new(0, -1));
        top.add(&identity, 1, SizerFlag::AlignCenterVertical, 0);
        divider(&panel, &body);
        let condition = "组织额度不足时使用个人余额";
        let row = entry(&panel, &body, 46);
        let label = super::squad_dialog::field_label(&panel, condition);
        row.add(&label, 1, SizerFlag::AlignCenterVertical, 0);
        let note = super::squad_dialog::note(&panel, "立即保存");
        row.add(
            &note,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            panel.from_dip(9),
        );
        let fallback = Button::switch(&panel, condition, "", Size::new(46, 34));
        fallback.enable(false);
        fallback.set_tooltip("适用于当前账户，修改后立即保存，不受下方选中行影响");
        row.add(&fallback, 0, SizerFlag::AlignCenterVertical, 0);
        divider(&panel, &body);
        let actions = entry(&panel, &body, 46);
        let label = super::squad_dialog::field_label(&panel, "账户操作");
        actions.add(&label, 1, SizerFlag::AlignCenterVertical, 0);
        let order = Button::builder(&panel)
            .with_label("资金顺序")
            .with_kind(ButtonKind::Ghost)
            .build();
        let invoice = Button::builder(&panel)
            .with_label("发票与文件")
            .with_kind(ButtonKind::Ghost)
            .build();
        invoice.set_tooltip("选中扣费身份时查看对应组织与部门的发票，未选中时查看个人发票");
        for b in [order, invoice] {
            actions.add(
                &b,
                0,
                SizerFlag::AlignCenterVertical | SizerFlag::Left,
                panel.from_dip(6),
            );
        }
        panel.set_sizer(col, false);
        panel.hide();
        Self {
            panel,
            identity,
            order,
            invoice,
            fallback,
            confirmed: Default::default(),
            locked: Default::default(),
        }
    }
    fn render(&self, state: &Value, data: &Value) {
        self.locked.set(
            data["control_mode"] == "admin_locked"
                || state["organization"]["control_mode"] == "admin_locked",
        );
        let identity = data["memberships"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["is_active_billing"] == true)
            .map(|row| {
                ["business_unit_name", "department_name"]
                    .iter()
                    .filter_map(|name| row[*name].as_str())
                    .filter(|s| !s.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join(" / ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "未指定".into());
        self.identity.set_label(&identity);
        self.identity.set_tooltip(&identity);
        let current = data["allow_personal_balance_fallback"]
            .as_bool()
            .or_else(|| state["organization"]["allow_personal_balance_fallback"].as_bool());
        self.confirmed.set(current);
        self.fallback.set_selected(current.unwrap_or(false));
    }
    pub fn locked(&self) -> bool {
        self.locked.get()
    }
    pub fn can_switch(&self, row: &Value) -> bool {
        !self.locked()
            && row["is_active_billing"] != true
            && row["id"].as_u64().is_some_and(|id| id > 0)
    }
    pub fn revert(&self) {
        self.fallback
            .set_selected(self.confirmed.get().unwrap_or(false));
    }
}

// Keep captions and filters coupled to the displayed rows, not to an in-flight request.
#[derive(Default)]
struct DisplayedPage {
    index: usize,
    caption: String,
    dates: Option<(String, String)>,
    key_preview: bool,
}

#[derive(Clone)]
pub(super) struct Workspace {
    pub page: Panel,
    navigation: navigation::Navigation,
    pub table: ListCtrl,
    pub heading: StaticText,
    pub network_dot: StaticText,
    pub status: StaticText,
    pub website: Button,
    pub refresh: Button,
    pub logout: Button,
    pub primary: Button,
    pub edit: Button,
    pub remove: Button,
    pub extra: Button,
    pub invoice: Button,
    pub previous: Button,
    pub next: Button,
    pub start: filters::DateField,
    pub end: filters::DateField,
    pub apply: Button,
    pub filters: Panel,
    pub filter_bar: filters::Filters,
    pub fallback: Button,
    pub billing: Billing,
    pub summary_action: Button,
    pub purchase: purchase::Purchase,
    dashboard: dashboard::Dashboard,
    summary: summary::Summary,
    toolbar: Panel,
    identity_list: StaticText,
    footer: Panel,
    body: SimpleBook,
    key: Rc<RefCell<String>>,
    rows: Rc<RefCell<Vec<Value>>>,
    available: Rc<Cell<bool>>,
    writing: Rc<Cell<bool>>,
    has_pending: Rc<Cell<bool>>,
    account: Rc<RefCell<Option<(i64, String)>>>,
    displayed: Rc<RefCell<DisplayedPage>>,
}
impl Workspace {
    pub fn on_select(&self, f: impl Fn(String) + 'static) {
        self.navigation.on_select(f);
    }
    pub fn new(parent: &dyn WxWidget) -> Self {
        let t = theme::theme();
        let page = Panel::builder(parent).build();
        page.set_background_color(t.bg_app);
        let col = BoxSizer::builder(Orientation::Vertical).build();
        let navigation = navigation::Navigation::new(&page);
        col.add(
            &navigation.page,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(12),
        );
        let header = BoxSizer::builder(Orientation::Horizontal).build();
        let heading = StaticText::builder(&page).with_label("我的账户").build();
        heading.set_font(&theme::font(theme::TextRole::Title));
        heading.set_foreground_color(t.ink_primary);
        header.add(&heading, 1, SizerFlag::AlignCenterVertical, 0);
        let network_dot = super::squad_browser::network_dot(&page);
        header.add(&network_dot, 0, SizerFlag::AlignCenterVertical, 0);
        let website = Button::builder(&page)
            .with_label("回到主站")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(100, 32))
            .build();
        let refresh = Button::builder(&page)
            .with_icon(Icon::Refresh)
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(32, 32))
            .build();
        refresh.set_tooltip("重新读取当前页面");
        for b in [website, refresh] {
            header.add(&b, 0, SizerFlag::Left, page.from_dip(4));
        }
        col.add_sizer(
            &header,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(12),
        );
        let billing = Billing::new(&page);
        col.add(
            &billing.panel,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(12),
        );
        let toolbar = Panel::builder(&page).build();
        toolbar.set_background_color(t.bg_app);
        let actions = WrapSizer::builder(Orientation::Horizontal)
            .with_flags(WrapSizerFlag::RemoveLeadingSpaces)
            .build();
        let identity_list = super::squad_dialog::field_label(&toolbar, "身份列表");
        identity_list.set_font(&theme::font(theme::TextRole::Title));
        identity_list.hide();
        actions.add(
            &identity_list,
            1,
            SizerFlag::AlignCenterVertical | SizerFlag::Right | SizerFlag::Bottom,
            page.from_dip(6),
        );
        let primary = Button::builder(&toolbar)
            .with_label("新建密钥")
            .with_kind(ButtonKind::Primary)
            .with_icon(Icon::Plus)
            .with_size(Size::new(116, 32))
            .build();
        let edit = Button::builder(&toolbar)
            .with_label("编辑")
            .with_size(Size::new(92, 32))
            .build();
        let remove = Button::builder(&toolbar)
            .with_label("删除")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(92, 32))
            .build();
        let extra = Button::builder(&toolbar)
            .with_label("导入 Hub")
            .with_size(Size::new(116, 32))
            .build();
        let invoice = Button::builder(&toolbar)
            .with_label("发票与文件")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(116, 32))
            .build();
        for b in [primary, extra, edit, remove, invoice] {
            actions.add(
                &b,
                0,
                SizerFlag::Right | SizerFlag::Bottom,
                page.from_dip(6),
            );
        }
        toolbar.set_sizer(actions, false);
        col.add(
            &toolbar,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(8),
        );
        let filter_bar = filters::Filters::for_usage(&page);
        let (filters, apply) = (filter_bar.panel, filter_bar.apply);
        filter_bar.mode(None, false);
        col.add(
            &filters,
            0,
            SizerFlag::Expand | SizerFlag::Bottom,
            page.from_dip(10),
        );
        // A single expanding body prevents an inactive page's native minimum
        // size from reserving most of the list page's vertical space.
        let body = SimpleBook::builder(&page).build();
        body.set_min_size(Size::new(0, 0));
        let dashboard = dashboard::Dashboard::new(&body);
        let summary = summary::Summary::new(&body);
        let purchase = purchase::Purchase::new(&body);
        let table = ListCtrl::builder(&body)
            .with_style(
                ListCtrlStyle::Report | ListCtrlStyle::SingleSel | ListCtrlStyle::BorderNone,
            )
            .build();
        table.set_min_size(visual::dip_size(&table, 120, 90));
        table.set_background_color(t.bg_card);
        table.set_foreground_color(t.ink_primary);
        table.set_font(&theme::font(theme::TextRole::Body));
        body.add_page(&purchase.panel, "充值", false, None);
        body.add_page(&dashboard.panel, "账户", false, None);
        body.add_page(&summary.panel, "详情", false, None);
        body.add_page(&table, "记录", false, None);
        body.change_selection(BodyPage::Summary as usize);
        col.add(&body, 1, SizerFlag::Expand, 0);
        let footer = Panel::builder(&page).build();
        footer.set_background_color(t.bg_app);
        let bottom = BoxSizer::builder(Orientation::Horizontal).build();
        let status = StaticText::builder(&footer).build();
        status.set_foreground_color(t.ink_secondary);
        bottom.add(
            &status,
            1,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            page.from_dip(8),
        );
        let previous = Button::builder(&footer)
            .with_icon(Icon::Back)
            .with_label("上一页")
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(92, 30))
            .build();
        let next = Button::builder(&footer)
            .with_label("下一页")
            .with_icon(Icon::Chevron)
            .with_kind(ButtonKind::Ghost)
            .with_size(Size::new(92, 30))
            .build();
        bottom.add(&previous, 0, SizerFlag::Right, page.from_dip(6));
        bottom.add(&next, 0, SizerFlag::default(), 0);
        footer.set_sizer(bottom, false);
        col.add(
            &footer,
            0,
            SizerFlag::Expand | SizerFlag::Top,
            page.from_dip(8),
        );
        page.set_sizer(col, false);
        let ui = Self {
            page,
            navigation,
            table,
            heading,
            network_dot,
            status,
            website,
            refresh,
            logout: summary.logout,
            summary_action: summary.action,
            primary,
            edit,
            remove,
            extra,
            invoice,
            previous,
            next,
            start: filter_bar.start,
            end: filter_bar.end,
            apply,
            filters,
            filter_bar,
            fallback: billing.fallback,
            billing,
            purchase,
            dashboard,
            summary,
            toolbar,
            identity_list,
            footer,
            body,
            key: Default::default(),
            rows: Default::default(),
            available: Default::default(),
            writing: Default::default(),
            has_pending: Default::default(),
            account: Default::default(),
            displayed: Default::default(),
        };
        let u = ui.clone();
        table.on_size(move |event| {
            u.fit_columns();
            event.skip(true);
        });
        let u = ui.clone();
        table.on_item_selected(move |_| u.enable_actions());
        let u = ui.clone();
        table.on_item_deselected(move |_| u.enable_actions());
        let u = ui.clone();
        page.on_size(move |event| {
            u.filter_bar.reflow(page.get_client_size().width);
            page.layout();
            event.skip(true);
        });
        for p in [toolbar, filters, footer, ui.dashboard.panel] {
            p.hide();
        }
        table.hide();
        ui.purchase.panel.hide();
        ui.summary
            .render("loading", &Value::Null, &Value::Null, Default::default());
        ui
    }
    pub fn selected(&self) -> Option<Value> {
        let i = self
            .table
            .get_next_item(-1, ListNextItemFlag::All, ListItemState::Selected);
        (i >= 0)
            .then(|| self.rows.borrow().get(i as usize).cloned())
            .flatten()
    }
    fn enable_actions(&self) {
        let ready = self.available.get() && !self.writing.get();
        let row = self.selected();
        let selected = row.is_some();
        let key = self.key.borrow();
        let editable = selected
            && (key.as_str() != "keys"
                || row
                    .as_ref()
                    .and_then(|r| r["id"].as_u64())
                    .is_some_and(|id| id > 0));
        let edit_key = key.as_str() == "keys" && editable;
        self.edit.set_primary(ready && edit_key);
        self.primary.set_primary(
            ready
                && match key.as_str() {
                    "keys" => !edit_key,
                    "organization" => row.as_ref().is_some_and(|r| self.billing.can_switch(r)),
                    _ => true,
                },
        );
        if key.as_str() == "keys" {
            let has_rows = !self.rows.borrow().is_empty();
            let visible = has_rows && selected;
            let relayout = self.edit.is_shown() != visible;
            self.edit.show(visible);
            self.remove.show(visible);
            self.extra.show(has_rows || self.has_pending.get());
            if relayout {
                self.toolbar.layout();
                self.page.layout();
            }
        }
        self.primary.enable(
            ready
                && (!matches!(
                    key.as_str(),
                    "organization" | "organization-admin" | "organization-usage"
                ) || selected),
        );
        self.edit.enable(ready && editable);
        self.remove.enable(ready && editable);
        self.fallback
            .enable(ready && self.billing.confirmed.get().is_some());
        self.billing.order.enable(ready);
        self.billing.invoice.enable(ready);
        self.extra
            .enable(ready && (key.as_str() != "keys" || selected || self.has_pending.get()));
        self.invoice.enable(ready && selected);
    }
    pub fn set_writing(&self, writing: bool) {
        self.writing.set(writing);
        self.enable_actions();
    }
    pub fn clear(&self) {
        self.available.set(false);
        self.account.borrow_mut().take();
        self.displayed.take();
        self.rows.borrow_mut().clear();
        self.table.delete_all_items();
        self.navigation.clear();
        self.dashboard.clear();
        self.purchase.clear();
        self.logout.hide();
        self.billing.panel.hide();
        self.refresh.show(true);
        self.summary
            .render("loading", &Value::Null, &Value::Null, Default::default());
        self.key.borrow_mut().clear();
        self.body.change_selection(BodyPage::Summary as usize);
    }
    pub fn loading(&self, key: &str, state: &Value) {
        self.show_page(key, state, &Value::Null, 0, true);
    }
    pub fn preview_account(&self, state: &Value, data: &Value) {
        self.show_page("account", state, data, 0, true);
    }
    pub fn retained_usage_page(&self) -> Option<usize> {
        let page = self.displayed.borrow();
        let dates = page.dates.as_ref()?;
        (self.table.is_shown() && *dates == self.filter_bar.applied_dates()).then_some(page.index)
    }
    pub fn error(&self, error: &str) {
        self.available.set(false);
        self.enable_actions();
        if self.dashboard.panel.is_shown() {
            self.dashboard.end_read();
        } else if self.summary.panel.is_shown() && !self.logout.is_shown() {
            self.summary
                .render("error", &Value::Null, &Value::Null, Default::default());
        }
        self.status.set_label(&friendly_error(error));
        self.status.set_foreground_color(theme::theme().error);
        self.status
            .wrap((self.page.get_client_size().width - self.page.from_dip(20)).max(120));
        self.previous.hide();
        self.next.hide();
        self.footer.show(true);
        self.page.layout();
    }
    pub fn notice(&self, notice: &str) {
        self.status.set_label(&friendly_error(notice));
        self.status
            .set_foreground_color(theme::theme().ink_secondary);
        self.status
            .wrap((self.page.get_client_size().width - self.page.from_dip(210)).max(120));
        self.footer.show(true);
        self.page.layout();
    }
    pub fn render(&self, key: &str, state: &Value, value: &Value, page_index: usize) {
        self.show_page(key, state, value, page_index, false);
    }
    fn show_page(&self, key: &str, state: &Value, value: &Value, page_index: usize, reading: bool) {
        let identity = state["user"]["id"]
            .as_i64()
            .zip(state["accountGeneration"].as_str().map(str::to_owned));
        let same_account =
            identity.is_some() && self.account.borrow().as_ref() == identity.as_ref();
        let same_page = same_account && self.key.borrow().as_str() == key;
        self.account.replace(identity);
        let was_populated = same_page && self.table.is_shown() && !self.rows.borrow().is_empty();
        let was_ready = self.available.replace(false);
        let preview = key == "keys" && value["usagePending"] == true;
        let menus = state["menus"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        self.navigation.render(menus, key);
        self.logout.enable(!reading && !self.writing.get());
        self.summary_action.enable(false);
        if reading && self.purchase.panel.is_shown() {
            self.purchase.set_ready(false);
        }
        if !same_page {
            self.dashboard.clear();
        }
        // Keep the last confirmed page number with its rows while a refresh
        // or a page change is still in flight. A new date range is a new list.
        let keep_rows =
            was_populated && (!data::date_filter(key) || self.retained_usage_page().is_some());
        let same_list = keep_rows && self.displayed.borrow().index == page_index;
        if preview && same_list && !self.displayed.borrow().key_preview {
            // A refresh must not blank already visible usage counters.
            self.displayed.borrow_mut().key_preview = true;
            self.enable_actions();
            return;
        }
        if reading
            && (keep_rows
                || same_page && was_ready && matches!(key, "profile" | "purchase" | "affiliate"))
        {
            let selected =
                self.table
                    .get_next_item(-1, ListNextItemFlag::All, ListItemState::Selected);
            if selected >= 0 {
                self.table.set_item_state(
                    selected.into(),
                    ListItemState::default(),
                    ListItemState::Selected,
                );
            }
            self.enable_actions();
            let displayed = self.displayed.borrow();
            self.status.set_label(&displayed.caption);
            self.status
                .set_foreground_color(theme::theme().ink_secondary);
            self.footer.show(!displayed.caption.is_empty());
            self.page.layout();
            return;
        }
        let selected_key = if same_list && self.displayed.borrow().key_preview && !reading {
            self.selected()
                .and_then(|row| row["id"].as_u64())
                .filter(|id| *id > 0)
        } else {
            None
        };
        self.key.replace(key.into());
        self.heading.set_label(if key == "profile" {
            "个人资料"
        } else {
            menus
                .iter()
                .find(|m| m["id"] == key)
                .and_then(|m| m["label"].as_str())
                .unwrap_or("我的账户")
        });
        self.has_pending
            .set(state["pending"].as_array().is_some_and(|p| !p.is_empty()));
        let failed = value["loadError"].is_string();
        let org_list = matches!(key, "organization-admin" | "organization-usage");
        let denied = org_list && organization_denied(state);
        if org_list {
            self.heading.set_label(if key == "organization-admin" {
                "组织管理"
            } else {
                "组织用量"
            });
        }
        let columns = data::columns(key);
        let rows = if columns.is_empty() || failed || denied {
            vec![]
        } else {
            data::rows(key, value)
        };
        let ready = !reading && !preview && !failed && !denied;
        let primary = match key {
            "keys" => Some("新建密钥"),
            "redeem" => Some("兑换"),
            "organization" => Some("选择身份"),
            "organization-admin" => Some("管理组织"),
            "organization-usage" => Some("查看用量"),
            "affiliate" => Some("转入余额"),
            key if key.starts_with("custom-") => Some("打开工具"),
            _ => None,
        };
        self.primary
            .show(primary.is_some() && (!org_list || !rows.is_empty()));
        if let Some(label) = primary {
            self.primary.set_label(label);
            self.primary.set_icon(if key == "keys" {
                Icon::Plus
            } else {
                Icon::None
            });
        }
        self.edit.show(key == "orders");
        self.edit.set_label(match key {
            "orders" => "核对付款",
            _ => "编辑",
        });
        self.remove.show(key == "orders");
        self.remove.set_label(if key == "orders" {
            "取消订单"
        } else {
            "删除"
        });
        self.extra
            .show(key == "orders" || key == "keys" && !rows.is_empty() || self.has_pending.get());
        self.extra.set_label(if self.has_pending.get() {
            "待确认操作"
        } else {
            match key {
                "keys" => "导入 Hub",
                "orders" => "退款申请",
                _ => "",
            }
        });
        self.extra.set_kind(ButtonKind::Secondary);
        self.invoice.show(key == "orders");
        self.identity_list
            .show(key == "organization" && !failed && !rows.is_empty());
        let show_billing = key == "organization" && !failed && !reading;
        self.billing.panel.show(show_billing);
        if key == "organization" {
            self.heading.set_label("账户扣费");
        }
        if show_billing {
            self.billing.render(state, value);
        }
        self.logout.hide();
        self.summary_action.hide();
        self.toolbar.show(
            [
                self.primary,
                self.extra,
                self.edit,
                self.remove,
                self.invoice,
            ]
            .iter()
            .any(|b| b.is_shown()),
        );
        self.filter_bar.mode(None, data::date_filter(key));
        self.filter_bar.reflow(self.page.get_client_size().width);
        // SimpleBook may resize the list as soon as it becomes visible.
        self.table.freeze();
        if same_page && self.table.get_column_count() == columns.len() as i32 {
            self.table.delete_all_items();
        } else {
            self.table.clear_all();
            for (i, (_, label, _)) in columns.iter().enumerate() {
                self.table
                    .insert_column(i as i64, label, ListColumnFormat::Left, 80);
            }
        }
        let money = crate::desktop::squad_money::Money::state(state);
        for (i, row) in rows.iter().enumerate() {
            for (j, (field, _, _)) in columns.iter().enumerate() {
                let text = data::cell_money(row, field, money);
                if j == 0 {
                    self.table.insert_item(i as i64, &text, None);
                } else {
                    self.table
                        .set_item_text_by_column(i as i64, j as i32, &text);
                }
            }
            if i % 2 == 1 {
                self.table
                    .set_item_background_colour(i as i64, &theme::theme().table_row_alt);
            }
        }
        let row_count = rows.len();
        let restore =
            selected_key.and_then(|id| rows.iter().position(|r| r["id"].as_u64() == Some(id)));
        self.rows.replace(rows);
        if let Some(index) = restore {
            self.table.set_item_state(
                index as i64,
                ListItemState::Selected,
                ListItemState::Selected,
            );
        }
        self.table.thaw();
        let table = !failed && !denied && !columns.is_empty() && (reading || row_count > 0);
        let account = !failed && key == "account";
        let purchase = !failed && !reading && key == "purchase";
        self.table.show(table);
        self.dashboard.panel.show(account);
        self.summary.panel.show(!account && !purchase && !table);
        self.purchase.panel.show(purchase);
        self.body.change_selection(
            (if purchase {
                BodyPage::Purchase
            } else if account {
                BodyPage::Dashboard
            } else if table {
                BodyPage::Table
            } else {
                BodyPage::Summary
            }) as usize,
        );
        if purchase {
            self.purchase.render(value, true);
        }
        if account {
            self.dashboard.render(state, value, reading);
        }
        let centered_error = failed && (org_list || key == "usage");
        self.refresh.show(!centered_error);
        if self.summary.panel.is_shown() {
            let summary_key = if reading {
                "loading".into()
            } else if centered_error {
                format!("{key}-error")
            } else if failed {
                "error".into()
            } else if denied {
                format!("{key}-denied")
            } else {
                key.to_string()
            };
            self.summary
                .render(&summary_key, &state["user"], value, money);
        }
        let total = value["total"]
            .as_u64()
            .or_else(|| value["pagination"]["total"].as_u64());
        let pages = !reading
            && !centered_error
            && data::paginated(key)
            && (page_index > 0
                || total.is_some_and(|n| n > 50)
                || total.is_none() && row_count == 50);
        self.previous.show(pages);
        self.next.show(pages);
        self.previous.enable(!failed && page_index > 0);
        self.next.enable(
            !failed
                && (total.is_some_and(|n| n > ((page_index + 1) * 50) as u64)
                    || total.is_none() && row_count == 50),
        );
        let page_label = if pages {
            format!(
                "第 {} 页{}",
                page_index + 1,
                total.map(|n| format!(" · 共 {n} 条")).unwrap_or_default()
            )
        } else {
            String::new()
        };
        self.displayed.replace(DisplayedPage {
            index: page_index,
            caption: page_label.clone(),
            dates: (table && row_count > 0 && data::date_filter(key))
                .then(|| self.filter_bar.applied_dates()),
            key_preview: preview,
        });
        let dashboard_error = value["dashboardError"].as_str();
        let notice = if reading || centered_error {
            String::new()
        } else if let Some(e) = value["loadError"].as_str().or(dashboard_error) {
            friendly_error(e)
        } else if state["organizationUnknown"] == true {
            "组织权限未读取完成，可点击右上角刷新重试".into()
        } else if let Some(error) = value["usageLoadError"].as_str() {
            error.into()
        } else {
            page_label
        };
        self.status.set_label(&notice);
        self.status
            .set_foreground_color(if failed || dashboard_error.is_some() {
                theme::theme().error
            } else {
                theme::theme().ink_secondary
            });
        self.status.wrap(
            (self.page.get_client_size().width - self.page.from_dip(if pages { 210 } else { 20 }))
                .max(120),
        );
        self.footer.show(!notice.is_empty() || pages);
        self.available.set(ready);
        self.enable_actions();
        self.page.layout();
        self.fit_columns();
        if key == "keys" && was_populated && row_count == 0 && ready && self.page.is_shown() {
            self.primary.set_focus();
        }
    }
    fn fit_columns(&self) {
        let columns = data::columns(&self.key.borrow());
        // A resize can arrive while the previous or a partially built schema is installed.
        if columns.is_empty() || self.table.get_column_count() != columns.len() as i32 {
            return;
        }
        let width = (self.table.get_client_size().width - 4).max(1);
        let weights = columns.iter().map(|c| c.2).sum::<i32>().max(1);
        let mut used = 0;
        for (i, (_, _, weight)) in columns.iter().enumerate() {
            let w = if i + 1 == columns.len() {
                width - used
            } else {
                width * weight / weights
            };
            self.table.set_column_width(i as i64, w.max(1));
            used += w;
        }
    }
}

pub(super) fn confirm_checkout(
    before: &Value,
    current: &Value,
    draft: &Value,
) -> Result<Value, String> {
    let key = draft["payment_type"].as_str().ok_or("请选择支付方式")?;
    let kind = draft["order_type"].as_str().ok_or("请选择充值或订阅")?;
    if current["methods"][key].is_null() {
        return Err("此支付方式已关闭，请刷新后重新选择".into());
    }
    let plan = current["plans"]
        .as_array()
        .and_then(|ps| ps.iter().find(|p| p["id"] == draft["plan_id"]));
    let body = purchase::checkout_body(
        current,
        key,
        &current["methods"][key],
        kind,
        &draft["amount"].to_string(),
        plan,
    )?;
    let value = body["amount"].as_f64().ok_or("金额无效")?;
    let old = crate::desktop::squad_quote::quote(
        before,
        &before["methods"][key],
        kind,
        draft["amount"].as_f64().ok_or("金额无效")?,
    )
    .map_err(|e| e.to_string())?;
    let new = crate::desktop::squad_quote::quote(current, &current["methods"][key], kind, value)
        .map_err(|e| e.to_string())?;
    if (old.total - new.total).abs() > 1e-6
        || old.currency != new.currency
        || old.credited != new.credited
    {
        return Err("站点价格或充值规则已更新，请刷新后核对金额再付款".into());
    }
    Ok(body)
}
pub(super) fn query(key: &str, page: usize, start: String, end: String) -> Vec<(String, String)> {
    let mut query = Vec::new();
    if data::paginated(key) {
        query.extend([
            ("page".into(), (page + 1).to_string()),
            ("page_size".into(), "50".into()),
        ]);
    }
    if data::date_filter(key) {
        for (k, v) in [("start_date", start), ("end_date", end)] {
            if !v.trim().is_empty() {
                query.push((k.into(), v.trim().into()));
            }
        }
    }
    query
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn account_actions_follow_rows_billing_scope_and_usage_results() {
        use crate::gui::native_model_review::capture;
        use serde_json::json;
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().with_title("hidden account page states").build();
            frame.set_font(&theme::font(theme::TextRole::Body));
            let view = Workspace::new(&frame);
            let layout = BoxSizer::builder(Orientation::Vertical).build();
            layout.add(&view.page, 1, SizerFlag::Expand, 0);
            frame.set_sizer(layout, false);
            let state = json!({
                "menus":[
                    {"id":"account","label":"我的账户"},
                    {"id":"profile","label":"个人资料"},
                    {"id":"keys","label":"API 密钥"},
                    {"id":"usage","label":"使用记录"},
                    {"id":"organization","label":"组织与扣费"},
                    {"id":"organization-admin","label":"组织管理"},
                    {"id":"organization-usage","label":"组织用量"}
                ],
                "user":{"id":7,"username":"示例用户","email":"demo@example.invalid"},
                "accountGeneration":"sample-a",
                "organization":{"allow_personal_balance_fallback":true}
            });
            let empty = json!({"items":[]});
            let records = json!({"items":[{"id":1,"name":"示例密钥","model":"示例模型"}]});
            let failed = json!({"loadError":"暂时无法连接站点。"});
            for width in [680, 760, 1024] {
                frame.set_client_size(visual::dip_size(&frame, width, 660));
                frame.layout();
                view.render("keys", &state, &empty, 0);
                assert!(view.primary.is_shown() && view.primary.is_enabled());
                assert!(view.primary.is_primary() && !view.edit.is_primary());
                assert!(!view.extra.is_shown() && !view.edit.is_shown() && !view.remove.is_shown());
                let mut pending = state.clone();
                pending["pending"] = json!([{"id":"synthetic"}]);
                view.render("keys", &pending, &empty, 0);
                assert!(view.extra.is_shown() && view.extra.is_enabled());
                assert_eq!(view.extra.get_label(), "待确认操作");
                view.render("keys", &state, &records, 0);
                assert!(view.extra.is_shown() && !view.extra.is_enabled());
                assert!(!view.edit.is_shown() && !view.remove.is_shown());
                view.table.set_item_state(0, ListItemState::Selected, ListItemState::Selected);
                assert!(view.edit.is_shown() && view.remove.is_shown() && view.extra.is_enabled());
                assert!(!view.primary.is_primary() && view.edit.is_primary() && !view.extra.is_primary());
                view.set_writing(true);
                assert!(!view.primary.is_primary() && !view.edit.is_primary());
                view.set_writing(false);
                assert!(view.edit.is_primary());
                view.render("keys", &state, &json!({"items":[{"id":0}]}), 0);
                view.table.set_item_state(0, ListItemState::Selected, ListItemState::Selected);
                assert!(view.primary.is_primary() && !view.edit.is_primary() && !view.edit.is_enabled());
                view.render("keys", &state, &empty, 0);
                assert!(!view.edit.is_shown() && !view.remove.is_shown());
                view.render("usage", &state, &failed, 0);
                assert_eq!(view.summary_action.get_label(), "重试");
                assert!(view.summary_action.is_shown() && !view.refresh.is_shown() && !view.footer.is_shown());
                capture(&view.page, &format!("account-usage-failed-{width}"));
                view.render("usage", &state, &empty, 0);
                assert_eq!(view.summary_action.get_label(), "调整日期");
                view.render("usage", &state, &records, 2);
                let dates = view.filter_bar.applied_dates();
                view.filter_bar.custom_dates();
                view.start.change_value("2024-02-29");
                view.loading("usage", &state);
                assert_eq!(view.retained_usage_page(), Some(2));
                assert_eq!(view.status.get_label(), "第 3 页");
                assert!(view.previous.is_enabled());
                assert_eq!(view.filter_bar.applied_dates(), dates);
                assert_eq!(view.table.get_item_count(), 1);
                view.loading("organization", &state);
                assert_eq!(view.retained_usage_page(), None);
                view.render("organization", &state, &json!({"memberships":[
                    {"id":1,"business_unit_name":"示例组","department_name":"产品","is_active_billing":true},
                    {"id":2,"business_unit_name":"示例组","department_name":"设计"}
                ]}), 0);
                view.table.set_item_state(0, ListItemState::Selected, ListItemState::Selected);
                assert!(!view.primary.is_primary());
                view.table.set_item_state(1, ListItemState::Selected, ListItemState::Selected);
                assert!(view.primary.is_primary());
                assert_eq!(view.billing.identity.get_label(), "示例组 / 产品");
                assert!(view.identity_list.is_shown() && view.fallback.selected());
                assert_eq!(view.fallback.get_name(), "组织额度不足时使用个人余额");
                assert!(view.fallback.get_position().x > view.billing.panel.get_client_size().width / 2);
                assert_eq!(view.billing.order.get_position().y, view.billing.invoice.get_position().y);
                view.fallback.set_selected(false);
                view.set_writing(true);
                assert!(!view.fallback.is_enabled());
                view.billing.revert();
                view.set_writing(false);
                assert!(view.fallback.selected() && view.fallback.is_enabled());
                capture(&view.page, &format!("account-billing-{width}"));
                view.render("organization", &state, &json!({
                    "control_mode":"admin_locked", "memberships":[{"id":2}]
                }), 0);
                view.table.set_item_state(0, ListItemState::Selected, ListItemState::Selected);
                assert!(!view.primary.is_primary() && view.primary.is_enabled());
                view.render("organization", &Value::Null, &json!({"memberships":[]}), 0);
                assert!(!view.fallback.is_enabled() && !view.identity_list.is_shown());
                for key in ["organization-admin", "organization-usage"] {
                    view.render(key, &state, &empty, 0);
                    assert_eq!(view.summary.review_key(), key);
                    assert!(!view.primary.is_shown());
                    let mut denied = state.clone();
                    denied["organization"] = json!({"can_manage_organization":false,"can_manage_department":false});
                    view.render(key, &denied, &empty, 0);
                    assert_eq!(view.summary.review_key(), format!("{key}-denied"));
                    view.render(key, &state, &failed, 0);
                    assert_eq!(view.summary.review_key(), format!("{key}-error"));
                    assert!(view.summary_action.is_shown() && !view.footer.is_shown());
                    view.render(key, &state, &records, 0);
                    assert!(view.primary.is_shown() && view.table.is_shown());
                }
                view.render("profile", &state, &Value::Null, 0);
                assert!(view.logout.is_shown());
                let logout_bottom = view.logout.get_position().y + view.logout.get_size().height;
                assert!(logout_bottom <= view.summary.panel.from_dip(366));
                assert!(logout_bottom <= view.summary.panel.get_client_size().height);
                capture(&view.page, &format!("account-profile-{width}"));
            }
            assert!(!frame.is_shown());
            frame.destroy();
        }).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn hidden_usage_first_render_keeps_filters_compact_and_table_below_them() {
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().with_title("hidden first account usage").build();
            let book = SimpleBook::builder(&frame).build();
            let login = Panel::builder(&book).build();
            book.add_page(&login, "登录", true, None);
            let view = Workspace::new(&book);
            book.add_page(&view.page, "账户", false, None);
            let outer = BoxSizer::builder(Orientation::Vertical).build();
            outer.add(&book, 1, SizerFlag::Expand, 0);
            frame.set_sizer(outer, false);
            let state = serde_json::json!({"menus":[
                {"id":"account","label":"账户"},
                {"id":"usage","label":"使用记录"},
                {"id":"channels","label":"可用渠道"}
            ]});
            let value = serde_json::json!({"items":[
                {"id":1,"created_at":"2026-11-11T12:00:00Z","model":"synthetic","input_tokens":10,"output_tokens":4,"actual_cost":0.01}
            ],"total":1});
            view.loading("usage", &state);
            view.render("usage", &state, &value, 0);
            for width in [1380, 680, 1380] {
                frame.set_client_size(visual::dip_size(&frame, width, 780));
                book.change_selection(1);
                frame.layout();
                view.page.layout();
                let filter_bottom = view.filters.get_position().y + view.filters.get_size().height;
                let table_top = view.page.screen_to_client(view.table.client_to_screen(Point::new(0, 0))).y;
                assert!(table_top >= filter_bottom);
                assert!(table_top - filter_bottom <= view.page.from_dip(16));
                assert!(view.filters.get_size().height <= view.page.from_dip(if width > 1000 { 100 } else { 200 }));
                assert!(view.table.get_size().height >= view.page.get_client_size().height / 2);
            }
            assert!(!frame.is_shown());
            frame.destroy();
        }).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn account_list_waits_for_new_columns_before_resizing() {
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().with_title("hidden account tables").build();
            let view = Workspace::new(&frame);
            let layout = BoxSizer::builder(Orientation::Vertical).build();
            layout.add(&view.page, 1, SizerFlag::Expand, 0);
            frame.set_sizer(layout, false);
            frame.set_client_size(visual::dip_size(&frame, 1000, 700));
            frame.layout();

            let state = serde_json::json!({"user":{"id":7},"accountGeneration":"sample-a","menus":[
                {"id":"keys","label":"API 密钥"},
                {"id":"usage","label":"使用记录"}
            ]});
            let records =
                serde_json::json!({"items":[{"id":1,"name":"synthetic","model":"synthetic"}]});

            view.loading("keys", &state);
            assert_eq!(view.table.get_column_count(), 7);
            assert!(view.table.is_shown() && !view.primary.is_enabled());
            assert_eq!(view.table.get_item_count(), 0);
            view.render("keys", &state, &records, 0);
            assert_eq!(view.table.get_column_count(), 7);
            assert!(view.table.is_shown());

            view.table
                .set_item_state(0, ListItemState::Selected, ListItemState::Selected);
            view.loading("usage", &state);
            assert!(view.filters.is_shown() && !view.edit.is_shown() && view.selected().is_none());
            assert_eq!(view.table.get_column_count(), 5);
            assert_eq!(view.table.get_item_count(), 0);
            assert!(!view.summary.panel.is_shown());
            view.render("usage", &state, &records, 0);
            view.loading("keys", &state);
            assert_eq!(view.table.get_column_count(), 7);
            assert!(!view.filters.is_shown() && !view.footer.is_shown());
            // A native resize can arrive between individual column insertions.
            view.table.clear_all();
            view.table
                .insert_column(0, "密钥名称", ListColumnFormat::Left, 80);
            assert!(view.table.set_column_width(0, 37));
            view.fit_columns();
            assert_eq!(view.table.get_column_width(0), 37);

            view.render("keys", &state, &records, 0);
            assert_eq!(view.table.get_column_count(), 7);
            assert_eq!(view.table.get_item_count(), 1);
            assert!(view.table.get_column_width(0) > 80);
            assert!(!frame.is_shown());
            frame.destroy();
        })
        .unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn account_preview_keeps_verified_values_and_keys_read_only() {
        use crate::gui::native_model_review::capture;
        use serde_json::json;
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().with_title("hidden account preview").build();
            frame.set_font(&theme::font(theme::TextRole::Body));
            let view = Workspace::new(&frame);
            let layout = BoxSizer::builder(Orientation::Vertical).build();
            layout.add(&view.page, 1, SizerFlag::Expand, 0);
            frame.set_sizer(layout, false);
            frame.set_client_size(visual::dip_size(&frame, 980, 650));
            frame.layout();
            let mut state = json!({
                "menus":[{"id":"account","label":"我的账户"},{"id":"keys","label":"API 密钥"},{"id":"usage","label":"使用记录"}],
                "user":{"id":7,"balance":28.5},"accountGeneration":"sample-a","pending":[{"id":"sample"}]
            });
            let stats = json!({"stats":{"today_actual_cost":0.25,"today_requests":0,"active_api_keys":3}});
            view.preview_account(&state, &json!({}));
            assert!(view.dashboard.panel.is_shown() && view.refresh.is_shown());
            assert!(!view.available.get() && !view.extra.is_enabled());
            let (cards, note) = view.dashboard.review();
            assert_eq!(cards, ["¥28.50", "—", "—", "—"]);
            assert_eq!(note, "正在读取趋势…");
            capture(&view.page, "account-preview-balance");
            view.preview_account(&state, &stats);
            assert_eq!(view.dashboard.review().0, ["¥28.50", "¥0.25", "0", "3"]);
            view.preview_account(&state, &json!({"trend":{"trend":[]}}));
            assert_eq!(view.dashboard.review().0[2], "0");
            assert_eq!(view.dashboard.review().1, "暂无用量记录");
            let mut complete = stats.clone();
            complete["trend"] = json!({"trend":[]});
            view.render("account", &state, &complete, 0);
            view.loading("account", &state);
            assert_eq!(view.dashboard.review().0, ["¥28.50", "¥0.25", "0", "3"]);
            assert_eq!(view.dashboard.review().1, "暂无用量记录");
            assert!(!view.extra.is_enabled());
            let mut partial = stats;
            partial["dashboardError"] = json!("暂时无法读取扣费趋势。");
            view.render("account", &state, &partial, 0);
            assert_eq!(view.dashboard.review().0[1], "¥0.25");
            assert_eq!(view.dashboard.review().1, "—");
            assert!(view.dashboard.panel.is_shown() && view.footer.is_shown());
            assert_eq!(view.status.get_label(), "暂时无法读取扣费趋势。");
            capture(&view.page, "account-preview-partial");
            state["accountGeneration"] = json!("sample-b");
            state["user"]["balance"] = Value::Null;
            view.preview_account(&state, &json!({}));
            assert_eq!(view.dashboard.review().0, ["—"; 4]);
            assert!(!view.footer.is_shown());
            view.error("示例错误");
            assert_eq!(view.dashboard.review().1, "—");

            state["pending"] = json!([]);
            view.loading("keys", &state);
            assert!(view.table.is_shown() && !view.footer.is_shown());
            let preview = json!({"usagePending":true,"total":65,"items":[
                {"id":4,"name":"示例密钥 A","status":"active"},
                {"id":9,"name":"示例密钥 B","status":"active"}
            ]});
            view.render("keys", &state, &preview, 0);
            view.table.set_item_state(1,ListItemState::Selected,ListItemState::Selected);
            assert_eq!(view.table.get_item_text(1, 3), "—");
            assert!(view.next.is_enabled() && !view.primary.is_enabled() && !view.extra.is_enabled());
            assert!(!view.edit.is_enabled() && !view.remove.is_enabled());
            capture(&view.page, "account-preview-keys");
            let final_keys = json!({"total":65,"items":[
                {"id":9,"name":"示例密钥 B","today_actual_cost":0.15},
                {"id":4,"name":"示例密钥 A","today_actual_cost":0.25}
            ]});
            view.render("keys", &state, &final_keys, 0);
            assert_eq!(view.selected().unwrap()["id"], 9);
            assert_eq!(view.table.get_item_text(0, 3), "¥0.15");
            assert!(view.edit.is_enabled() && view.edit.is_primary());
            view.loading("keys", &state);
            assert_eq!(view.table.get_item_count(), 2);
            assert!(view.selected().is_none() && !view.primary.is_enabled());
            assert_eq!(view.status.get_label(), "第 1 页 · 共 65 条");
            view.render("keys", &state, &preview, 0);
            assert_eq!(view.table.get_item_text(0, 3), "¥0.15");
            view.table.set_item_state(1,ListItemState::Selected,ListItemState::Selected);
            state["user"]["id"] = json!(8);
            view.render("keys", &state, &final_keys, 0);
            assert!(view.selected().is_none());
            view.preview_account(&state, &json!({}));
            assert_eq!(view.table.get_item_count(), 0);
            assert!(!view.table.is_shown() && !view.footer.is_shown());
            assert!(!frame.is_shown());
            frame.destroy();
        }).unwrap();
    }

    #[test]
    fn fresh_checkout_rejects_price_fee_method_and_plan_changes_before_any_write() {
        use serde_json::json;
        let info = json!({"balance_recharge_multiplier":0.14,"subscription_usd_to_cny_rate":7.15,"methods":{"alipay":{"available":true,"currency":"CNY"}},"plans":[{"id":7,"price":10,"for_sale":true}]});
        let draft = json!({"order_type":"balance","payment_type":"alipay","amount":100});
        assert_eq!(
            confirm_checkout(&info, &info, &draft).unwrap()["amount"],
            100.
        );
        let mut changed = info.clone();
        changed["recharge_fee_rate"] = 2.into();
        assert!(confirm_checkout(&info, &changed, &draft).is_err());
        let mut changed = info.clone();
        changed["methods"]["alipay"]["available"] = false.into();
        assert!(confirm_checkout(&info, &changed, &draft).is_err());
        let sub =
            json!({"order_type":"subscription","payment_type":"alipay","amount":10,"plan_id":7});
        assert_eq!(confirm_checkout(&info, &info, &sub).unwrap()["plan_id"], 7);
        let mut changed = info.clone();
        changed["plans"][0]["price"] = 11.into();
        assert!(confirm_checkout(&info, &changed, &sub).is_err());
        let mut changed = info.clone();
        changed["plans"][0]["for_sale"] = false.into();
        assert!(confirm_checkout(&info, &changed, &sub).is_err());
    }
    #[test]
    fn date_and_page_filters_do_not_leak_between_tasks() {
        assert!(query("profile", 5, "2026-11-01".into(), "2026-11-09".into()).is_empty());
        assert!(query("channels", 5, "2026-11-01".into(), "2026-11-09".into()).is_empty());
        let usage = query("usage", 2, "2026-11-01".into(), "2026-11-09".into());
        assert_eq!(usage.len(), 4);
        assert_eq!(usage[0].1, "3");
        assert_eq!(
            query("orders", 0, "2026-11-01".into(), String::new()).len(),
            2
        );
    }
}

pub(super) fn recent_week() -> Result<Vec<(String, String)>, String> {
    // Reuse the bundled SQLite calendar, as the local statistics page does.
    // This connection is purely in memory and never opens the user's log DB.
    let db = rusqlite::Connection::open_in_memory().map_err(|_| "无法确定日期范围".to_string())?;
    let (start, end): (String, String) = db
        .query_row(
            "SELECT date('now','localtime','-6 days'), date('now','localtime')",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| "无法确定日期范围".to_string())?;
    Ok(vec![
        ("start_date".into(), start),
        ("end_date".into(), end),
        ("granularity".into(), "day".into()),
    ])
}

#[cfg(all(test, windows))]
pub(super) fn review_account_components(suffix: &str) {
    filters::review(suffix);
    let frame = Frame::builder()
        .with_title("hidden account restoration")
        .build();
    frame.set_size(visual::dip_size(&frame, 700, 420));
    let view = super::squad_browser::SessionRestore::new(&frame);
    let col = BoxSizer::builder(Orientation::Vertical).build();
    col.add(&view.page, 1, SizerFlag::Expand, 0);
    frame.set_sizer(col, false);
    frame.layout();
    assert!(!view.retry.is_shown());
    super::native_model_review::capture(&view.page, &format!("squad-restore-loading-{suffix}"));
    view.error("站点暂时无法响应，请稍后重试");
    assert!(view.retry.is_shown());
    super::native_model_review::capture(&view.page, &format!("squad-restore-retry-{suffix}"));
    frame.destroy();
}
