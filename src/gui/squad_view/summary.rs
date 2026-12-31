use super::*;
use wxdragon::dc::GraphicsDC;

#[derive(Clone)]
pub(super) struct Summary {
    pub panel: Panel,
    pub logout: Button,
    pub action: Button,
    reason: StaticText,
    snapshot: Rc<RefCell<(String, Value, Value, crate::desktop::squad_money::Money)>>,
}
impl Summary {
    #[cfg(all(test, windows))]
    pub fn review_key(&self) -> String {
        self.snapshot.borrow().0.clone()
    }
    pub fn new(parent: &dyn WxWidget) -> Self {
        let panel = Panel::builder(parent).build();
        panel.set_background_style(BackgroundStyle::Paint);
        panel.set_background_color(theme::theme().bg_app);
        visual::redraw_on_resize(panel);
        let logout = Button::builder(&panel)
            .with_label("退出当前账户")
            .with_kind(ButtonKind::Secondary)
            .build();
        let action = Button::builder(&panel)
            .with_label("调整日期")
            .with_kind(ButtonKind::Secondary)
            .build();
        let reason = StaticText::builder(&panel)
            .with_style(StaticTextStyle::AlignCenterHorizontal)
            .build();
        reason.set_background_color(theme::theme().bg_card);
        reason.set_foreground_color(theme::theme().ink_secondary);
        for b in [logout, action] {
            b.set_background_color(theme::theme().bg_card);
            b.hide();
        }
        reason.hide();
        let ui = Self {
            panel,
            logout,
            action,
            reason,
            snapshot: Default::default(),
        };
        let u = ui.clone();
        panel.on_paint(move |_| u.paint());
        let u = ui.clone();
        panel.on_size(move |event| {
            u.layout_actions();
            event.skip(true);
        });
        ui
    }
    pub fn render(
        &self,
        key: &str,
        user: &Value,
        data: &Value,
        money: crate::desktop::squad_money::Money,
    ) {
        self.snapshot
            .replace((key.into(), user.clone(), data.clone(), money));
        self.logout.show(key == "profile");
        let failed = matches!(
            key,
            "usage-error" | "organization-admin-error" | "organization-usage-error"
        );
        self.action.show(failed || key == "usage");
        self.action.enable(true);
        self.action
            .set_label(if failed { "重试" } else { "调整日期" });
        self.reason.show(failed);
        self.layout_actions();
        self.panel.refresh(false, None);
    }
    fn layout_actions(&self) {
        let size = self.panel.get_client_size();
        let dip = |n| self.panel.from_dip(n);
        if self.logout.is_shown() {
            let width = (self.logout.get_text_extent("退出当前账户").width + dip(40)).max(dip(132));
            let height = self.logout.get_min_size().height.max(dip(36));
            let bottom = size.height.min(dip(366));
            self.logout.set_size_with_pos(
                (size.width - dip(22) - width).max(0),
                (bottom - height - dip(10)).max(0),
                width.min(size.width.max(1)),
                height,
            );
        }
        if !self.action.is_shown() {
            return;
        }
        let mut y = (size.height / 2 - dip(84)).max(dip(4)) + dip(100);
        let h = dip(36);
        if self.reason.is_shown() {
            let snapshot = self.snapshot.borrow();
            let reason = friendly_error(snapshot.2["loadError"].as_str().unwrap_or(""));
            let width = (size.width - dip(48)).clamp(dip(80), dip(520));
            self.reason.set_label(reason.trim());
            self.reason.set_tooltip(&reason);
            self.reason.wrap(width);
            let lines = self
                .reason
                .get_best_size()
                .height
                .min((size.height - y - h - dip(16)).max(1));
            self.reason
                .set_size_with_pos((size.width - width) / 2, y, width, lines);
            y += lines + dip(10);
        }
        let width = self.action.get_min_size().width.max(dip(100));
        self.action.set_size_with_pos(
            (size.width - width) / 2,
            y.min(size.height - h - dip(4)).max(0),
            width,
            h,
        );
    }
    fn paint(&self) {
        let base = AutoBufferedPaintDC::new(&self.panel);
        let dc = GraphicsDC::new(&base);
        let scale = visual::scale(&self.panel);
        let c = Canvas::new(&dc, scale);
        let t = theme::theme();
        c.clear(t.bg_app);
        let size = self.panel.get_client_size();
        let w = (size.width as f64 / scale).round() as i32;
        let h = (size.height as f64 / scale).round() as i32;
        let snapshot = self.snapshot.borrow();
        let (key, user, data, money) = &*snapshot;
        if key == "profile" {
            let profile = if data["email"].is_string() {
                data
            } else {
                user
            };
            let card_h = h.min(366);
            let compact = card_h < 325;
            c.rounded(Rect::new(0, 0, w, card_h), 12, t.bg_card, None);
            c.rounded(Rect::new(22, 16, 44, 44), 14, t.bg_muted, None);
            c.icon(Icon::Squad, Rect::new(32, 26, 24, 24), t.accent);
            c.label(
                profile["username"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("我的账户"),
                Rect::new(82, 12, w - 106, 26),
                19,
                true,
                t.ink_primary,
                false,
            );
            c.label(
                profile["email"].as_str().unwrap_or("未设置邮箱"),
                Rect::new(82, 39, w - 106, 22),
                13,
                false,
                t.ink_secondary,
                false,
            );
            let divider = if compact { 72 } else { 85 };
            c.line(
                Point::new(22, divider),
                Point::new(w - 22, divider),
                t.divider,
                false,
            );
            let extra = profile["balance_notify_extra_emails"]
                .as_array()
                .map(|a| a.iter().filter(|e| e["disabled"] != true).count());
            let fields = [
                ("账户状态", data::cell(profile, "status")),
                (
                    "余额提醒",
                    match profile["balance_notify_enabled"].as_bool() {
                        Some(true) => "已开启".into(),
                        Some(false) => "已关闭".into(),
                        None => "—".into(),
                    },
                ),
                ("提醒阈值", money.usd(&profile["balance_notify_threshold"])),
                ("并发上限", data::text(&profile["concurrency"])),
                (
                    "额外通知邮箱",
                    extra.map(|n| format!("{n} 个")).unwrap_or("—".into()),
                ),
                (
                    "加入时间",
                    profile["created_at"]
                        .as_str()
                        .map(|s| s.chars().take(10).collect())
                        .unwrap_or("—".into()),
                ),
            ];
            let first_y = divider + 12;
            let footer_y = (card_h - 56).max(0);
            c.line(
                Point::new(22, footer_y),
                Point::new(w - 22, footer_y),
                t.divider,
                false,
            );
            let rh = ((footer_y - first_y - 4) / 3).clamp(38, 72);
            for (i, (label, value)) in fields.iter().enumerate() {
                let x = 24 + (i % 2) as i32 * (w - 48) / 2;
                let y = first_y + (i / 2) as i32 * rh;
                c.label(
                    label,
                    Rect::new(x, y, (w - 64) / 2, if compact { 15 } else { 18 }),
                    if compact { 11 } else { 12 },
                    false,
                    t.ink_secondary,
                    false,
                );
                c.label(
                    value,
                    Rect::new(
                        x,
                        y + if compact { 17 } else { 21 },
                        (w - 64) / 2,
                        if compact { 21 } else { 25 },
                    ),
                    if compact { 14 } else { 15 },
                    true,
                    t.ink_primary,
                    false,
                );
            }
            return;
        }
        if key == "affiliate" {
            let fields = [
                ("可转入余额", money.usd(&data["aff_quota"])),
                ("累计返利", money.usd(&data["aff_history_quota"])),
                ("已邀请用户", data::compact(&data["aff_count"])),
            ];
            let cw = (w - 20) / 3;
            for (i, (label, value)) in fields.iter().enumerate() {
                let x = i as i32 * (cw + 10);
                c.rounded(Rect::new(x, 0, cw, 110), 12, t.bg_card, None);
                c.label(
                    label,
                    Rect::new(x + 16, 18, cw - 32, 22),
                    13,
                    false,
                    t.ink_secondary,
                    false,
                );
                c.label(
                    value,
                    Rect::new(x + 16, 54, cw - 32, 32),
                    24,
                    true,
                    t.accent,
                    false,
                );
            }
            c.label(
                "邀请码",
                Rect::new(20, 145, w - 40, 24),
                13,
                false,
                t.ink_secondary,
                false,
            );
            c.label(
                data["aff_code"].as_str().unwrap_or("—"),
                Rect::new(20, 175, w - 40, 40),
                22,
                true,
                t.ink_primary,
                false,
            );
            return;
        }
        let (title, note) = match key.as_str() {
            "loading" => ("正在读取账户数据", ""),
            "error" => ("未能读取此页", "点击右上角的刷新按钮重试"),
            "keys" => ("还没有 API 密钥", ""),
            "usage" => ("所选日期暂无使用记录", ""),
            "usage-error" => ("未能读取使用记录", ""),
            "orders" => ("暂时没有订单", ""),
            "subscriptions" => ("还没有订阅", ""),
            "redeem" => ("暂无兑换记录", ""),
            "organization" => ("暂无可用的扣费身份", ""),
            "organization-admin" => ("暂无可管理的组织", ""),
            "organization-usage" => ("暂无可查询用量的组织", ""),
            "organization-admin-error" => ("未能读取可管理的组织", ""),
            "organization-usage-error" => ("未能读取组织用量列表", ""),
            "organization-admin-denied" => ("当前账户没有组织管理权限", ""),
            "organization-usage-denied" => ("当前账户没有组织用量查看权限", ""),
            key if key.starts_with("custom-") => (
                data["label"].as_str().unwrap_or("站内工具"),
                data["description"]
                    .as_str()
                    .or(data["url"].as_str())
                    .unwrap_or("通过右上角入口打开工具"),
            ),
            _ => ("暂无记录", ""),
        };
        c.rounded(Rect::new(0, 0, w, h.max(1)), 12, t.bg_card, None);
        let cy = if self.action.is_shown() {
            (h / 2 - 84).max(4)
        } else {
            (h / 2 - 55).max(20)
        };
        c.rounded(Rect::new(w / 2 - 24, cy, 48, 48), 14, t.bg_muted, None);
        c.icon(
            if key == "keys" {
                Icon::Channel
            } else if key == "error" || key.ends_with("-error") {
                Icon::Help
            } else {
                Icon::Squad
            },
            Rect::new(w / 2 - 12, cy + 12, 24, 24),
            t.accent,
        );
        c.label(
            title,
            Rect::new(20, cy + 62, w - 40, 28),
            17,
            true,
            t.ink_primary,
            true,
        );
        c.label(
            note,
            Rect::new(24, cy + 98, w - 48, 26),
            13,
            false,
            t.ink_secondary,
            true,
        );
    }
}
