use crate::{
    ai_gateway::{
        config::{ProviderConfig, ProviderType},
        context::GatewayContext,
        handler,
        providers::openai_responses,
    },
    app_state::SharedState,
    remote_sessions::test_state,
};
use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::post,
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::mpsc;

const MODEL: &str = "gpt-6.3-astra";
const THREAD: &str = "019392e0-8253-7000-8100-000000001234";
const COMPACT: &str = "/v1/responses/compact";
const MAIN: &str = "/v1/responses";

fn headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("thread-id", THREAD.parse().unwrap());
    headers.insert("originator", "codex_desktop_rs".parse().unwrap());
    headers.insert(
        "x-codex-turn-metadata",
        json!({"thread_id":THREAD,"turn_id":uuid::Uuid::new_v4().to_string()})
            .to_string()
            .parse()
            .unwrap(),
    );
    headers
}

fn user() -> Value {
    json!({"type":"message","role":"user","content":[{"type":"input_text","text":"查阅并核对两份资料"}]})
}

fn request(history_len: usize) -> Value {
    let mut body = json!({
        "model":MODEL, "instructions":"请核对来源", "store":false, "stream":false,
        "prompt_cache_key":"cache", "reasoning":{"effort":"high"},
        "tools":[{"type":"function","name":"read","parameters":{"type":"object"}}],
        "input":[
            user(),
            {"type":"function_call","name":"read","arguments":"{}","call_id":"old"},
            {"type":"function_call_output","call_id":"old"},
            {"type":"function_call","name":"read","arguments":"{}","call_id":"live"},
            {"type":"function_call_output","call_id":"live","output":"latest result"}
        ]
    });
    body["input"][2]["output"] = Value::String("x".repeat(history_len));
    body
}

#[derive(Clone, Copy)]
enum Reply {
    Success,
    Unsupported(StatusCode),
    UnrelatedBadRequest,
    Oversized,
    Interrupted,
    Failed,
    Plain,
    Invalid,
    Rejected,
    Unchanged,
}

#[derive(Debug)]
struct Capture {
    path: String,
    stream: bool,
    bytes: usize,
    body: Value,
}

fn sse(kind: &str, response: Value) -> Response {
    let event = json!({"type":kind,"response":response});
    (
        [("content-type", "text/event-stream")],
        format!("event: {kind}\ndata: {event}\n\n"),
    )
        .into_response()
}

async fn reply(
    State((sender, mode)): State<(mpsc::UnboundedSender<Capture>, Reply)>,
    uri: Uri,
    headers: HeaderMap,
    body: Body,
) -> Response {
    // The real-size case only needs a byte count for the large prefix. Avoid
    // materializing another 80 MiB in the server or printing it on failures.
    let mut chunks = body.into_data_stream();
    let mut bytes = 0;
    let mut buf = Vec::new();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.unwrap();
        bytes += chunk.len();
        if bytes <= 128 * 1024 {
            buf.extend_from_slice(&chunk);
        }
    }
    let parsed = if bytes == buf.len() {
        serde_json::from_slice::<Value>(&buf).unwrap()
    } else {
        Value::Null
    };
    let stream = headers
        .get("accept")
        .is_some_and(|v| v == "text/event-stream");
    let reject = matches!(mode, Reply::Rejected) && parsed["input"][1]["type"] == "compaction";
    let unchanged = matches!(mode, Reply::Unchanged).then(|| parsed["input"].clone());
    sender
        .send(Capture {
            path: uri.path().into(),
            stream,
            bytes,
            body: parsed,
        })
        .unwrap();
    if uri.path() == MAIN && !stream {
        if reject {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error":{"code":"invalid_encrypted_content"}})),
            )
                .into_response();
        }
        return Json(json!({"id":"r1","object":"response","status":"completed","output":[]}))
            .into_response();
    }
    let compact = json!({"type":"compaction","encrypted_content":"opaque-compact"});
    if uri.path() == COMPACT {
        return Json(json!({
            "object":"response.compaction","id":"cmp_test","created_at":1_700_000_000,
            "output":[user(),compact]
        }))
        .into_response();
    }
    let output = match mode {
        Reply::Unsupported(status) => {
            return (
                status,
                Json(json!({"error":{"message":"Unknown input type: compaction_trigger"}})),
            )
                .into_response();
        }
        Reply::Oversized => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Reply::UnrelatedBadRequest => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error":{"message":"Unknown model"}})),
            )
                .into_response();
        }
        Reply::Interrupted => {
            return sse(
                "response.created",
                json!({
                    "id":"r1","object":"response","status":"in_progress","output":[compact]
                }),
            );
        }
        Reply::Failed => {
            return sse(
                "response.failed",
                json!({
                    "id":"r1","object":"response","status":"failed",
                    "error":{"message":"failed"},"output":[compact]
                }),
            );
        }
        Reply::Plain => json!([{"type":"message","role":"assistant","content":[
            {"type":"output_text","text":"普通回复不能替代压缩密文"}
        ]}]),
        Reply::Invalid => json!([user(),{"type":"compaction","encrypted_content":""}]),
        Reply::Unchanged => {
            let mut items = unchanged.unwrap();
            *items.as_array_mut().unwrap().last_mut().unwrap() = compact;
            items
        }
        _ => json!([user(), compact]),
    };
    sse(
        "response.completed",
        json!({
            "id":"r1","object":"response","status":"completed","output":output
        }),
    )
}

