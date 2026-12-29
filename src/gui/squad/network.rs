//! The GUI and the daemon are separate processes. Only read the daemon's
//! existing snapshot here; never contact the main site from a UI timer.
use super::{ApiClient, theme};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc,
    time::{Duration, Instant},
};
use wxdragon::prelude::*;

#[derive(Clone)]
pub(super) struct Indicator {
    dots: [StaticText; 4],
    next: Rc<Cell<Option<Instant>>>,
    pending: Rc<RefCell<Option<mpsc::Receiver<Value>>>>,
}

impl Indicator {
    pub fn new(dots: [StaticText; 4]) -> Self {
        Self {
            dots,
            next: Default::default(),
            pending: Default::default(),
        }
    }

    pub fn refresh(&self) {
        self.next.set(None);
    }

    pub fn tick(&self, api: &ApiClient) {
        if !cfg!(any(windows, target_os = "macos")) {
            return;
        }
        let mut pending = self.pending.borrow_mut();
        if let Some(rx) = pending.as_ref() {
            let info = match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Value::Null,
                Ok(data) => data,
            };
            *pending = None;
            let theme = theme::theme();
            let color = match info["state"].as_str() {
                Some("normal") => theme.ok,
                Some("backup") => theme.warn,
                Some("failed") => theme.error,
                _ => theme.ink_muted,
            };
            let tip = tooltip(&info);
            for dot in self.dots {
                dot.set_foreground_color(color);
                dot.set_name(tip.lines().next().unwrap_or_default());
                dot.set_tooltip(&tip);
                dot.refresh(false, None);
            }
        }
        if self
            .next
            .get()
            .is_some_and(|deadline| deadline > Instant::now())
        {
            return;
        }
        // Include requests made in other dialogs and let stale samples expire.
        self.next
            .set(Some(Instant::now() + Duration::from_secs(15)));
        let (tx, rx) = mpsc::channel();
        *pending = Some(rx);
        let api = api.clone();
        std::thread::spawn(move || {
            let snapshot = api
                .http
                .get(format!("{}/api/desktop/squad/network", api.base_url))
                .header("x-tiancai-desktop", "1")
                .timeout(Duration::from_secs(2))
                .send()
                .and_then(|r| r.error_for_status())
                .and_then(|r| r.json())
                .unwrap_or(Value::Null);
            let _ = tx.send(snapshot);
        });
    }
}

fn time(ms: u64) -> String {
    let seconds = (ms / 1000 + 8 * 3600).min(253_402_300_799);
    let stamp = crate::codex_app_config::format_rfc3339_utc(seconds);
    stamp[5..19].replace('T', " ")
}

fn reason(code: &Value) -> &'static str {
    match code.as_str() {
        Some("system") => "系统 DNS",
        Some("dnsTimeout") => "DNS 超过 600 毫秒",
        Some("dnsError") => "DNS 解析失败",
        Some("dnsEmpty") => "DNS 未返回可用地址",
        Some("alternate") => "使用了系统 DNS 结果之外的备用入口",
        Some("connect") => "网络连接或安全握手失败",
        Some("timeout") => "等待响应超时",
        Some("indirect") => "主站已响应，代理或复用连接使线路无法确认",
        Some("stale") => "上次连接已超过两分钟，请刷新页面",
        _ => "暂无主站请求结果",
    }
}

fn tooltip(data: &Value) -> String {
    let state = match data["state"].as_str() {
        Some("normal") => "连接正常",
        Some("backup") => "备用线路",
        Some("failed") => "连接失败",
        _ => "尚未确认",
    };
    let mut lines = vec![format!("主站连接：{state}"), reason(&data["reason"]).into()];
    if let Some(ip) = data["maskedIp"]
        .as_str()
        .filter(|s| s.ends_with(":****:****:****:****") || s.ends_with(".***.***"))
    {
        lines.push(format!("连接 IP：{ip}"));
    }
    if let Some(ms) = data["dnsMs"].as_u64() {
        lines.push(format!("解析耗时：{ms} 毫秒"));
    }
    if let Some(at) = data["atMs"].as_u64() {
        lines.push(format!("最近请求：{}（北京时间）", time(at)));
    }
    if let Some(at) = data["switchMs"].as_u64() {
        lines.push(format!(
            "最近切换：{} · {}",
            time(at),
            reason(&data["switchReason"])
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tooltip_distinguishes_connection_failure_from_dns_fallback() {
        let tip = tooltip(&json!({"state":"backup","reason":"dnsTimeout","dnsMs":603,
            "maskedIp":"192.0.***.***","switchMs":1_000,"switchReason":"dnsTimeout"}));
        for text in [
            "备用线路",
            "192.0.***.***",
            "603 毫秒",
            "最近切换",
            "08:00:01",
        ] {
            assert!(tip.contains(text));
        }
        assert!(!tooltip(&json!({"ip":"192.0.2.3","maskedIp":"192.0.2.3"})).contains("192.0.2.3"));
        assert!(
            tooltip(&json!({"maskedIp":"2001:db8:ab:cd:****:****:****:****"}))
                .contains("2001:db8:ab:cd:****:****:****:****")
        );
        let failed = tooltip(&json!({"state":"failed","reason":"connect"}));
        assert!(failed.contains("连接失败"));
        assert!(!failed.contains("DNS"));
        assert!(tooltip(&Value::Null).contains("尚未确认"));
    }
}
