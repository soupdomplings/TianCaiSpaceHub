use super::controls::Button;
use super::request_view::{RequestView, fit_columns};
use super::{
    api::{ApiClient, RequestLogDetailError, RequestLogDetailResponse},
    text::GuiText,
    theme,
};
use crate::gui::controls::{Choice, TextCtrl};
use crate::{
    ai_gateway::request_log::desktop::{LogFilter, valid_date},
    desktop::request_source,
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use wxdragon::{prelude::*, timer::Timer};
type Slot = Arc<Mutex<Option<(u64, bool, Result<Value, String>)>>>;
type DetailSlot = Arc<Mutex<Option<Result<RequestLogDetailResponse, RequestLogDetailError>>>>;
#[derive(Clone)]
pub(super) struct RequestBrowser {
    pub page: Panel,
    filter: Rc<RefCell<LogFilter>>,
    rows: Rc<RefCell<Vec<Value>>>,
    table: ListCtrl,
    status: StaticText,
    loading: super::loading::LoadingIndicator,
    previous: Button,
    next: Button,
    api: ApiClient,
    pending: Slot,
    busy: Arc<AtomicBool>,
    pub active: Rc<Cell<bool>>,
    timer: Rc<RefCell<Option<Timer<Panel>>>>,
    serial: Rc<Cell<u64>>,
    queued: Rc<Cell<bool>>,
    feedback_requested: Rc<Cell<bool>>,
    last: Rc<Cell<std::time::Instant>>,
    technical: Rc<Cell<bool>>,
    total: Rc<Cell<u64>>,
    rendered: Rc<Cell<Option<(usize, bool, u64)>>>,
    search: TextCtrl,
    client: Choice,
    result: Choice,
    channel: TextCtrl,
    start: TextCtrl,
    end: TextCtrl,
    more: Panel,
    date_error: StaticText,
}
impl RequestBrowser {
    pub fn new<W: WxWidget>(
        parent: &W,
        frame: Frame,
        api: ApiClient,
        text: GuiText,
        filter: LogFilter,
    ) -> Self {
        let RequestView {
            page,
            search,
            client,
            apply,
            reset,
            technical,
            result,
            channel,
            start,
            end,
            more,
            date_error,
            table,
            status,
            previous,
            next,
        } = RequestView::new(
            parent,
            [
                filter.query.as_deref().unwrap_or(""),
                filter.channel.as_deref().unwrap_or(""),
                filter.start_date.as_deref().unwrap_or(""),
                filter.end_date.as_deref().unwrap_or(""),
            ],
            filter
                .client
                .as_deref()
                .and_then(|key| request_source::keys().position(|source| source == key))
                .map_or(0, |i| i as u32 + 1),
            match filter.status.as_deref() {
                Some("completed" | "success") => 1,
                Some("failed" | "error") => 2,
                Some("running") => 3,
                Some("cancelled" | "canceled") => 4,
                Some("incomplete") => 5,
                _ => 0,
            },
        );
        let view = Self {
            page,
            filter: Rc::new(RefCell::new(filter)),
            rows: Default::default(),
            table,
            status,
            loading: super::loading::LoadingIndicator::new(&page, status),
            previous,
            next,
            api,
            pending: Default::default(),
            busy: Default::default(),
            active: Default::default(),
            timer: Default::default(),
            serial: Default::default(),
            queued: Default::default(),
            feedback_requested: Default::default(),
            last: Rc::new(Cell::new(std::time::Instant::now())),
            technical: Default::default(),
            total: Default::default(),
            rendered: Default::default(),
            search,
            client,
            result,
            channel,
            start,
            end,
            more,
            date_error,
        };
        let v = view.clone();
        apply.on_click(move |_| {
            let mut filter = v.filter.borrow().clone();
            filter.offset = 0;
            filter.query = Some(search.get_value());
            filter.client = client
                .get_selection()
                .and_then(|s| s.checked_sub(1))
                .and_then(|i| request_source::keys().nth(i as usize))
                .map(Into::into);
            filter.status = [
                None,
                Some("completed"),
                Some("failed"),
                Some("running"),
                Some("cancelled"),
                Some("incomplete"),
            ][result.get_selection().unwrap_or(0) as usize]
                .map(str::to_string);
            filter.channel = Some(channel.get_value());
            filter.start_date = Some(start.get_value());
            filter.end_date = Some(end.get_value());
            if v.validate_filter(&filter) {
                *v.filter.borrow_mut() = filter;
                v.refresh();
            }
        });
        let v = view.clone();
        reset.on_click(move |_| v.set_filter(LogFilter::default()));
        let v = view.clone();
        technical.on_toggled(move |_| {
            v.technical.set(technical.get_value());
            let rows = v.rows.borrow().clone();
            let offset = v.filter.borrow().offset;
            v.render(serde_json::json!({"rows":rows,"offset":offset,"total":v.total.get()}));
        });
        let v = view.clone();
        previous.on_click(move |_| {
            let mut f = v.filter.borrow_mut();
            f.offset = f.offset.saturating_sub(50);
            drop(f);
            v.refresh();
        });
        let v = view.clone();
        next.on_click(move |_| {
            v.filter.borrow_mut().offset += 50;
            v.refresh();
        });
        let detail = DetailSlot::default();
        let detail_busy = Arc::new(AtomicBool::new(false));
        let (rows, worker_api, slot, in_flight) = (
            view.rows.clone(),
            view.api.clone(),
            detail.clone(),
            detail_busy.clone(),
        );
        table.on_item_activated(move |e| {
            let Some(id) = rows
                .borrow()
                .get(e.get_item_index().max(0) as usize)
                .and_then(|r| r["id"].as_i64())
            else {
                return;
            };
            if in_flight.swap(true, Ordering::SeqCst) {
                return;
            }
            let (api, slot) = (worker_api.clone(), slot.clone());
            std::thread::spawn(move || {
                let result = api.ai_gateway_request_log_detail(id);
                if let Ok(mut s) = slot.lock() {
                    *s = Some(result);
                }
                wxdragon::wake_up_idle();
            });
        });
        let timer = Timer::new(&page);
        let v = view.clone();
        timer.on_tick(move |_| {
            let pending = v.pending.lock().ok().and_then(|mut s| s.take());
            if let Some((serial, requested, result)) = pending {
                v.busy.store(false, Ordering::SeqCst);
                v.loading.finish();
                if serial == v.serial.get() {
                    match result {
                        Ok(value) => v.render(value),
                        Err(error) if requested => {
                            super::show_error(&v.page, &format!("读取请求日志失败：{error}"));
                        }
                        Err(_) => {} // Keep the last result and its page count on a background retry.
                    }
                }
                if v.queued.replace(false) {
                    v.load();
                }
            }
            let result = detail.lock().ok().and_then(|mut s| s.take());
            if let Some(result) = result {
                detail_busy.store(false, Ordering::SeqCst);
                match result {
                    Ok(response) => super::request_log_detail::show(&frame, text, &response.log),
                    Err(RequestLogDetailError::Missing(message)) => {
                        super::show_info(&v.page, message);
                        v.refresh();
                    }
                    Err(RequestLogDetailError::Other(error)) => {
                        super::show_error(&v.page, &text.request_log_detail_failed(&error));
                    }
                }
            }
            if v.active.get()
                && v.filter.borrow().offset == 0
                && v.last.get().elapsed() > Duration::from_secs(5)
                && !v.busy.load(Ordering::SeqCst)
            {
                v.refresh_inner(false);
            }
        });
        view.timer.borrow_mut().replace(timer);
        view
    }
    pub fn enter(&self, active: bool) {
        self.active.set(active);
        if let Some(timer) = self.timer.borrow().as_ref() {
            if active {
                timer.start(100, false);
                self.refresh();
            } else {
                timer.stop();
            }
        }
    }
    fn clear_date_error(&self) {
        if self.date_error.is_shown() {
            self.date_error.hide();
            self.page.layout();
        }
    }

    // This belongs to the draft, not the active query. Polling and changing
    // table columns may update the result count but must not clear this error.
    fn validate_filter(&self, filter: &LogFilter) -> bool {
        let Err(error) = filter.validate() else {
            self.clear_date_error();
            return true;
        };
        let invalid = |s: &Option<String>| {
            s.as_deref()
                .is_some_and(|v| !v.is_empty() && !valid_date(v))
        };
        let (field, message) = if invalid(&filter.start_date) {
            (self.start, "开始日期请填写有效的 YYYY-MM-DD")
        } else if invalid(&filter.end_date) {
            (self.end, "结束日期请填写有效的 YYYY-MM-DD")
        } else {
            (self.start, error.as_str())
        };
        self.more.show(true);
        self.date_error
            .set_label(&format!("{message}。仍显示上次筛选结果。"));
        self.date_error.wrap(
            (self.page.get_client_size().width - self.page.from_dip(24))
                .max(self.page.from_dip(240)),
        );
        self.date_error.show(true);
        self.page.layout();
        field.set_focus();
        false
    }

    pub fn set_filter(&self, filter: LogFilter) {
        self.clear_date_error();
        self.search.set_value(filter.query.as_deref().unwrap_or(""));
        self.client.set_selection(
            filter
                .client
                .as_deref()
                .and_then(|key| request_source::keys().position(|source| source == key))
                .map(|i| i + 1)
                .unwrap_or(0) as u32,
        );
        self.result.set_selection(match filter.status.as_deref() {
            Some("completed" | "success") => 1,
            Some("failed" | "error") => 2,
            Some("running") => 3,
            Some("cancelled" | "canceled") => 4,
            Some("incomplete") => 5,
            _ => 0,
        });
        self.channel
            .set_value(filter.channel.as_deref().unwrap_or(""));
        self.start
            .set_value(filter.start_date.as_deref().unwrap_or(""));
        self.end.set_value(filter.end_date.as_deref().unwrap_or(""));
        *self.filter.borrow_mut() = filter;
        self.refresh();
    }
    pub fn refresh(&self) {
        self.refresh_inner(true);
    }
    fn refresh_inner(&self, feedback: bool) {
        if feedback {
            self.feedback_requested.set(true);
        }
        self.serial.set(self.serial.get() + 1);
        if self.busy.load(Ordering::SeqCst) {
            self.queued.set(true);
            return;
        }
        self.load();
    }
    fn load(&self) {
        if self.busy.swap(true, Ordering::SeqCst) {
            self.queued.set(true);
            return;
        }
        self.last.set(std::time::Instant::now());
        let requested = self.feedback_requested.replace(false);
        if requested {
            self.loading.start("读取中…");
        }
        let (api, slot, filter, serial) = (
            self.api.clone(),
            self.pending.clone(),
            self.filter.borrow().clone(),
            self.serial.get(),
        );
        std::thread::spawn(move || {
            let url = url::Url::parse_with_params(
                &format!("{}/api/desktop/requests", api.base_url),
                serde_json::to_value(filter)
                    .unwrap_or_default()
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter(|(_, v)| !v.is_null())
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            if v.is_string() {
                                v.as_str().unwrap().into()
                            } else {
                                v.to_string()
                            },
                        )
                    }),
            );
            let result = url.map_err(|_| "筛选条件无效".to_string()).and_then(|url| {
                api.request_text(api.http.get(url))
                    .and_then(|s| serde_json::from_str(&s).map_err(|_| "请求列表格式不匹配".into()))
            });
            if let Ok(mut s) = slot.lock() {
                *s = Some((serial, requested, result));
            }
            wxdragon::wake_up_idle();
        });
    }
    fn render(&self, value: Value) {
        let rows = value["rows"].as_array().cloned().unwrap_or_default();
        let total = value["total"].as_u64().unwrap_or(0);
        let offset = self.filter.borrow().offset;
        let rendered = (offset, self.technical.get(), total);
        if self.rendered.get() == Some(rendered) && *self.rows.borrow() == rows {
            self.status
                .set_label(&format!("{} 条 · 第 {} 页", total, offset / 50 + 1));
            return;
        }
        self.rendered.set(Some(rendered));
        self.table.freeze();
        self.table.clear_all();
        for (i, (title, width)) in [
            ("时间", 150),
            ("来源", 125),
            ("模型", 170),
            ("渠道", 155),
            ("状态", 90),
            ("输入", 90),
            ("输出", 90),
            ("耗时", 85),
        ]
        .into_iter()
        .enumerate()
        {
            self.table
                .insert_column(i as i64, title, ListColumnFormat::Left, width);
        }
        if self.technical.get() {
            for (i, title) in ["客户端流式", "上游流式", "请求编号", "路由"]
                .into_iter()
                .enumerate()
            {
                self.table.insert_column(
                    i as i64 + 8,
                    title,
                    ListColumnFormat::Left,
                    if i < 2 { 100 } else { 230 },
                );
            }
        }
        for (i, row) in rows.iter().enumerate() {
            let client = row["clientId"]
                .as_str()
                .and_then(request_source::name)
                .unwrap_or("未标记来源");
            let status = match row["status"].as_str().unwrap_or("") {
                "running" => "进行中",
                "completed" | "success" => "成功",
                "failed" | "error" => "失败",
                "cancelled" => "已取消",
                "incomplete" => "未完整返回",
                _ => "未知",
            };
            let mut values = vec![
                row["createdAt"].as_str().unwrap_or("—").into(),
                client.into(),
                row["modelId"].as_str().unwrap_or("").into(),
                row["channel"].as_str().unwrap_or("").into(),
                status.into(),
                number(&row["inputTokens"]),
                number(&row["outputTokens"]),
                row["latencyMs"]
                    .as_i64()
                    .map(|n| format!("{:.2}s", n as f64 / 1000.))
                    .unwrap_or("—".into()),
            ];
            if self.technical.get() {
                values.extend([
                    boolean(&row["stream"]),
                    boolean(&row["upstreamStream"]),
                    row["requestId"].as_str().unwrap_or("—").into(),
                    row["routeId"].as_str().unwrap_or("—").into(),
                ]);
            }
            self.table.insert_item(i as i64, &values[0], None);
            for (col, text) in values.iter().enumerate().skip(1) {
                self.table
                    .set_item_text_by_column(i as i64, col as i32, text);
            }
            if i % 2 == 1 {
                self.table
                    .set_item_background_colour(i as i64, &theme::theme().table_row_alt);
            }
        }
        self.table.thaw();
        fit_columns(self.table, self.technical.get());
        self.total.set(total);
        self.status
            .set_label(&format!("{} 条 · 第 {} 页", total, offset / 50 + 1));
        self.previous.enable(offset > 0);
        self.next.enable((offset + rows.len()) < (total as usize));
        *self.rows.borrow_mut() = rows;
    }
}
pub(super) fn show(frame: Frame, api: ApiClient, text: GuiText, filter: LogFilter) {
    let size = super::ai_gw_channel_dialog_size(&frame, Size::new(1160, 720));
    let dialog = Dialog::builder(&frame, "请求记录")
        .with_size(size.width, size.height)
        .with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
        .build();
    super::motion::install_dialog(dialog);
    let browser = RequestBrowser::new(&dialog, frame, api, text, filter);
    let s = BoxSizer::builder(Orientation::Vertical).build();
    s.add(&browser.page, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(s, true);
    dialog.centre();
    browser.enter(true);
    dialog.show_modal();
    browser.enter(false);
    dialog.destroy();
}
fn number(value: &Value) -> String {
    value.as_i64().map(|n| n.to_string()).unwrap_or("—".into())
}

fn boolean(value: &Value) -> String {
    value
        .as_bool()
        .map(|v| if v { "是" } else { "否" }.into())
        .unwrap_or("—".into())
}

#[cfg(test)]
mod tests {
    use super::{ApiClient, GuiText, RequestLogDetailError};
    use crate::{ai_gateway::request_log::RequestLogRecord, gui::text::GuiLocale};
    use axum::{Json, Router, http::StatusCode, routing::get};
    use serde_json::json;

    #[cfg(windows)]
    #[test]
    fn request_filter_error_survives_result_refreshes() {
        use super::{LogFilter, RequestBrowser, theme};
        use wxdragon::prelude::*;
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().build();
            let text = GuiText::new(GuiLocale::ZhCn);
            let ui = RequestBrowser::new(
                &frame,
                frame,
                ApiClient::new(String::new(), text),
                text,
                LogFilter::default(),
            );
            ui.page
                .set_size(crate::gui::visual::dip_size(&frame, 900, 520));
            ui.start.set_value("2026-12-25");
            ui.end.set_value("2026-12-15");
            let mut draft = LogFilter {
                start_date: Some(ui.start.get_value()),
                end_date: Some(ui.end.get_value()),
                ..Default::default()
            };
            assert!(!ui.validate_filter(&draft));
            for _ in 0..2 {
                ui.render(json!({"rows":[{"id":1}],"total":1}));
                assert!(ui.more.is_shown() && ui.date_error.is_shown());
                assert!(ui.date_error.get_label().contains("仍显示上次筛选结果"));
                assert_eq!(ui.status.get_label(), "1 条 · 第 1 页");
                assert!(ui.filter.borrow().start_date.is_none());
            }
            draft.end_date = Some("2026-12-30".into());
            assert!(ui.validate_filter(&draft));
            assert!(!ui.date_error.is_shown());
            frame.destroy();
        })
        .unwrap();
    }

    #[tokio::test]
    async fn request_browser_detail_loads_summaries_bodies_and_reports_cleared_records() {
        let (directory, state) = crate::remote_sessions::test_state();
        let store = state.ai_gateway_request_logs.clone();
        assert!(store.db_path().starts_with(directory.path()));
        let mut record = RequestLogRecord {
            request_id: "summary".into(),
            model: "test-model".into(),
            stream: true,
            channel: "test-channel".into(),
            provider_type: "responses".into(),
            status: "completed".into(),
            usage: Default::default(),
            cost_usd: None,
            latency_ms: Some(123),
            ttft_ms: None,
            created_at_ms: 1_700_000_000_000,
            error_message: None,
            request_headers_json: None,
            request_json: None,
            upstream_request_body_bytes: Some(100),
            upstream_request_headers_json: None,
            upstream_request_json: None,
            upstream_response_sse: None,
            response_json: None,
        };
        let summary_id = store.insert_record(&record).unwrap();
        record.request_id = "detail".into();
        record.request_json = Some(r#"{"input":"test"}"#.into());
        record.upstream_request_json = Some(r#"{"model":"test-model"}"#.into());
        record.response_json = Some(r#"{"status":"completed"}"#.into());
        let detail_id = store.insert_record(&record).unwrap();

        let app = Router::new()
            .nest("/ai-gateway", crate::ai_gateway::router())
            .route(
                "/ai-gateway/request-logs/-1",
                get(|| async { (StatusCode::NOT_FOUND, Json(json!({"error":"wrong route"}))) }),
            )
            .route(
                "/ai-gateway/request-logs/-2",
                get(|| async { Json(json!({"log":{}})) }),
            )
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        tokio::task::spawn_blocking(move || {
            let api = ApiClient::new(url, GuiText::new(GuiLocale::ZhCn));
            let summary = api.ai_gateway_request_log_detail(summary_id).unwrap().log;
            assert_eq!(summary.summary.id, summary_id);
            assert_eq!(summary.summary.latency_ms, Some(123));
            assert_eq!(summary.summary.upstream_request_body_bytes, Some(100));
            assert!(summary.request_json.is_none() && summary.response_json.is_none());

            let detail = api.ai_gateway_request_log_detail(detail_id).unwrap().log;
            assert_eq!(detail.summary.id, detail_id);
            assert_eq!(detail.request_json, record.request_json);
            assert_eq!(detail.upstream_request_json, record.upstream_request_json);
            assert_eq!(detail.response_json, record.response_json);

            store.delete_all().unwrap();
            assert!(matches!(
                api.ai_gateway_request_log_detail(detail_id),
                Err(RequestLogDetailError::Missing(_))
            ));
            for id in [-1, -2] {
                assert!(matches!(
                    api.ai_gateway_request_log_detail(id),
                    Err(RequestLogDetailError::Other(_))
                ));
            }
        })
        .await
        .unwrap();
        server.abort();
    }
}
