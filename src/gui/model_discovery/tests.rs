use super::*;
use crate::gui::{ProviderConfig, normalize_optional_url, normalize_provider_models_url};
use std::io::{Read, Write};

const MODELS: &str = r#"{"data":[{"id":"test-model"}]}"#;

fn reply(status: u16, body: &str, headers: &str) -> String {
    format!(
        "HTTP/1.1 {status} Test\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn catalog_server(responses: Vec<String>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let thread = std::thread::spawn(move || {
        let mut paths = Vec::new();
        for response in responses {
            let (mut connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut request = Vec::new();
            let mut bytes = [0; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let read = connection.read(&mut bytes).unwrap();
                assert!(read > 0 && request.len() < 8192);
                request.extend_from_slice(&bytes[..read]);
            }
            paths.push(
                String::from_utf8_lossy(&request)
                    .lines()
                    .next()
                    .unwrap()
                    .to_owned(),
            );
            connection.write_all(response.as_bytes()).unwrap();
        }
        paths
    });
    (url, thread)
}

fn fetch(base: &str, list: Option<&str>) -> Result<(Vec<String>, String), String> {
    let client = Client::builder()
        .no_proxy()
        .retry(reqwest::retry::never())
        .build()
        .unwrap();
    discover(
        &client,
        base,
        model_list_candidates(base, list, &[]),
        "synthetic-key",
        Duration::from_secs(3),
    )
}

#[test]
fn discovery_uses_original_then_v1_and_returns_only_verified_base() {
    let (url, server) = catalog_server(vec![reply(404, "", ""), reply(200, MODELS, "")]);
    let (models, corrected) = fetch(&url, None).unwrap();
    assert_eq!(models, ["test-model"]);
    assert_eq!(corrected, format!("{url}/v1"));
    assert_eq!(
        server.join().unwrap(),
        ["GET /models HTTP/1.1", "GET /v1/models HTTP/1.1"]
    );
    let (url, server) = catalog_server(vec![reply(200, MODELS, "")]);
    let (_, retained) = fetch(&url, None).unwrap();
    assert_eq!(retained, url);
    assert_eq!(server.join().unwrap().len(), 1);
}

#[test]
fn discovery_failure_keeps_the_original_error() {
    let (url, server) = catalog_server(vec![reply(404, "", ""), reply(401, "", "")]);
    let error = fetch(&url, None).unwrap_err();
    assert!(error.starts_with(&format!("{url}/models: HTTP 404")));
    assert!(!error.contains("HTTP 401"));
    assert_eq!(server.join().unwrap().len(), 2);
}

#[test]
fn interrupted_or_transient_requests_retry_the_same_query_only_once() {
    for first in [
        String::new(),
        "HTTP/1.1 200 Test\r\nContent-Length: 64\r\n\r\n{".to_owned(),
        reply(503, "", ""),
        reply(429, "", "Retry-After: 0\r\n"),
    ] {
        let (url, server) = catalog_server(vec![first, reply(200, MODELS, "")]);
        let list = format!("{url}/v4/models?region=cn&lang=en");
        let (models, retained) = fetch(&url, Some(&list)).unwrap();
        assert_eq!(models, ["test-model"]);
        assert_eq!(retained, url);
        assert_eq!(
            server.join().unwrap(),
            ["GET /v4/models?region=cn&lang=en HTTP/1.1"; 2]
        );
    }
}

#[test]
fn do_not_repeat_denied_empty_invalid_or_over_budget_responses() {
    for first in [
        reply(401, "synthetic-key", ""),
        reply(403, "", ""),
        reply(404, "", ""),
        reply(429, "", "Retry-After: 60\r\n"),
        reply(200, "[]", ""),
        reply(200, "not json", ""),
    ] {
        let (url, server) = catalog_server(vec![first, reply(200, MODELS, "")]);
        let list = format!("{url}/v4/models");
        assert!(fetch(&url, Some(&list)).is_ok());
        assert_eq!(
            server.join().unwrap(),
            ["GET /v4/models HTTP/1.1", "GET /models HTTP/1.1"]
        );
    }
}

#[test]
fn errors_never_echo_credentials_and_failed_retries_move_to_next_path() {
    let (url, server) = catalog_server(vec![
        reply(502, "synthetic-key", ""),
        reply(502, "synthetic-key", ""),
        reply(403, "", ""),
    ]);
    let base = format!("{url}/api/v3");
    let list = format!(
        "{}/v4/models?key=synthetic-query#secret",
        url.replace("://", "://user:synthetic-password@")
    );
    let error = fetch(&base, Some(&list)).unwrap_err();
    assert_eq!(error, format!("{url}: HTTP 502 Bad Gateway"));
    let paths = server.join().unwrap();
    assert_eq!(paths[0], paths[1]);
    assert_eq!(paths[2], "GET /api/v3/models HTTP/1.1");
}

#[test]
fn redirected_catalog_does_not_rewrite_the_base() {
    let (url, server) = catalog_server(vec![
        reply(404, "", ""),
        reply(302, "", "Location: /actual\r\n"),
        reply(200, MODELS, ""),
    ]);
    assert_eq!(fetch(&url, None).unwrap().1, url);
    assert_eq!(
        server.join().unwrap().last().unwrap(),
        "GET /actual HTTP/1.1"
    );
}

#[test]
fn model_list_named_paths_and_queries_survive_normalization() {
    let base = "https://gateway.invalid/api/v3";
    let catalog = "https://catalog.invalid/v4/models?region=cn&target=a%2Fb/";
    let normalized = normalize_optional_url(Some(catalog)).unwrap();
    assert_eq!(normalized, catalog);
    let choices = model_list_candidates(base, Some(&normalized), &[]);
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].url, catalog);
    assert_eq!(choices[1].url, format!("{base}/models"));
    assert!(choices.iter().all(|item| item.normalized_base_url == base));
    let root = "https://catalog.invalid/v4/?region=cn&target=a%2Fb/";
    assert_eq!(model_list_candidates(base, Some(root), &[])[0].url, catalog);
}

#[test]
fn explicit_catalog_success_does_not_guess_the_conversation_base() {
    let provider = normalize_provider_models_url(ProviderConfig {
        base_url: "https://example.invalid/proxy".into(),
        models_url: Some("https://example.invalid/proxy/v1/models".into()),
        ..Default::default()
    });
    assert!(provider.models_url.is_some());
    let candidates = model_list_candidates(
        "https://example.invalid/proxy",
        Some("https://catalog.invalid/v1/models"),
        &[],
    );
    assert_eq!(
        candidates[0].normalized_base_url,
        "https://example.invalid/proxy"
    );
    let candidates = model_list_candidates("https://example.invalid/v2", None, &[]);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].url, "https://example.invalid/v2/models");
}