struct Fixture {
    state: SharedState,
    provider: ProviderConfig,
    rx: mpsc::UnboundedReceiver<Capture>,
    server: tokio::task::JoinHandle<()>,
    _dir: tempfile::TempDir,
}

impl Fixture {
    async fn new(mode: Reply) -> Self {
        let (_dir, state) = test_state();
        let (sender, rx) = mpsc::unbounded_channel();
        let app = Router::new()
            .route(COMPACT, post(reply))
            .route(MAIN, post(reply))
            .with_state((sender, mode));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let provider = ProviderConfig {
            name: "test-responses".into(),
            provider_type: ProviderType::OpenAiResponses,
            models: vec![MODEL.into()],
            api_key: "test".into(),
            base_url: format!("http://{address}/v1"),
            ..Default::default()
        };
        state.config.lock().await.ai_gateway.providers = vec![provider.clone()];
        Self {
            state,
            provider,
            rx,
            server,
            _dir,
        }
    }

    async fn send(&self, body: &Value) {
        let response = handler::handle_responses(
            State(self.state.clone()),
            headers(),
            serde_json::to_vec(body).unwrap().into(),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::OK);
    }

    fn next(&mut self, path: &str) -> Capture {
        let captured = self.rx.try_recv().expect("missing upstream request");
        assert_eq!(captured.path, path);
        captured
    }

    fn trigger(&mut self) -> Capture {
        let mut request = self.next(MAIN);
        assert!(request.stream);
        if !request.body.is_null() {
            assert_eq!(request.body["stream"], true);
            assert_eq!(request.body["store"], false);
            let last = request.body["input"].as_array_mut().unwrap().pop();
            assert_eq!(last, Some(json!({"type":"compaction_trigger"})));
        }
        request
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.server.abort();
    }
}

#[tokio::test]
async fn real_80_mib_request_compacts_before_the_first_forward_with_logging_off() {
    const SIZE: usize = 80 * 1024 * 1024;
    let mut fixture = Fixture::new(Reply::Success).await;
    let mut ctx = GatewayContext::extract(&headers(), Some("cache")).with_state(&fixture.state);
    ctx.watch_large_codex_requests = true;
    let response = openai_responses::passthrough(
        &reqwest::Client::builder().no_proxy().build().unwrap(),
        &ctx,
        request(SIZE),
        MODEL,
        &fixture.provider,
        None,
    )
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(fixture.trigger().bytes >= SIZE);
    let main = fixture.next(MAIN);
    assert!(main.bytes < 4096);
    assert_eq!(main.body["input"][1]["encrypted_content"], "opaque-compact");
    assert_eq!(main.body["input"][3]["output"], "latest result");
    assert!(fixture.rx.try_recv().is_err());
}

