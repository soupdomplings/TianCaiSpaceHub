//! Preflight for Codex HTTP Responses. Only a confirmed, smaller upstream
//! window replaces an exact prefix of the wire request. Never edit the client.
use super::{
    chatgpt_auth,
    config::{ProviderConfig, provider_route_id},
    context::GatewayContext,
    gmclaw_stream::{Decoder, Protocol},
};
use crate::app_state::SharedState;
use axum::{
    body::Bytes,
    http::{HeaderValue, header},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::Mutex as AsyncMutex;

const LIMIT: usize = 80 * 1024 * 1024;
const MAX_RESULT: usize = 24 * 1024 * 1024;
const MAX_SESSIONS: usize = 8;
const EXPIRE: Duration = Duration::from_secs(30 * 60);
const COOLDOWN: Duration = Duration::from_secs(5 * 60);

type Fingerprint = [u8; 32];
type Slot = Arc<AsyncMutex<History>>;

#[derive(Default)]
pub(crate) struct Cache {
    sessions: Mutex<HashMap<Fingerprint, (Instant, Slot)>>,
    #[cfg(test)]
    limit: std::sync::atomic::AtomicUsize,
}

impl Cache {
    #[cfg(test)]
    fn set_test_limit(&self, n: usize) {
        self.limit.store(n, std::sync::atomic::Ordering::Relaxed);
    }

    fn limit(&self) -> usize {
        #[cfg(test)]
        {
            let n = self.limit.load(std::sync::atomic::Ordering::Relaxed);
            if n > 0 {
                return n;
            }
        }
        LIMIT
    }

    fn slot(&self, key: Fingerprint) -> Option<Slot> {
        let mut cache = self.sessions.lock().ok()?;
        cache.retain(|_, (used, slot)| used.elapsed() < EXPIRE || Arc::strong_count(slot) > 1);
        if !cache.contains_key(&key) && cache.len() >= MAX_SESSIONS {
            let oldest = *cache
                .iter()
                .filter(|(_, (_, slot))| Arc::strong_count(slot) == 1)
                .min_by_key(|(_, (used, _))| *used)?
                .0;
            cache.remove(&oldest);
        }
        let (used, slot) = cache
            .entry(key)
            .or_insert_with(|| (Instant::now(), Slot::default()));
        *used = Instant::now();
        Some(slot.clone())
    }
}

#[derive(Default)]
struct History {
    window: Option<Window>,
    failed: Option<Instant>,
    standalone_only: bool,
}

struct Window {
    count: usize,
    signature: Fingerprint,
    output: Vec<Value>,
}

pub(crate) struct Applied {
    pub(super) bytes: Bytes,
    slot: Slot,
    signature: Fingerprint,
}

impl Applied {
    // An upstream can return a window but reject its ciphertext on /responses.
    pub(super) async fn rejected(self) {
        let mut history = self.slot.lock().await;
        if history
            .window
            .as_ref()
            .is_some_and(|w| w.signature == self.signature)
        {
            history.window = None;
            history.failed = Some(Instant::now());
        }
    }
}

fn scope(ctx: &GatewayContext, provider: &ProviderConfig, body: &Value) -> Option<Fingerprint> {
    if !provider.provider_type.is_openai()
        || provider.is_client_reserved()
        || provider.tiangong_builtin.is_some()
        || provider.workbuddy_builtin.is_some()
        || !body["previous_response_id"].is_null()
        || !body["conversation"].is_null()
        || !body["context_management"].is_null()
    {
        return None;
    }
    let headers = &ctx.upstream_headers;
    let meta = headers
        .get("x-codex-turn-metadata")
        .map(|v| serde_json::from_slice::<Value>(v.as_bytes()))
        .transpose()
        .ok()?;
    if ctx.window_id.is_none()
        && meta.is_none()
        && !headers
            .get("originator")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.eq_ignore_ascii_case("codex_desktop_rs"))
    {
        return None;
    }
    let in_meta = meta
        .as_ref()
        .and_then(|m| m.get("thread_id").or_else(|| m.get("threadId")))
        .and_then(Value::as_str);
    let thread = ctx.thread_id.as_deref().or(in_meta)?.trim();
    if thread.is_empty() || in_meta.is_some_and(|other| other != thread) {
        return None;
    }
    // Only the digest, never credentials or an arbitrary prompt-cache key,
    // identifies a session. Different project/organization headers isolate it too.
    fingerprint(&(
        thread,
        provider_route_id(provider),
        &provider.base_url,
        &provider.api_key,
        &provider.chatgpt_auth_id,
        &body["model"],
        &body["instructions"],
        &body["tools"],
        headers.get("openai-organization").map(|h| h.as_bytes()),
        headers.get("openai-project").map(|h| h.as_bytes()),
    ))
}

