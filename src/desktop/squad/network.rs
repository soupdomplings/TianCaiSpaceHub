//! Only transport metadata from this pool. No request URLs, keys, account
//! data, remote error strings or proxy addresses enter the desktop snapshot.
use crate::outbound_http::site_dns::{DnsOutcome, FRONTENDS, ObservedResolver, Resolution};
use serde_json::{Value, json};
use std::{
    net::{IpAddr, SocketAddr},
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Monitor {
    pub resolver: ObservedResolver,
    last: Mutex<Option<Sample>>,
}

struct Sample {
    observed: Instant,
    at: i64,
    kind: &'static str,
    reason: &'static str,
    ip: Option<IpAddr>,
    dns_ms: Option<u128>,
    switch: Option<(i64, &'static str)>,
}

impl Monitor {
    pub fn record(&self, start: Instant, result: &reqwest::Result<reqwest::Response>) {
        let (peer, failure) = match result {
            Ok(r) if r.url().origin().ascii_serialization() == super::ORIGIN => {
                (r.remote_addr(), None)
            }
            Err(e) if e.is_timeout() => (None, Some("timeout")),
            Err(e) if e.is_connect() || e.is_request() => (None, Some("connect")),
            _ => return,
        };
        self.observe(start, peer, failure, self.resolver.latest());
    }

    fn observe(
        &self,
        start: Instant,
        peer: Option<SocketAddr>,
        failure: Option<&'static str>,
        lookup: Option<Resolution>,
    ) {
        let Ok(mut last) = self.last.lock() else {
            return;
        };
        let now = Instant::now();
        let at = crate::ai_gateway::request_log::now_ms();
        let fresh = lookup.filter(|v| v.at >= start);
        let mut sample = Sample {
            observed: now,
            at,
            kind: "unknown",
            reason: "indirect",
            ip: None,
            dns_ms: None,
            switch: last.as_ref().and_then(|s| s.switch),
        };
        if let Some(failure) = failure {
            sample.kind = "failed";
            sample.reason = failure;
            if let Some(query) = fresh {
                sample.dns_ms = Some(query.elapsed.as_millis());
                if query.outcome != DnsOutcome::System {
                    sample.reason = fallback_reason(query.outcome);
                }
            }
        } else if let Some(peer) = peer.filter(|addr| addr.port() == 443) {
            let ip = peer.ip();
            if let Some(query) = fresh {
                let system = query.answer.iter().any(|a| a.ip() == ip);
                let built_in = matches!(ip, IpAddr::V4(v) if FRONTENDS.contains(&v));
                if system || built_in {
                    sample.ip = Some(ip);
                    sample.kind = if system { "normal" } else { "backup" };
                    sample.reason = if system {
                        "system"
                    } else {
                        fallback_reason(query.outcome)
                    };
                    sample.dns_ms = Some(query.elapsed.as_millis());
                }
            } else if let Some(previous) = last.as_ref().filter(|s| s.ip == Some(ip)) {
                // A pooled response renews connectivity, not its DNS timing.
                sample.ip = previous.ip;
                sample.kind = previous.kind;
                sample.reason = previous.reason;
                sample.dns_ms = previous.dns_ms;
            }
        }
        if sample.ip.is_some()
            && (last
                .as_ref()
                .is_some_and(|s| s.kind != sample.kind || s.ip != sample.ip)
                || (sample.kind == "backup" && last.is_none()))
        {
            sample.switch = Some((at, sample.reason));
        }
        *last = Some(sample);
    }

    pub fn snapshot(&self) -> Value {
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = last.as_ref() else {
            return json!({"state":"unknown"});
        };
        let stale = s.observed.elapsed() >= Duration::from_secs(120);
        json!({
            "state": if stale { "unknown" } else { s.kind },
            "reason": if stale { "stale" } else { s.reason },
            "maskedIp": if stale { None } else { s.ip.map(masked_ip) },
            "dnsMs": if stale { None } else { s.dns_ms },
            "atMs": s.at, "switchMs": s.switch.map(|v| v.0), "switchReason": s.switch.map(|v| v.1),
        })
    }

    #[cfg(windows)]
    pub fn webview_ip(&self) -> Option<std::net::Ipv4Addr> {
        let last = self.last.lock().ok()?;
        let s = last.as_ref()?;
        let IpAddr::V4(ip) = s.ip? else { return None };
        (s.observed.elapsed() < Duration::from_secs(60) && FRONTENDS.contains(&ip)).then_some(ip)
    }
}

// Mask the display copy only. Socket routing and the private WebView use the
// original peer, while the status endpoint never exports an unmasked address.
fn masked_ip(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            format!("{a}.{b}.***.***")
        }
        IpAddr::V6(v6) => {
            let [a, b, c, d, ..] = v6.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}:****:****:****:****")
        }
    }
}