#[tokio::test]
async fn compacted_prefix_reused_across_turns_only_while_history_matches() {
    let mut fixture = Fixture::new(Reply::Success).await;
    fixture.state.ai_gateway_compaction.set_test_limit(4096);
    let mut body = request(8192);
    fixture.send(&body).await;
    let compact = fixture.trigger().body;
    assert_eq!(compact["model"], MODEL);
    assert_eq!(
        compact["input"].as_array().unwrap(),
        &body["input"].as_array().unwrap()[..3]
    );
    let mut expected = body.clone();
    expected["input"].as_array_mut().unwrap().splice(
        0..3,
        [
            user(),
            json!({"type":"compaction","encrypted_content":"opaque-compact"}),
        ],
    );
    assert_eq!(fixture.next(MAIN).body, expected);

    let next = json!({"type":"message","role":"user","content":"再核对一次"});
    body["input"].as_array_mut().unwrap().push(next.clone());
    expected["input"].as_array_mut().unwrap().push(next);
    fixture.send(&body).await;
    assert_eq!(fixture.next(MAIN).body, expected);
    assert!(fixture.rx.try_recv().is_err());

    let mut changed = request(8192);
    changed["input"][2]["output"] = Value::String("y".repeat(8192));
    fixture.send(&changed).await;
    let compact = fixture.trigger().body;
    assert_eq!(compact["input"][2], changed["input"][2]);
    assert_eq!(fixture.next(MAIN).body["input"][3], changed["input"][4]);
    assert!(fixture.rx.try_recv().is_err());
}

#[tokio::test]
async fn unsupported_trigger_falls_back_once_to_unary_compact_with_the_same_prefix() {
    for status in [StatusCode::BAD_REQUEST, StatusCode::UNPROCESSABLE_ENTITY] {
        let mut fixture = Fixture::new(Reply::Unsupported(status)).await;
        fixture.state.ai_gateway_compaction.set_test_limit(4096);
        let body = request(8192);
        fixture.send(&body).await;
        let trigger = fixture.trigger().body;
        let fallback = fixture.next(COMPACT);
        assert!(!fallback.stream);
        assert_ne!(fallback.body["stream"], true);
        assert_eq!(fallback.body["input"], trigger["input"]);
        let main = fixture.next(MAIN).body;
        assert_eq!(main["input"][1]["encrypted_content"], "opaque-compact");
        assert_eq!(main["input"][3], body["input"][4]);
        fixture.send(&body).await;
        assert_eq!(fixture.next(MAIN).body, main);
        assert!(fixture.rx.try_recv().is_err());
    }
}

#[tokio::test]
async fn failed_or_ineffective_trigger_preserves_input_and_cools_down_without_replay() {
    for mode in [
        Reply::UnrelatedBadRequest,
        Reply::Oversized,
        Reply::Interrupted,
        Reply::Failed,
        Reply::Plain,
        Reply::Invalid,
        Reply::Unchanged,
    ] {
        let mut fixture = Fixture::new(mode).await;
        fixture.state.ai_gateway_compaction.set_test_limit(4096);
        let body = request(8192);
        fixture.send(&body).await;
        fixture.trigger();
        assert_eq!(fixture.next(MAIN).body, body);
        fixture.send(&body).await;
        assert_eq!(fixture.next(MAIN).body, body);
        assert!(fixture.rx.try_recv().is_err());
    }
}