fn fingerprint<T: Serialize + ?Sized>(value: &T) -> Option<Fingerprint> {
    let mut hash = Sha256::new();
    serde_json::to_writer(&mut hash, value).ok()?;
    Some(hash.finalize().into())
}

// Split only at a complete step. Parallel calls and their interleaved results
// form one group. Keep any reasoning immediately preceding the newest group.
fn split_history(input: &[Value]) -> Option<usize> {
    let mut open = HashSet::new();
    let mut start = 0;
    let mut ids = HashSet::new();
    for (i, item) in input.iter().enumerate() {
        let kind = item["type"].as_str().unwrap_or("message");
        if !item.is_object()
            || matches!(
                kind,
                "compaction_trigger"
                    | "configuration_update"
                    | "item_reference"
                    | "mcp_approval_request"
                    | "mcp_approval_response"
            )
        {
            return None;
        }
        if let Some(call) = kind.strip_suffix("_call_output") {
            let id = item["call_id"].as_str()?;
            if !open.remove(&(call, id)) {
                return None;
            }
        } else if let Some(call) = kind.strip_suffix("_call")
            && item.get("call_id").is_some()
        {
            let id = item["call_id"].as_str()?;
            if id.is_empty() || !ids.insert(id) {
                return None;
            }
            if open.is_empty() {
                start = i;
            }
            open.insert((call, id));
        } else if kind == "message" && item["role"] == "user" && open.is_empty() {
            start = i;
        } else if matches!(
            kind,
            "function_call"
                | "custom_tool_call"
                | "computer_call"
                | "local_shell_call"
                | "shell_call"
                | "apply_patch_call"
        ) {
            return None;
        }
    }
    if !open.is_empty() {
        return None;
    }
    while start > 0
        && (input[start - 1]["type"] == "reasoning" || input[start - 1]["phase"] == "commentary")
    {
        start -= 1;
    }
    (start > 0).then_some(start)
}

#[derive(Serialize)]
struct Payload<'a> {
    #[serde(flatten)]
    settings: BTreeMap<&'a str, &'a Value>,
    input: Vec<&'a Value>,
}

// Borrow the existing items so even an 80+ MiB input never needs a second
// full JSON tree. The original body remains available for clean fallback.
fn payload<'a>(
    body: &'a Value,
    window: Option<&'a Window>,
    end: usize,
    compact: bool,
) -> Option<Payload<'a>> {
    let settings = body
        .as_object()?
        .iter()
        .filter_map(|(k, v)| {
            let key = k.as_str();
            let keep = if compact {
                matches!(
                    key,
                    "model"
                        | "instructions"
                        | "prompt_cache_key"
                        | "tools"
                        | "reasoning"
                        | "image"
                        | "service_tier"
                )
            } else {
                key != "input"
            };
            keep.then_some((key, v))
        })
        .collect();
    let mut items = Vec::new();
    let mut start = 0;
    if let Some(w) = window {
        start = w.count;
        items.extend(w.output.iter());
    }
    items.extend(body["input"].as_array()?.get(start..end)?);
    Some(Payload {
        settings,
        input: items,
    })
}

fn encode(body: &Value, window: &Window) -> Option<Bytes> {
    let payload = payload(body, Some(window), body["input"].as_array()?.len(), false)?;
    serde_json::to_vec(&payload).ok().map(Bytes::from)
}

#[derive(Debug)]
enum Failure {
    Status(u16),
    Network,
    Invalid,
    TooLarge,
    NotSmaller,
}