fn fallback_reason(outcome: DnsOutcome) -> &'static str {
    match outcome {
        DnsOutcome::Timeout => "dnsTimeout",
        DnsOutcome::Failed => "dnsError",
        DnsOutcome::Empty => "dnsEmpty",
        DnsOutcome::System => "alternate",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(outcome: DnsOutcome) -> Resolution {
        Resolution {
            at: Instant::now(),
            outcome,
            elapsed: Duration::from_millis(12),
            answer: if outcome == DnsOutcome::System {
                vec![(FRONTENDS[0], 0).into()]
            } else {
                vec![]
            },
        }
    }

    #[test]
    fn only_confirmed_peers_can_show_dns_or_backup_and_pooled_responses_keep_the_route() {
        let monitor = Monitor::default();
        let start = Instant::now();
        assert_eq!(monitor.snapshot()["state"], "unknown");
        monitor.observe(
            start,
            Some((FRONTENDS[0], 443).into()),
            None,
            Some(lookup(DnsOutcome::System)),
        );
        assert_eq!(monitor.snapshot()["state"], "normal");
        assert!(monitor.snapshot()["switchMs"].is_null());
        let peer = Some((FRONTENDS[1], 443).into());
        monitor.observe(start, peer, None, Some(lookup(DnsOutcome::System)));
        let before = monitor.snapshot();
        assert_eq!(before["state"], "backup");
        assert_eq!(before["reason"], "alternate");
        assert!(before["switchMs"].is_number());
        monitor.observe(start, peer, None, None);
        assert_eq!(monitor.snapshot()["switchMs"], before["switchMs"]);
        assert_eq!(monitor.snapshot()["dnsMs"], 12);
        monitor.observe(start, peer, None, Some(lookup(DnsOutcome::Failed)));
        assert_eq!(monitor.snapshot()["reason"], "dnsError");
        monitor.observe(
            start,
            None,
            Some("connect"),
            Some(lookup(DnsOutcome::Timeout)),
        );
        assert_eq!(monitor.snapshot()["state"], "failed");
        assert!(monitor.snapshot()["maskedIp"].is_null());
        assert_eq!(monitor.snapshot()["reason"], "dnsTimeout");
    }

    #[test]
    fn network_snapshot_masks_v4_and_v6_but_keeps_private_webview_routing_intact() {
        let monitor = Monitor::default();
        let start = Instant::now();
        let ip = FRONTENDS[0];
        monitor.observe(
            start,
            Some((ip, 443).into()),
            None,
            Some(lookup(DnsOutcome::System)),
        );
        let snapshot = monitor.snapshot();
        let [a, b, ..] = ip.octets();
        assert_eq!(snapshot["maskedIp"], format!("{a}.{b}.***.***"));
        assert!(!snapshot.to_string().contains(&ip.to_string()));
        #[cfg(windows)]
        assert_eq!(monitor.webview_ip(), Some(ip));
        let ip: IpAddr = "2001:db8:cafe:beef::abcd".parse().unwrap();
        let mut query = lookup(DnsOutcome::System);
        query.answer = vec![SocketAddr::new(ip, 0)];
        monitor.observe(start, Some(SocketAddr::new(ip, 443)), None, Some(query));
        let snapshot = monitor.snapshot();
        assert_eq!(
            snapshot["maskedIp"],
            "2001:db8:cafe:beef:****:****:****:****"
        );
        assert!(!snapshot.to_string().contains("abcd"));
        assert_eq!(
            masked_ip("::ffff:192.0.2.3".parse().unwrap()),
            "192.0.***.***"
        );
    }

    #[test]
    fn proxy_and_stale_peers_are_not_exposed_as_current_site_addresses() {
        let monitor = Monitor::default();
        let start = Instant::now();
        let proxy = Some(([127, 0, 0, 1], 443).into());
        monitor.observe(start, proxy, None, Some(lookup(DnsOutcome::System)));
        assert_eq!(monitor.snapshot()["state"], "unknown");
        assert!(monitor.snapshot()["maskedIp"].is_null());
        monitor.observe(
            start,
            Some((FRONTENDS[0], 443).into()),
            None,
            Some(lookup(DnsOutcome::Empty)),
        );
        assert_eq!(monitor.snapshot()["reason"], "dnsEmpty");
        monitor.last.lock().unwrap().as_mut().unwrap().observed -= Duration::from_secs(125);
        assert_eq!(monitor.snapshot()["reason"], "stale");
        assert!(monitor.snapshot()["maskedIp"].is_null());
        #[cfg(windows)]
        assert!(monitor.webview_ip().is_none());
    }
}