#[tokio::test]
async fn ciphertext_rejection_retries_with_the_original_history_and_invalidates_cache() {
    let mut fixture = Fixture::new(Reply::Rejected).await;
    fixture.state.ai_gateway_compaction.set_test_limit(4096);
    let body = request(8192);
    fixture.send(&body).await;
    fixture.trigger();
    assert_eq!(fixture.next(MAIN).body["input"][1]["type"], "compaction");
    assert_eq!(fixture.next(MAIN).body, body);
    fixture.send(&body).await;
    assert_eq!(fixture.next(MAIN).body, body);
    assert!(fixture.rx.try_recv().is_err());
}

#[tokio::test]
async fn growing_turn_compacts_again_using_the_previous_window_and_keeps_parallel_tools_together() {
    let mut fixture = Fixture::new(Reply::Success).await;
    fixture.state.ai_gateway_compaction.set_test_limit(4096);
    let mut body = request(8192);
    fixture.send(&body).await;
    fixture.trigger();
    let first = fixture.next(MAIN).body;
    // A large result arrives in a later step. Keep the two live calls in order.
    let input = body["input"].as_array_mut().unwrap();
    input.extend([
        json!({"type":"function_call","name":"read","call_id":"next","arguments":"{}"}),
        json!({"type":"function_call_output","call_id":"next","output":"m".repeat(8192)}),
        json!({"type":"reasoning","summary":[]}),
        json!({"type":"function_call","name":"read","call_id":"a","arguments":"{}"}),
        json!({"type":"function_call","name":"read","call_id":"b","arguments":"{}"}),
        json!({"type":"function_call_output","call_id":"b","output":"two"}),
        json!({"type":"function_call_output","call_id":"a","output":"one"}),
    ]);
    fixture.send(&body).await;
    let compact = fixture.trigger().body;
    assert_eq!(
        &compact["input"].as_array().unwrap()[..4],
        first["input"].as_array().unwrap()
    );
    assert_eq!(compact["input"][5], body["input"][6]);
    let main = fixture.next(MAIN).body;
    assert_eq!(
        &main["input"].as_array().unwrap()[2..],
        &body["input"].as_array().unwrap()[7..]
    );
    body["input"].as_array_mut().unwrap().pop();
    fixture.send(&body).await;
    assert_eq!(fixture.next(MAIN).body, body);
    assert!(fixture.rx.try_recv().is_err());
}

#[tokio::test]
async fn changing_thread_model_or_account_does_not_reuse_any_previous_window() {
    let mut fixture = Fixture::new(Reply::Success).await;
    fixture.state.ai_gateway_compaction.set_test_limit(4096);
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let mut ctx = GatewayContext::extract(&headers(), Some("cache")).with_state(&fixture.state);
    ctx.watch_large_codex_requests = true;
    let mut provider = fixture.provider.clone();
    let mut model = MODEL;
    for step in 0..4 {
        match step {
            1 => {
                ctx.thread_id = Some(uuid::Uuid::new_v4().to_string());
                ctx.upstream_headers.remove("x-codex-turn-metadata");
            }
            2 => model = "another-model",
            3 => provider.api_key = "second-test-channel".into(),
            _ => {}
        }
        openai_responses::passthrough(&client, &ctx, request(8192), model, &provider, None)
            .await
            .unwrap();
        fixture.trigger();
        fixture.next(MAIN);
    }
    assert!(fixture.rx.try_recv().is_err());
}

#[tokio::test]
async fn small_requests_and_disabling_auto_compact_bypass_compaction_and_cache() {
    let mut fixture = Fixture::new(Reply::Success).await;
    fixture.state.ai_gateway_compaction.set_test_limit(4096);
    let small = request(32);
    fixture.send(&small).await;
    assert_eq!(fixture.next(MAIN).body, small);
    let large = request(8192);
    fixture.send(&large).await;
    fixture.trigger();
    fixture.next(MAIN);
    fixture
        .state
        .config
        .lock()
        .await
        .ai_gateway
        .codex_auto_compact_large_requests = false;
    fixture.send(&large).await;
    assert_eq!(fixture.next(MAIN).body, large);
    assert!(fixture.rx.try_recv().is_err());
}