// A transport error or a reply with no compaction item is not evidence that
// it is safe to send the history a second time. Only retry explicit rejection.
async fn rejects_trigger(mut response: reqwest::Response) -> bool {
    if !matches!(response.status().as_u16(), 400 | 422) {
        return false;
    }
    let mut buf = Vec::new();
    loop {
        let chunk = match response.chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(_) => return false,
        };
        if buf.len() + chunk.len() > 16 * 1024 {
            return false;
        }
        buf.extend_from_slice(&chunk);
    }
    let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
    text.contains("compaction_trigger")
        && [
            "unsupported",
            "not supported",
            "unknown",
            "unrecognized",
            "invalid value",
            "invalid type",
            "not allowed",
            "不支持",
            "未知",
        ]
        .iter()
        .any(|word| text.contains(word))
}

async fn read_window(
    mut response: reqwest::Response,
    standalone: bool,
) -> Result<Vec<Value>, Failure> {
    if !response.status().is_success() {
        return Err(Failure::Status(response.status().as_u16()));
    }
    let mut buf = Vec::new();
    let mut size = 0;
    let mut decoder = Decoder::new(Protocol::Responses, true);
    let mut result = loop {
        let Some(chunk) = response.chunk().await.map_err(|_| Failure::Network)? else {
            if standalone {
                break serde_json::from_slice(&buf).map_err(|_| Failure::Invalid)?;
            }
            break decoder.finish("compaction").map_err(|_| Failure::Invalid)?;
        };
        size += chunk.len();
        if size > MAX_RESULT {
            return Err(Failure::TooLarge);
        }
        if standalone {
            buf.extend_from_slice(&chunk);
        } else if let Some(value) = decoder
            .push(&chunk, "compaction")
            .map_err(|_| Failure::Invalid)?
        {
            break value;
        }
    };
    let valid = if standalone {
        result["object"] == "response.compaction"
            && matches!(result["status"].as_str(), None | Some("completed"))
    } else {
        result["status"] == "completed"
    };
    if !valid || !result["error"].is_null() {
        return Err(Failure::Invalid);
    }
    let Value::Array(items) = result["output"].take() else {
        return Err(Failure::Invalid);
    };
    let mut encrypted = false;
    for item in &items {
        if !item.is_object() || item["type"] == "compaction_trigger" {
            return Err(Failure::Invalid);
        }
        if item["type"] == "compaction" {
            if item["encrypted_content"]
                .as_str()
                .is_none_or(|v| v.trim().is_empty())
            {
                return Err(Failure::Invalid);
            }
            encrypted = true;
        }
    }
    if !encrypted {
        return Err(Failure::Invalid);
    }
    Ok(items)
}

impl Failure {
    fn reason(&self) -> String {
        match self {
            Self::Status(code) => format!("压缩接口返回 HTTP {code}"),
            Self::Network => "压缩接口连接失败或超时".into(),
            Self::Invalid => "未收到有效的压缩结果".into(),
            Self::TooLarge => "压缩结果超过缓存上限".into(),
            Self::NotSmaller => "压缩后请求没有变小".into(),
        }
    }
}

async fn compact(
    state: &SharedState,
    provider: &ProviderConfig,
    request: &reqwest::Request,
    data: &Payload<'_>,
    standalone_only: bool,
) -> Result<(Vec<Value>, bool), Failure> {
    // Same authorized endpoint only. No automatic path repair, reconnect replay,
    // redirects or routing through the public gateway for this extra request.
    let (proxy, port) = {
        let cfg = state.config.lock().await;
        (cfg.outbound_proxy.clone(), cfg.local_listen_port())
    };
    let client = crate::outbound_http::apply_async_proxy(
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(15)),
        &proxy,
        port,
    )
    .map_err(|_| Failure::Network)?
    .build()
    .map_err(|_| Failure::Network)?;
    let mut headers = request.headers().clone();
    for name in [
        "content-length",
        "x-client-request-id",
        "x-request-id",
        "idempotency-key",
        "x-codex-turn-state",
    ] {
        headers.remove(name);
    }
    let timeout = Duration::from_secs(provider.timeout_secs.clamp(1, 120));
    let deadline = tokio::time::Instant::now() + timeout;
    if !standalone_only {
        let url = chatgpt_auth::endpoint(provider, "/v1/responses");
        let trigger = json!({"type":"compaction_trigger"});
        let stream = Value::Bool(true);
        let store = Value::Bool(false);
        let mut inline = Payload {
            settings: data.settings.clone(),
            input: data.input.clone(),
        };
        inline.input.push(&trigger);
        inline.settings.insert("stream", &stream);
        inline.settings.insert("store", &store);
        headers.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/event-stream"),
        );
        let response = client
            .post(url)
            .headers(headers.clone())
            .timeout(timeout)
            .json(&inline)
            .send()
            .await
            .map_err(|_| Failure::Network)?;
        let status = response.status();
        if status.is_success() {
            return read_window(response, false)
                .await
                .map(|items| (items, false));
        }
        if !rejects_trigger(response).await {
            return Err(Failure::Status(status.as_u16()));
        }
        if !state
            .config
            .lock()
            .await
            .ai_gateway
            .codex_auto_compact_large_requests
        {
            return Err(Failure::Status(status.as_u16()));
        }
    }
    let remaining = deadline
        .checked_duration_since(tokio::time::Instant::now())
        .filter(|t| !t.is_zero())
        .ok_or(Failure::Network)?;
    let url = chatgpt_auth::endpoint(provider, "/v1/responses/compact");
    headers.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
    let response = client
        .post(url)
        .headers(headers)
        .timeout(remaining)
        .json(data)
        .send()
        .await
        .map_err(|_| Failure::Network)?;
    read_window(response, true).await.map(|items| (items, true))
}

