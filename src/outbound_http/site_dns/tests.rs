use super::*;
use std::future::{pending, ready};

async fn addresses<I: Iterator<Item = SocketAddr> + Send + 'static>(
    host: &str,
    state: &Mutex<SiteState>,
    lookup: impl Future<Output = io::Result<I>>,
) -> io::Result<Addrs> {
    lookup_addresses(host, state, lookup, None).await
}

fn failed() -> io::Result<std::vec::IntoIter<SocketAddr>> {
    Err(io::ErrorKind::NotFound.into())
}

fn answer(ips: &[Ipv4Addr]) -> io::Result<std::vec::IntoIter<SocketAddr>> {
    Ok(ips
        .iter()
        .map(|ip| (*ip, 0).into())
        .collect::<Vec<_>>()
        .into_iter())
}

#[tokio::test]
async fn monitoring_is_pool_local_and_preserves_backoff_reason() {
    let state = state();
    let observer = ObservedResolver::default();
    let _ = lookup_addresses(HOST, &state, ready(failed()), Some(&observer))
        .await
        .unwrap();
    assert_eq!(observer.latest().unwrap().outcome, DnsOutcome::Failed);
    let second = ObservedResolver::default();
    assert!(second.latest().is_none());
    let _ = lookup_addresses(HOST, &state, ready(answer(&FRONTENDS)), Some(&second))
        .await
        .unwrap();
    assert_eq!(second.latest().unwrap().outcome, DnsOutcome::Failed);
    assert_eq!(
        second.latest().unwrap().elapsed,
        observer.latest().unwrap().elapsed
    );
}

#[tokio::test]
async fn only_the_official_host_gets_alternate_addresses() {
    let state = state();
    assert_eq!(crate::desktop::squad::ORIGIN, format!("https://{HOST}"));
    for host in [
        "yc99.space",
        "api.tiancai.yc99.space",
        "tiancai.yc99.space.example",
        "localhost",
    ] {
        assert!(addresses(host, &state, ready(failed())).await.is_err());
        let result = addresses(host, &state, ready(answer(&[Ipv4Addr::LOCALHOST])))
            .await
            .unwrap();
        assert!(result.eq(answer(&[Ipv4Addr::LOCALHOST]).unwrap()));
    }
    let preferred = [FRONTENDS[1], FRONTENDS[1]];
    let resolved = addresses("TIANCAI.YC99.SPACE", &state, ready(answer(&preferred)))
        .await
        .unwrap();
    assert!(resolved.eq(answer(&[FRONTENDS[1], FRONTENDS[0]]).unwrap()));
}

#[tokio::test]
async fn concurrent_callers_share_one_answer_but_later_lookups_can_change_nodes() {
    let state = state();
    let lookup = async {
        tokio::task::yield_now().await;
        answer(&[FRONTENDS[1]])
    };
    let (first, other) = tokio::join!(
        biased;
        addresses(HOST, &state, lookup),
        addresses(HOST, &state, ready(answer(&[Ipv4Addr::LOCALHOST])))
    );
    assert!(first.unwrap().eq(other.unwrap()));
    let mut later = addresses(HOST, &state, ready(answer(&[FRONTENDS[0]])))
        .await
        .unwrap();
    assert_eq!(later.next(), Some((FRONTENDS[0], 0).into()));
}

#[tokio::test]
async fn blank_dns_answers_use_only_the_two_published_addresses() {
    for ips in [&[][..], &[Ipv4Addr::UNSPECIFIED][..]] {
        let mut addrs = addresses(HOST, &state(), ready(answer(ips)))
            .await
            .unwrap()
            .collect::<Vec<_>>();
        addrs.sort();
        assert!(addrs.into_iter().eq(answer(&FRONTENDS).unwrap()));
    }
}

#[tokio::test]
async fn unavailable_dns_is_bounded_and_recovers_after_backoff() {
    let mut state = state();
    let slow = pending::<io::Result<std::vec::IntoIter<SocketAddr>>>();
    let first = timeout(Duration::from_secs(2), addresses(HOST, &state, slow))
        .await
        .unwrap()
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(first.len(), 2);
    for addr in answer(&FRONTENDS).unwrap() {
        assert!(first.contains(&addr));
    }
    let cached = addresses(HOST, &state, ready(answer(&[Ipv4Addr::LOCALHOST])))
        .await
        .unwrap();
    assert!(cached.eq(first.into_iter().rev()));
    state.get_mut().valid_until = Instant::now() - RETRY_AFTER;
    let new = Ipv4Addr::new(192, 0, 2, 100);
    let result = addresses(HOST, &state, ready(answer(&[new])))
        .await
        .unwrap();
    assert_eq!(result.into_iter().next(), Some((new, 0).into()));
    assert!(state.get_mut().valid_until <= Instant::now());
}

#[tokio::test]
async fn fails_over_before_tls_and_sends_the_post_once_with_original_authority() {
    use axum::{Router, http::HeaderMap, routing::post};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let _ = rustls::crypto::ring::default_provider().install_default();
    let rcgen::CertifiedKey { cert, key_pair } =
        rcgen::generate_simple_self_signed(vec![HOST.to_owned()]).unwrap();
    let tls = axum_server::tls_rustls::RustlsConfig::from_pem(
        cert.pem().into_bytes(),
        key_pair.serialize_pem().into_bytes(),
    )
    .await
    .unwrap();
    let origin = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    origin.set_nonblocking(true).unwrap();
    let port = origin.local_addr().unwrap().port();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let app = Router::new().route(
        "/write",
        post(move |headers: HeaderMap| async move {
            count.fetch_add(1, Ordering::Relaxed);
            (
                reqwest::StatusCode::SERVICE_UNAVAILABLE,
                headers["host"].to_str().unwrap().to_owned(),
            )
        }),
    );
    let server =
        tokio::spawn(axum_server::from_tcp_rustls(origin, tls).serve(app.into_make_service()));
    // Exercise the connector with the two fallback slots redirected only to loopback.
    let local: Vec<_> = addresses(HOST, &state(), ready(failed()))
        .await
        .unwrap()
        .enumerate()
        .map(|(i, addr)| SocketAddr::from(([127, 0, 0, if i == 0 { 2 } else { 1 }], addr.port())))
        .collect();
    let proxy = crate::config::OutboundProxyConfig {
        mode: crate::config::OutboundProxyMode::Direct,
        url: String::new(),
    };
    let client = crate::outbound_http::apply_async_proxy(reqwest::Client::builder(), &proxy, None)
        .unwrap()
        .resolve_to_addrs(HOST, &local)
        .add_root_certificate(reqwest::Certificate::from_pem(cert.pem().as_bytes()).unwrap())
        .http1_only()
        .timeout(Duration::from_secs(6))
        .build()
        .unwrap();
    let response = client
        .post(format!("https://{HOST}:{port}/write"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.text().await.unwrap(), format!("{HOST}:{port}"));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    server.abort();
}