// Run this test alone in a fresh process. The caller supplies an explicitly
// authorized HTTPS endpoint and a synthetic request over an anonymous pipe.
// Never look up credentials here or echo the fixture or upstream errors.
#[tokio::test]
#[ignore = "requires an authorized live fixture on stdin"]
async fn live_synthetic_window_through_responses_handler() {
    use crate::ai_gateway::gmclaw_stream::{self, Protocol};
    use std::io::Read;
    assert_eq!(std::env::var("HUB_LIVE_COMPACT_STDIN").as_deref(), Ok("1"));
    let mut buf = Vec::new();
    std::io::stdin()
        .take(100 * 1024 * 1024)
        .read_to_end(&mut buf)
        .unwrap();
    let mut fixture: Value = serde_json::from_slice(&buf).ok().expect("fixture");
    drop(buf);
    let base_url = fixture["url"].as_str().unwrap();
    assert!(base_url.starts_with("https://"));
    let (_dir, state) = test_state();
    {
        let mut cfg = state.config.lock().await;
        cfg.outbound_proxy.mode = crate::config::OutboundProxyMode::Direct;
        crate::outbound_http::init(&cfg.outbound_proxy, None).unwrap();
        cfg.ai_gateway.enabled = true;
        cfg.ai_gateway.request_logging_enabled = true;
        cfg.ai_gateway.request_log_details_enabled = false;
        cfg.ai_gateway.providers = vec![ProviderConfig {
            name: "probe".into(),
            provider_type: ProviderType::OpenAiResponses,
            base_url: base_url.into(),
            api_key: fixture["key"].as_str().unwrap().into(),
            models: vec![fixture["body"]["model"].as_str().unwrap().into()],
            timeout_secs: fixture["timeout"].as_u64().unwrap_or_default().max(120),
            ..Default::default()
        }];
    }
    let mut body = fixture["body"].take();
    let expected = fixture["expected"].as_str().unwrap();
    assert!(!expected.is_empty());
    for step in 1..=2 {
        let raw = serde_json::to_vec(&body).unwrap();
        let original = raw.len();
        assert!(original >= super::LIMIT);
        let start = std::time::Instant::now();
        let response = handler::handle_responses(State(state.clone()), headers(), raw.into())
            .await
            .into_response();
        let events = state.events.lock().await;
        let hits = events
            .iter()
            .filter(|e| e.kind == "codex_request_compacted" && e.message.contains("对话接口"))
            .count();
        let skipped = events
            .iter()
            .filter(|e| e.kind == "codex_request_compact_skipped")
            .count();
        drop(events);
        let logged = state.ai_gateway_request_logs.list_recent(1).unwrap();
        let sent = logged
            .first()
            .and_then(|log| log.upstream_request_body_bytes)
            .unwrap_or(0);
        println!(
            "HUB_CHECK step={step} http={} original={original} sent={sent} hits={hits} skipped={skipped}",
            response.status().as_u16()
        );
        assert_eq!(response.status(), StatusCode::OK);
        let (parts, body_stream) = response.into_parts();
        let result = gmclaw_stream::collect(
            body_stream.into_data_stream(),
            &parts.headers,
            Protocol::Responses,
            "probe",
            gmclaw_stream::deadline(120),
        )
        .await
        .ok()
        .expect("completed response");
        let answer: String = result["output"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["type"] == "message")
            .flat_map(|item| item["content"].as_array().into_iter().flatten())
            .filter(|part| part["type"] == "output_text")
            .filter_map(|part| part["text"].as_str())
            .collect();
        let exact = answer.trim() == expected;
        let done = result["status"] == "completed";
        println!(
            "HUB_RESULT step={step} exact={exact} done={done} elapsed_ms={}",
            start.elapsed().as_millis()
        );
        assert!(exact && done && hits == 1 && skipped == 0 && sent > 0 && sent < original as i64);
        body["input"].as_array_mut().unwrap().push(json!({"type":"message","role":"user","content":"Recall the earlier parcel ticket. Output only its exact value."}));
    }
}
