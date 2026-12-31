//! Native checkout; verification continues an existing order, never creates a second one.
use super::super::{
    controls::{Button, ButtonKind},
    squad_dialog::{self, SquadDialog},
};
use super::*;
use crate::gui::controls::{Choice, TextCtrl};
use wxdragon::{event::WebViewEvents, widgets::WebViewUserScriptInjectionTime};

pub(super) fn with_base(frame: &Frame, api: ApiClient, base: Value) {
    let parent = *frame;
    query_async(
        frame,
        api.clone(),
        "读取支付方式",
        "/payment/checkout-info",
        move |checkout| {
            if let Some(checkout) = checkout {
                with_checkout(&parent, api, base, checkout);
            }
        },
    );
}
fn with_checkout(frame: &Frame, api: ApiClient, base: Value, checkout: Value) {
    let methods = checkout["methods"]
        .as_object()
        .map(|m| {
            m.iter()
                .filter(|(_, v)| {
                    v["available"] != false
                        && v["daily_remaining"].as_f64().is_none_or(|v| v > 0.)
                        && v["currency"]
                            .as_str()
                            .unwrap_or("CNY")
                            .eq_ignore_ascii_case("CNY")
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if methods.is_empty() {
        super::super::show_info(frame, "当前没有可用支付方式，请重新读取或联系站点管理员");
        return;
    }
    let plans = checkout["plans"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|v| v["for_sale"] != false)
        .collect::<Vec<_>>();
    let forced = base["order_type"].as_str().unwrap_or("").to_string();
    let mut types = Vec::new();
    if forced.is_empty() {
        if checkout["balance_disabled"] != true {
            types.push(("充值", "balance"));
        }
        if !plans.is_empty() {
            types.push(("订阅", "subscription"));
        }
    } else {
        types.push((
            if forced == "organization_settlement" {
                "组织结算"
            } else {
                "组织预存"
            },
            forced.as_str(),
        ));
    }
    if types.is_empty() {
        super::super::show_info(frame, "当前没有可购买的充值或订阅方案");
        return;
    }
    let chrome = SquadDialog::new(
        frame,
        match forced.as_str() {
            "organization_settlement" => "组织结算",
            "organization_prepayment" => "组织预存",
            _ => "充值 / 订阅",
        },
        "选择支付方式，确认金额后创建订单。",
        Size::new(680, 600),
    );
    let dialog = chrome.dialog;
    let (card, fields) = chrome.section("订单内容");
    let grid = FlexGridSizer::builder(0, 2)
        .with_vgap(card.from_dip(12))
        .with_hgap(card.from_dip(16))
        .build();
    grid.add_growable_col(1, 1);
    let kind = Choice::builder(&card)
        .with_choices(types.iter().map(|(label, _)| label.to_string()).collect())
        .with_selection(Some(0))
        .build();
    let method = Choice::builder(&card)
        .with_choices(
            methods
                .iter()
                .map(|(k, v)| {
                    v["display_name"]
                        .as_str()
                        .unwrap_or_else(|| method_label(k))
                        .to_string()
                })
                .collect(),
        )
        .with_selection(Some(0))
        .build();
    let plan = Choice::builder(&card)
        .with_choices(
            plans
                .iter()
                .map(|p| {
                    format!(
                        "{} · {} · {} 天",
                        p["name"].as_str().unwrap_or("订阅"),
                        crate::desktop::squad_money::Money::checkout(&checkout).usd(&p["price"]),
                        p["validity_days"]
                    )
                })
                .collect(),
        )
        .with_selection(Some(0))
        .build();
    let amount = TextCtrl::builder(&card)
        .with_value(
            &base["amount"]
                .as_f64()
                .map(|v| format!("{v:.2}"))
                .unwrap_or_default(),
        )
        .build();
    super::super::clients::add_field(&card, &grid, "用途", &kind);
    super::super::clients::add_field(&card, &grid, "支付方式", &method);
    let plan_label = squad_dialog::field_label(&card, "订阅方案");
    grid.add(&plan_label, 0, SizerFlag::AlignCenterVertical, 0);
    grid.add(&plan, 1, SizerFlag::Expand, 0);
    let amount_label = squad_dialog::field_label(&card, "金额（元）");
    grid.add(&amount_label, 0, SizerFlag::AlignCenterVertical, 0);
    grid.add(&amount, 1, SizerFlag::Expand, 0);
    fields.add_sizer(&grid, 0, SizerFlag::Expand, 0);
    let (preview, preview_fields) = chrome.section("预计支付");
    let total = StaticText::builder(&preview).with_label("—").build();
    total.set_font(&theme::font(theme::TextRole::Metric));
    total.set_foreground_color(theme::theme().ink_primary);
    preview_fields.add(&total, 0, SizerFlag::Expand, 0);
    let summary = squad_dialog::note(&preview, "");
    summary.set_min_size(Size::new(0, -1));
    let quote_text = Rc::new(RefCell::new(String::new()));
    preview_fields.add(
        &summary,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        preview.from_dip(12),
    );
    let displayed_quote = quote_text.clone();
    preview.on_size(move |event| {
        summary.set_label(&displayed_quote.borrow());
        summary.wrap((preview.get_client_size().width - preview.from_dip(32)).max(1));
        event.skip(true);
    });
    let status = chrome.status;
    let back = Button::builder(&dialog)
        .with_label("返回")
        .with_kind(ButtonKind::Ghost)
        .build();
    back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    chrome
        .actions
        .add(&back, 0, SizerFlag::Right, dialog.from_dip(8));
    let save = Button::builder(&dialog)
        .with_label("确认并创建订单")
        .with_kind(ButtonKind::Primary)
        .build();
    chrome.actions.add(&save, 0, SizerFlag::default(), 0);
    let types = types.iter().map(|(_, v)| v.to_string()).collect::<Vec<_>>();
    let kinds = types.clone();
    let options = plans.clone();
    let limits = methods.clone();
    let info = checkout.clone();
    let body = chrome.body;
    let update = Rc::new(move || {
        let order_kind = kinds
            .get(kind.get_selection().unwrap_or(0) as usize)
            .map(String::as_str)
            .unwrap_or("balance");
        let subscription = order_kind == "subscription";
        plan.show(subscription);
        plan_label.show(subscription);
        amount.show(!subscription);
        amount_label.show(!subscription);
        amount.enable(!subscription && forced != "organization_settlement");
        let limit = &limits[method.get_selection().unwrap_or(0) as usize].1;
        let price = if subscription {
            options
                .get(plan.get_selection().unwrap_or(0) as usize)
                .and_then(|v| v["price"].as_f64())
                .unwrap_or(0.)
        } else {
            amount.get_value().parse::<f64>().unwrap_or(0.)
        };
        let details = match crate::desktop::squad_quote::quote(&info, limit, order_kind, price) {
            Ok(q) => {
                total.set_label(&crate::desktop::squad_money::cny(q.total));
                let credit = q
                    .credited
                    .map(|n| {
                        format!(
                            "预计到账 {}\n",
                            crate::desktop::squad_money::Money::checkout(&info).usd(&json!(n))
                        )
                    })
                    .unwrap_or_default();
                let valid = crate::desktop::squad_quote::validate_method(limit, &q);
                save.set_primary(valid.is_ok());
                let validation = valid.err().map(|e| format!("\n{e}")).unwrap_or_default();
                format!(
                    "{}手续费 {}{}",
                    credit,
                    crate::desktop::squad_money::cny(q.fee),
                    validation
                )
            }
            Err(error) => {
                total.set_label("—");
                save.set_primary(false);
                error.to_string()
            }
        };
        summary.set_label(&details);
        *quote_text.borrow_mut() = details;
        summary.wrap((preview.get_client_size().width - preview.from_dip(32)).max(1));
        card.layout();
        preview.layout();
        dialog.layout();
        body.fit_inside();
    });
    for c in [kind, method, plan] {
        let f = update.clone();
        c.on_selection_changed(move |_| f());
    }
    let f = update.clone();
    amount.on_text_changed(move |_| f());
    let info = checkout;
    let job = dialog_job::bind(dialog, save, status, api.clone(), move || {
        let order_type = types[kind.get_selection().unwrap_or(0) as usize].clone();
        let (payment_type, limit) = &methods[method.get_selection().unwrap_or(0) as usize];
        let selected = plans.get(plan.get_selection().unwrap_or(0) as usize);
        let value = if order_type == "subscription" {
            selected
                .and_then(|v| v["price"].as_f64())
                .ok_or("请选择订阅方案")?
        } else {
            amount
                .get_value()
                .parse::<f64>()
                .map_err(|_| "请输入有效金额")?
        };
        if !value.is_finite() || value <= 0. {
            return Err("金额需要大于零".into());
        }
        let quote = crate::desktop::squad_quote::quote(&info, limit, &order_type, value)
            .map_err(|e| e.to_string())?;
        crate::desktop::squad_quote::validate_method(limit, &quote).map_err(|e| e.to_string())?;
        let mut body = base.clone();
        body["order_type"] = order_type.clone().into();
        body["payment_type"] = payment_type.clone().into();
        body["amount"] = value.into();
        body["is_mobile"] = false.into();
        body["return_url"] = format!("{}/payment/result", crate::desktop::squad::ORIGIN).into();
        if order_type == "subscription" {
            body["plan_id"] = selected.unwrap()["id"].clone();
        }
        Ok((
            "/api/desktop/squad/request".into(),
            json!({"method":"POST","path":"/payment/orders","body":body}),
        ))
    });
    chrome.finish();
    update();
    let accepted = chrome.show_modal() == ID_OK;
    let result = job.result.borrow().clone();
    drop(job);
    dialog.destroy();
    if accepted {
        if let Some(order) = result {
            continue_order(frame, api, &order);
        }
    }
}
fn method_label(key: &str) -> &str {
    match key {
        "alipay" | "alipay_direct" => "支付宝",
        "wxpay" | "wxpay_direct" => "微信支付",
        "stripe" => "银行卡 / Stripe",
        "airwallex" => "Airwallex",
        _ => key,
    }
}

pub(super) fn continue_order(frame: &Frame, api: ApiClient, order: &Value) {
    let id = order["order_id"].as_u64().or_else(|| order["id"].as_u64());
    let Some(id) = id else {
        super::super::show_error(
            frame,
            "站点未返回订单编号，请先回到主站核对订单，勿再次下单",
        );
        return;
    };
    let parent = *frame;
    dialog_job::run_async(
        frame,
        api.clone(),
        "读取已有订单",
        "/api/desktop/squad/payment-recovery",
        json!({"id":id}),
        move |merged| {
            if let Some(merged) = merged.filter(|v| v["order_id"].as_u64() == Some(id)) {
                continue_recovered_order(&parent, api, merged);
            }
        },
    );
}
struct ExistingOrder {
    chrome: SquadDialog,
    open: Button,
    verify: Button,
    state: StaticText,
    resumable: bool,
}

fn existing_order_state(order: &Value, resumable: bool) -> &'static str {
    match (resumable, order["status"].as_str()) {
        (false, Some("PENDING")) => "等待付款 · 此订单暂不能继续付款，可核对当前状态。",
        (false, None) => "此订单暂不能继续付款，可核对当前状态。",
        _ => verification_status(order),
    }
}

fn build_existing_order(frame: &Frame, merged: &Value) -> ExistingOrder {
    let qr = merged["qr_code"]
        .as_str()
        .filter(|s| !s.is_empty())
        .and_then(super::super::onboarding::qr_bitmap);
    let resumable = ["pay_url", "qr_code", "client_secret", "resume_token"]
        .iter()
        .any(|k| merged[*k].as_str().is_some_and(|v| !v.is_empty()));
    // The bitmap has square physical pixels; the dialog's preferred size is DIP.
    let qr_height = qr.as_ref().map_or(0, |(_, pixels)| {
        88 + (f64::from(*pixels) / super::super::visual::scale(frame)).ceil() as i32
    });
    let chrome = SquadDialog::new(frame, "完成已有订单", "", Size::new(640, 354 + qr_height));
    let dialog = chrome.dialog;
    chrome.status.hide();
    let (card, fields) = chrome.section("订单金额");
    let total = StaticText::builder(&card)
        .with_label(&crate::desktop::squad_money::Money::default().currency(
            &merged["pay_amount"],
            merged["currency"].as_str().unwrap_or("CNY"),
        ))
        .build();
    total.set_font(&theme::font(theme::TextRole::Metric));
    total.set_foreground_color(theme::theme().ink_primary);
    fields.add(&total, 0, SizerFlag::Expand, 0);
    let order_number = format!("订单号 {}", merged["out_trade_no"].as_str().unwrap_or("—"));
    let number = squad_dialog::note(&card, &order_number);
    number.set_name("订单号");
    number.set_min_size(Size::new(0, -1));
    fields.add(
        &number,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        card.from_dip(8),
    );
    let state = squad_dialog::field_label(&card, existing_order_state(merged, resumable));
    state.set_min_size(Size::new(0, -1));
    fields.add(
        &state,
        0,
        SizerFlag::Expand | SizerFlag::Top,
        card.from_dip(10),
    );
    card.on_size(move |event| {
        let width = (card.get_client_size().width - card.from_dip(32)).max(1);
        number.set_label(&order_number);
        number.wrap(width);
        state.set_label(&state.get_label().replace('\n', ""));
        state.wrap(width);
        event.skip(true);
    });
    if let Some((bitmap, _)) = qr {
        let (card, fields) = chrome.section("扫码付款");
        let image = StaticBitmap::builder(&card)
            .with_bitmap(Some(bitmap))
            .build();
        image.set_name("付款二维码");
        fields.add(&image, 0, SizerFlag::AlignCentre, 0);
    }
    let back = Button::builder(&dialog)
        .with_label("返回")
        .with_kind(ButtonKind::Ghost)
        .build();
    back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    let open = Button::builder(&dialog)
        .with_label("继续付款")
        .with_kind(ButtonKind::Secondary)
        .build();
    let has_number = merged["out_trade_no"]
        .as_str()
        .is_some_and(|n| !n.trim().is_empty());
    let verify = Button::builder(&dialog).with_label("核对付款").build();
    verify.set_primary(needs_verification(has_number, merged));
    for button in [back, open] {
        chrome
            .actions
            .add(&button, 0, SizerFlag::Right, dialog.from_dip(8));
    }
    chrome.actions.add(&verify, 0, SizerFlag::default(), 0);
    let pending = merged["status"].as_str().is_none_or(|s| s == "PENDING");
    open.enable(resumable && pending);
    ExistingOrder {
        chrome,
        open,
        verify,
        state,
        resumable,
    }
}

fn continue_recovered_order(frame: &Frame, api: ApiClient, merged: Value) {
    let ExistingOrder {
        chrome,
        open,
        verify,
        state,
        resumable,
    } = build_existing_order(frame, &merged);
    let dialog = chrome.dialog;
    let number = merged["out_trade_no"].as_str().unwrap_or("").to_string();
    let has_number = !number.trim().is_empty();
    let (a, o, f) = (api.clone(), merged.clone(), *frame);
    open.on_click(move |_| {
        let raw = payment_target(&o);
        official_window(&f, a.clone(), "继续已有订单", &raw, Some(&o));
    });
    let verify_job = dialog_job::bind_open(
        dialog,
        verify,
        chrome.status,
        api.clone(),
        move || {
            if !has_number {
                return Err("请重新读取订单，核对对应订单号".into());
            }
            Ok((
                "/api/desktop/squad/request".into(),
                json!({"method":"POST","path":"/payment/orders/verify","body":{"out_trade_no":number}}),
            ))
        },
        move |result| {
            state.set_label(existing_order_state(&result, resumable));
            verify.set_primary(needs_verification(has_number, &result));
            state.wrap(state.get_client_size().width.max(dialog.from_dip(150)));
            open.enable(resumable && result["status"].as_str() == Some("PENDING"));
            dialog.layout();
        },
    );
    chrome.finish();
    chrome.show_modal();
    drop(verify_job);
    dialog.destroy();
}

fn needs_verification(has_number: bool, order: &Value) -> bool {
    has_number
        && !matches!(
            order["status"].as_str(),
            Some("COMPLETED" | "EXPIRED" | "CANCELLED")
        )
}

pub(super) fn verification_status(result: &Value) -> &'static str {
    match result["status"].as_str() {
        Some("COMPLETED") => "已完成到账",
        Some("PAID" | "RECHARGING") => "已支付，站点正在处理到账",
        Some("PENDING") => "等待付款",
        Some("EXPIRED") => "订单已过期",
        Some("CANCELLED") => "订单已取消",
        _ => "核对已完成，请在站点查看当前订单状态",
    }
}

/// Seed only the official origin. Initial provider HTTPS origin may handle its payment redirects.
pub(super) fn official_window(
    frame: &Frame,
    api: ApiClient,
    title: &str,
    raw: &str,
    order: Option<&Value>,
) {
    let Ok(url) = url::Url::parse(raw) else {
        return;
    };
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        super::super::show_error(frame, "站点返回的地址无效，请重新读取订单");
        return;
    }
    let parent = *frame;
    let (title, raw, order) = (title.to_string(), raw.to_string(), order.cloned());
    dialog_job::run_async(
        frame,
        api,
        "准备安全窗口",
        "/api/desktop/squad/browser-session",
        json!({}),
        move |seed| {
            if let Some(seed) = seed {
                show_official_window(&parent, &title, &raw, url, order.as_ref(), seed);
            }
        },
    );
}
fn show_official_window(
    frame: &Frame,
    title: &str,
    raw: &str,
    url: url::Url,
    order: Option<&Value>,
    mut seed: Value,
) {
    let chrome = SquadDialog::new(
        frame,
        title,
        "在此窗口完成付款或账户验证。",
        Size::new(940, 760),
    );
    let dialog = chrome.dialog;
    chrome.body.set_scroll_rate(0, 0);
    let frontend = super::super::squad_login::take_frontend(&mut seed);
    let Some(view) = super::super::squad_login::private_view(&chrome.body, frontend) else {
        dialog_job::finish_dialog(dialog);
        dialog.destroy();
        super::super::show_error(frame, "安全窗口不可用，请修复 WebView2 Runtime 后重试");
        return;
    };
    view.enable_access_to_dev_tools(false);
    view.enable_context_menu(false);
    let mut local = seed;
    if let Some(o) = order {
        local["payment.recovery.current"] = recovery(o);
    }
    let script = format!(
        r#"(()=>{{if(location.origin!=={origin})return;const seed={seed};const marker={marker};if(sessionStorage.getItem('hub.seed')===marker)return;for(const [k,v] of Object.entries(seed)){{localStorage.setItem(k,typeof v==='string'?v:JSON.stringify(v));}}sessionStorage.setItem('hub.seed',marker);}})();"#,
        origin = serde_json::to_string(crate::desktop::squad::ORIGIN).unwrap(),
        seed = local,
        marker = serde_json::to_string(&uuid::Uuid::new_v4().to_string()).unwrap()
    );
    view.add_user_script(&script, WebViewUserScriptInjectionTime::AtDocumentStart);
    let host = url.host_str().unwrap_or_default().to_string();
    let h = host.clone();
    view.on_navigating(move |event| {
        let allowed = event
            .get_string()
            .is_some_and(|s| payment_navigation(&s, &h));
        if !allowed {
            event.event.event.veto();
        }
    });
    view.on_new_window(move |event| {
        event.event.event.veto();
        if let Some(s) = event.get_string().filter(|s| payment_navigation(s, &host)) {
            view.load_url(&s);
        }
    });
    view.set_min_size(Size::new(0, 0));
    chrome.content.add(&view, 1, SizerFlag::Expand, 0);
    if order.is_some() {
        chrome.status.set_label("完成付款后返回核对订单状态。");
    }
    let back = Button::builder(&dialog)
        .with_label("返回")
        .with_kind(ButtonKind::Ghost)
        .build();
    back.on_click(move |_| dialog.end_modal(ID_CANCEL));
    chrome.actions.add(&back, 0, SizerFlag::default(), 0);
    let target = if raw.ends_with("/purchase") {
        order
            .map(|o| {
                let mut u = url.clone();
                u.query_pairs_mut()
                    .append_pair("resume_token", o["resume_token"].as_str().unwrap_or(""));
                u.to_string()
            })
            .unwrap_or_else(|| raw.into())
    } else {
        raw.into()
    };
    view.load_url(&target);
    chrome.finish();
    chrome.show_modal();
    view.stop();
    view.remove_all_user_scripts();
    dialog.destroy();
}
fn payment_navigation(raw: &str, initial_host: &str) -> bool {
    raw == "about:blank"
        || super::super::squad_login::same_origin(crate::desktop::squad::ORIGIN, raw)
        || url::Url::parse(raw).is_ok_and(|u| {
            u.scheme() == "https"
                && u.username().is_empty()
                && u.password().is_none()
                && u.host_str().is_some_and(|h| {
                    h == initial_host
                        || matches!(
                            h,
                            "checkout.stripe.com"
                                | "hooks.stripe.com"
                                | "js.stripe.com"
                                | "mapi.alipay.com"
                                | "openapi.alipay.com"
                                | "open.weixin.qq.com"
                                | "wx.tenpay.com"
                        )
                })
        })
}
fn recovery(order: &Value) -> Value {
    let mut result = json!({"orderId":order["order_id"].as_u64().or_else(||order["id"].as_u64()).unwrap_or(0),"amount":order["amount"].as_f64().unwrap_or(0.),"payAmount":order["pay_amount"].as_f64().unwrap_or(0.),"createdAt":crate::ai_gateway::request_log::now_ms()});
    for (target, source) in [
        ("qrCode", "qr_code"),
        ("expiresAt", "expires_at"),
        ("paymentType", "payment_type"),
        ("payUrl", "pay_url"),
        ("outTradeNo", "out_trade_no"),
        ("clientSecret", "client_secret"),
        ("intentId", "intent_id"),
        ("currency", "currency"),
        ("countryCode", "country_code"),
        ("paymentEnv", "payment_env"),
        ("orderType", "order_type"),
        ("paymentMode", "payment_mode"),
        ("resumeToken", "resume_token"),
    ] {
        result[target] = order[source].as_str().unwrap_or("").into();
    }
    result
}
fn payment_target(order: &Value) -> String {
    let origin = crate::desktop::squad::ORIGIN;
    if order["payment_type"] == "airwallex"
        && order["client_secret"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    {
        let mut u = url::Url::parse(&format!("{origin}/payment/airwallex")).unwrap();
        u.query_pairs_mut()
            .append_pair("order_id", &order["order_id"].to_string())
            .append_pair("out_trade_no", order["out_trade_no"].as_str().unwrap_or(""))
            .append_pair("resume_token", order["resume_token"].as_str().unwrap_or(""));
        return u.to_string();
    }
    if let Some(secret) = order["client_secret"].as_str().filter(|v| !v.is_empty()) {
        let mut u = url::Url::parse(&format!("{origin}/payment/stripe")).unwrap();
        u.query_pairs_mut()
            .append_pair("order_id", &order["order_id"].to_string())
            .append_pair("client_secret", secret)
            .append_pair("resume_token", order["resume_token"].as_str().unwrap_or(""));
        return u.to_string();
    }
    order["pay_url"]
        .as_str()
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{origin}/purchase"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    #[ignore = "isolated hidden native order dialog; run with --test-threads=1"]
    fn existing_order_keeps_status_near_amount_and_reserves_space_for_qr() {
        use crate::gui::{native_model_review::capture, visual};
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder()
                .with_title("hidden synthetic order")
                .build();
            frame.set_client_size(visual::dip_size(&frame, 960, 800));
            let mut compact_height = 0;
            for (name, status, qr) in [
                ("sq-order", "PENDING", ""),
                ("sq-order-processing", "RECHARGING", ""),
                ("sq-order-complete", "COMPLETED", ""),
                ("sq-order-qr", "PENDING", "EXAMPLE-QR"),
            ] {
                let order = json!({"out_trade_no":"EXAMPLE-1234","status":status,
                    "pay_amount":12,"currency":"CNY","qr_code":qr});
                let view = build_existing_order(&frame, &order);
                let dialog = view.chrome.dialog;
                view.chrome.finish();
                let number = dialog.find_window_by_name("订单号").unwrap();
                let gap = view.state.get_position().y
                    - number.get_position().y
                    - number.get_size().height;
                assert!((0..=dialog.from_dip(16)).contains(&gap));
                assert_eq!(view.open.is_enabled(), !qr.is_empty());
                assert_eq!(view.verify.is_primary(), status != "COMPLETED");
                if qr.is_empty() {
                    compact_height = dialog.get_size().height;
                    assert!(compact_height <= dialog.from_dip(380));
                    if status == "PENDING" {
                        assert!(view.state.get_label().contains("暂不能继续付款"));
                    } else {
                        assert_eq!(view.state.get_label(), verification_status(&order));
                    }
                } else {
                    let image = dialog.find_window_by_name("付款二维码").unwrap();
                    assert!(dialog.get_size().height > compact_height);
                    assert!(
                        image.get_size().width > 0
                            && image.get_size().width == image.get_size().height
                    );
                }
                assert!(
                    view.verify.get_position().y + view.verify.get_size().height
                        <= dialog.get_client_size().height
                );
                capture(&dialog, name);
                dialog_job::finish_dialog(dialog);
                dialog.destroy();
            }
            frame.destroy();
        })
        .unwrap();
    }
    #[test]
    fn payment_verification_follows_settlement_not_just_payment() {
        for status in ["PENDING", "PAID", "RECHARGING"] {
            let order = json!({"status":status});
            assert!(needs_verification(true, &order));
            assert!(!needs_verification(false, &order));
        }
        for status in ["COMPLETED", "EXPIRED", "CANCELLED"] {
            assert!(!needs_verification(true, &json!({"status":status})));
        }
    }
    #[test]
    fn payment_redirects_require_exact_https_origin() {
        assert!(payment_navigation(
            "https://pay.example.invalid/continue",
            "pay.example.invalid"
        ));
        for raw in [
            "https://pay.example.invalid.evil/",
            "http://pay.example.invalid/",
            "https://user@pay.example.invalid/",
            "file:///c:/foo",
        ] {
            assert!(!payment_navigation(raw, "pay.example.invalid"));
        }
    }
    #[test]
    fn recovery_keeps_existing_order_identity() {
        let v = recovery(&json!({"order_id":42,"resume_token":"synthetic","pay_amount":2}));
        assert_eq!(v["orderId"], 42);
        assert_eq!(v["resumeToken"], "synthetic");
        assert_eq!(v["qrCode"], "");
    }
}
