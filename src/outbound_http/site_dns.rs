//! Only the two main-site frontends are interchangeable. The URL, TLS identity,
//! proxy selection and HTTP request all stay with reqwest.
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, LazyLock, Mutex as SyncMutex},
    time::{Duration, Instant},
};
use tokio::{net::lookup_host, sync::Mutex, time::timeout};

pub(crate) const HOST: &str = "tiancai.yc99.space";
pub(crate) const FRONTENDS: [Ipv4Addr; 2] = [
    Ipv4Addr::new(104, 224, 169, 169),
    Ipv4Addr::new(199, 168, 139, 97),
];
const DNS_BUDGET: Duration = Duration::from_millis(600);
const RETRY_AFTER: Duration = Duration::from_secs(10);

pub(super) struct SiteResolver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DnsOutcome {
    System,
    Timeout,
    Failed,
    Empty,
}

#[derive(Clone)]
pub(crate) struct Resolution {
    pub at: Instant,
    pub outcome: DnsOutcome,
    pub elapsed: Duration,
    pub answer: Vec<SocketAddr>,
}

/// A separate observer for one client pool, sharing the process-wide lookup
/// and backoff. Queries from the model gateway cannot overwrite this sample.
#[derive(Clone, Default)]
pub(crate) struct ObservedResolver(Arc<SyncMutex<Option<Resolution>>>);

impl ObservedResolver {
    pub fn latest(&self) -> Option<Resolution> {
        self.0.lock().ok()?.clone()
    }
}

struct SiteState {
    valid_until: Instant,
    answer: Vec<SocketAddr>,
    reverse: bool,
    outcome: DnsOutcome,
    elapsed: Duration,
}

fn state() -> Mutex<SiteState> {
    Mutex::new(SiteState {
        valid_until: Instant::now(),
        answer: Vec::new(),
        reverse: rand::random(),
        outcome: DnsOutcome::Empty,
        elapsed: Duration::ZERO,
    })
}

impl Resolve for SiteResolver {
    fn resolve(&self, name: Name) -> Resolving {
        resolve_host(name, None)
    }
}

impl Resolve for ObservedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        resolve_host(name, Some(self.clone()))
    }
}

fn resolve_host(name: Name, observer: Option<ObservedResolver>) -> Resolving {
    static SITE: LazyLock<Mutex<SiteState>> = LazyLock::new(state);
    Box::pin(async move {
        let host = name.as_str();
        Ok(lookup_addresses(
            host,
            &SITE,
            lookup_host((host.to_owned(), 0)),
            observer.as_ref(),
        )
        .await?)
    })
}

async fn lookup_addresses<I: Iterator<Item = SocketAddr> + Send + 'static>(
    host: &str,
    state: &Mutex<SiteState>,
    lookup: impl Future<Output = io::Result<I>>,
    observer: Option<&ObservedResolver>,
) -> io::Result<Addrs> {
    if !host.eq_ignore_ascii_case(HOST) {
        return Ok(Box::new(lookup.await?));
    }
    // Share an in-flight answer with callers already waiting for it, but let
    // the OS own the positive DNS TTL and the site's normal load balancing.
    let requested = Instant::now();
    let mut state = state.lock().await;
    if requested >= state.valid_until {
        state.answer.clear();
        let start = Instant::now();
        state.outcome = match timeout(DNS_BUDGET, lookup).await {
            Err(_) => DnsOutcome::Timeout,
            Ok(Err(_)) => DnsOutcome::Failed,
            Ok(Ok(answer)) => {
                for address in answer {
                    if !address.ip().is_unspecified() && !state.answer.contains(&address) {
                        state.answer.push(address);
                    }
                }
                if state.answer.is_empty() {
                    DnsOutcome::Empty
                } else {
                    DnsOutcome::System
                }
            }
        };
        state.elapsed = start.elapsed();
        state.valid_until = Instant::now();
        if state.answer.is_empty() {
            state.valid_until += RETRY_AFTER;
            tracing::info!(target: "codexhub::network", "主站 DNS 无可用结果，使用两个内置入口");
        }
    }
    if let Some(observer) = observer
        && let Ok(mut latest) = observer.0.lock()
    {
        *latest = Some(Resolution {
            at: Instant::now(),
            outcome: state.outcome,
            elapsed: state.elapsed,
            answer: state.answer.clone(),
        });
    }
    // Keep the DNS order, including new addresses. Alternate the first
    // fallback on fresh connections, without pinning every Hub to one node.
    let mut addresses = state.answer.clone();
    let mut fallback = FRONTENDS;
    if addresses.is_empty() {
        state.reverse = !state.reverse;
        if state.reverse {
            fallback.reverse();
        }
    }
    for ip in fallback {
        let address = SocketAddr::from((ip, 0));
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    Ok(Box::new(addresses.into_iter()))
}

#[cfg(test)]
mod tests;