pub(super) async fn prepare(
    ctx: &GatewayContext,
    provider: &ProviderConfig,
    body: &Value,
    request: &reqwest::Request,
) -> Option<Applied> {
    let state = ctx.config_state.as_ref()?.upgrade()?;
    let cache = &state.ai_gateway_compaction;
    let original = request.body()?.as_bytes()?.len();
    if original < cache.limit() {
        return None;
    }
    let input = body["input"].as_array()?;
    let cut = split_history(input)?;
    let slot = cache.slot(scope(ctx, provider, body)?)?;
    let mut history = slot.lock().await;
    if !state
        .config
        .lock()
        .await
        .ai_gateway
        .codex_auto_compact_large_requests
    {
        return None;
    }
    let mut applied = None;
    if let Some(w) = history.window.as_ref() {
        if w.count <= cut && fingerprint(&input[..w.count])? == w.signature {
            let bytes = encode(body, w)?;
            if bytes.len() < original {
                applied = Some(Applied {
                    bytes,
                    slot: slot.clone(),
                    signature: w.signature,
                });
            }
        } else {
            history.window = None;
        }
    }

    let before = applied.as_ref().map_or(original, |a| a.bytes.len());
    if before < cache.limit()
        || history.window.as_ref().is_some_and(|w| w.count == cut)
        || history.failed.is_some_and(|at| at.elapsed() < COOLDOWN)
    {
        return applied;
    }
    let prior = history.window.as_ref();
    let data = payload(body, prior, cut, true)?;
    let result = compact(&state, provider, request, &data, history.standalone_only)
        .await
        .and_then(|(output, standalone)| {
            let w = Window {
                count: cut,
                signature: fingerprint(&input[..cut]).ok_or(Failure::Invalid)?,
                output,
            };
            let bytes = encode(body, &w).ok_or(Failure::Invalid)?;
            if bytes.len() >= before {
                return Err(Failure::NotSmaller);
            }
            Ok((w, bytes, standalone))
        });
    // The user may have disabled the switch while the extra request ran.
    if !state
        .config
        .lock()
        .await
        .ai_gateway
        .codex_auto_compact_large_requests
    {
        return None;
    }
    match result {
        Ok((w, bytes, standalone)) => {
            history.standalone_only = standalone;
            let method = if standalone {
                "独立接口"
            } else {
                "对话接口"
            };
            let signature = w.signature;
            history.window = Some(w);
            history.failed = None;
            drop(history);
            state
                .push_event(
                    "info",
                    "codex_request_compacted",
                    format!(
                        "已在转发前压缩历史（{method}），请求从 {:.2} MB 降至 {:.2} MB。",
                        original as f64 / 1048576.,
                        bytes.len() as f64 / 1048576.
                    ),
                )
                .await;
            Some(Applied {
                bytes,
                slot,
                signature,
            })
        }
        Err(error) => {
            history.failed = Some(Instant::now());
            drop(history);
            state
                .push_event(
                    "warn",
                    "codex_request_compact_skipped",
                    format!(
                        "{}，本次沿用压缩前的输入，5 分钟内暂停尝试。",
                        error.reason()
                    ),
                )
                .await;
            applied
        }
    }
}

#[cfg(test)]
mod tests;
