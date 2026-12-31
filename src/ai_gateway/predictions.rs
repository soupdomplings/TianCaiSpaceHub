//! Next-message drafts for the active local desktop composer. No public endpoint.
use super::{
    catalog,
    config::{AiGatewayConfig, ProviderConfig, provider_route_id},
    error::GatewayError,
    router::MediaInput,
    routing_state::GatewayRoutingState,
};
use crate::app_state::SharedState;
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub enabled: bool,
    pub model: String,
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub model: String,
    pub provider: String,
}

fn supports(provider: &ProviderConfig, model: &str) -> bool {
    provider.enabled
        && provider.is_client_model_source()
        && provider
            .resolve_upstream_model(model)
            .is_some_and(|upstream| {
                ![model, upstream].iter().any(|id| {
                    let leaf = id.rsplit('/').next().unwrap_or(id);
                    leaf.to_ascii_lowercase().starts_with("gpt-image-")
                        || leaf.eq_ignore_ascii_case("codex-auto-review")
                })
            })
}

pub(crate) fn choices(config: &AiGatewayConfig) -> Vec<Choice> {
    let mut items = Vec::new();
    for model in catalog::selected_codex_model_ids(config) {
        for provider in config.providers.iter().filter(|p| supports(p, &model)) {
            items.push(Choice {
                model: model.clone(),
                provider: provider.name.clone(),
            });
        }
    }
    items
}

impl Settings {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub(crate) fn follows_thread(&self) -> bool {
        self.model.is_empty() && self.provider.is_empty()
    }

    fn source<'a>(&self, config: &'a AiGatewayConfig) -> Option<&'a ProviderConfig> {
        if self.model.is_empty() || !config.codex_visible_models.contains(&self.model) {
            return None;
        }
        let mut matching = config
            .providers
            .iter()
            .filter(|p| p.name == self.provider && supports(p, &self.model));
        let provider = matching.next()?;
        matching.next().is_none().then_some(provider)
    }

    pub(crate) fn efforts(&self, config: &AiGatewayConfig) -> Vec<String> {
        if self.follows_thread() {
            // The active thread is only known at sampling time.
            return crate::codex_app_config::MODEL_REASONING_EFFORTS
                .iter()
                .map(|v| v.to_string())
                .collect();
        }
        let Some(provider) = self.source(config) else {
            return vec![];
        };
        // Use the selected route's upstream alias, not another channel sharing this public ID.
        let scoped = AiGatewayConfig {
            providers: vec![provider.clone()],
            codex_model_profiles: config
                .codex_model_profiles
                .iter()
                .filter(|p| p.id.eq_ignore_ascii_case(&self.model))
                .cloned()
                .collect(),
            ..Default::default()
        };
        let model = catalog::model_for_id(&scoped, &self.model, 0, Some(&Default::default()));
        model["supported_reasoning_levels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v["effort"].as_str())
            .filter(|v| {
                matches!(
                    *v,
                    "none" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max" | "ultra"
                )
            })
            .map(str::to_owned)
            .collect()
    }

    pub(crate) fn available(&self, config: &AiGatewayConfig) -> bool {
        (if self.follows_thread() {
            config
                .codex_visible_models
                .iter()
                .any(|m| config.providers.iter().any(|p| supports(p, m)))
        } else {
            self.source(config).is_some()
        }) && self
            .reasoning_effort
            .as_ref()
            .is_none_or(|e| self.efforts(config).contains(e))
    }
}

// The renderer requests a sample for one native target. No history, model
// choice, credential or upstream address crosses this inbound CDP boundary.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Target {
    pub id: String,
    pub thread_id: String,
    pub turn_id: String,
}

const KEY: &str = "tiancai_composer_sample";
const PROMPT: &str = "Predict the user's next message in this conversation. Use their language, style, goals, decisions, constraints and the latest result. Suggest a single specific, natural follow-up of at most 160 characters. Do not continue the task, use tools, answer the question, repeat completed work, invent consent, or propose sensitive or irreversible actions. Return only JSON: {\"suggestion\":\"...\"}. If no useful next step is clear, return {\"suggestion\":null}.";

#[derive(Debug)]
pub(super) struct Pending {
    key: String,
    thread: String,
    turn: String,
    settings: Settings,
    expires: Instant,
}

// Only the active enhanced page gets a short-lived routing key. A transport
// retry can present the same key. A newer sample supersedes the previous one.
pub(crate) async fn plan(state: &SharedState, target: Target) -> Value {
    let config = state.config.lock().await;
    let gw = &config.ai_gateway;
    let settings = &gw.codex_predictions;
    if !gw.enabled || !settings.enabled {
        return json!({"status":"off"});
    }
    if !settings.available(gw)
        || [&target.thread_id, &target.turn_id]
            .iter()
            .any(|id| id.trim().is_empty() || id.len() > 160)
    {
        return json!({"status":"unavailable"});
    }
    let key = uuid::Uuid::new_v4().to_string();
    let mut params = json!({
        "threadId": target.thread_id, "expectedTurnId": target.turn_id,
        "prompt": PROMPT, "disableMcp":true,
        "threadSource":"composer_predictions", "turnTrigger":"composer_predictions",
        "responsesapiClientMetadata": {
            (KEY):key,
            "prediction_source_thread_id":target.thread_id,
            "prediction_source_turn_id":target.turn_id
        }
    });
    if !settings.follows_thread() {
        params["model"] = json!(settings.model);
    }
    if let Some(effort) = &settings.reasoning_effort {
        params["effort"] = json!(effort);
    }
    let settings = settings.clone();
    drop(config);
    state.ai_gateway_routing.lock().await.prediction = Some(Pending {
        key,
        thread: target.thread_id,
        turn: target.turn_id,
        settings,
        expires: Instant::now() + Duration::from_secs(35),
    });
    json!({"params":params})
}

pub(crate) async fn invalidate(state: &SharedState) {
    state.ai_gateway_routing.lock().await.prediction = None;
}

fn stale() -> GatewayError {
    GatewayError::bad_request("预测设置或会话已变化，请等待下一轮")
}

const TURN_META: &str = "x-codex-turn-metadata";

#[derive(Deserialize, PartialEq)]
pub(super) struct Stamp {
    #[serde(rename = "tiancai_composer_sample")]
    key: String,
    prediction_source_thread_id: String,
    prediction_source_turn_id: String,
}

// Codex encodes responsesapiClientMetadata in a JSON *string* in client_metadata,
// mirrored in a compatibility header. Remove our private field before logging,
// forwarding or opening a WebSocket. Leave unrelated metadata byte-for-byte intact.
pub(super) fn take_stamp(
    request: &mut Value,
    headers: &mut HeaderMap,
) -> Result<Option<Stamp>, GatewayError> {
    let mut stamp = None;
    let mut strip = |raw: &str| -> Result<String, GatewayError> {
        let mut meta: Value = serde_json::from_str(raw).map_err(|_| stale())?;
        let current: Stamp = serde_json::from_value(meta.clone()).map_err(|_| stale())?;
        if stamp.as_ref().is_some_and(|prior| prior != &current) {
            return Err(stale());
        }
        stamp = Some(current);
        meta.as_object_mut().ok_or_else(stale)?.remove(KEY);
        Ok(meta.to_string())
    };
    if let Some(meta) = request.pointer_mut("/client_metadata/x-codex-turn-metadata")
        && let Some(raw) = meta.as_str().filter(|s| s.contains(KEY))
    {
        *meta = Value::String(strip(raw)?);
    }
    if let Some(raw) = headers
        .get(TURN_META)
        .and_then(|v| v.to_str().ok())
        .filter(|s| s.contains(KEY))
    {
        let clean = strip(raw)?;
        headers.insert(TURN_META, clean.parse().map_err(|_| stale())?);
    }
    // An incompatible client that drops the routing stamp must not turn the
    // prediction into a load-balanced chat request.
    if stamp.is_none()
        && request
            .get("input")
            .and_then(Value::as_array)
            .and_then(|items| items.last())
            .is_some_and(|item| {
                item["role"] == "user"
                    && (item["content"] == PROMPT
                        || item.pointer("/content/0/text").and_then(Value::as_str) == Some(PROMPT))
            })
    {
        return Err(stale());
    }
    Ok(stamp)
}

// A fork can have its own session_id. Remember the parent's channel separately
// when the normal session binding isn't already keyed by its thread ID.
pub(super) fn remember_parent(
    routing: &mut GatewayRoutingState,
    ctx: &super::context::GatewayContext,
    request: &Value,
    route: &str,
    now: Instant,
) {
    let thread = request
        .pointer("/client_metadata/thread_id")
        .and_then(Value::as_str)
        .or(ctx.thread_id.as_deref());
    if let Some(thread) = thread.filter(|s| !s.is_empty() && s.len() <= 160) {
        routing.bind(&format!("composer:{thread}"), route, now);
    }
}

// Both transports preserve the native prefix, tools and cache key.
pub(super) fn route<'a>(
    stamp: &Stamp,
    request: &mut Value,
    gw: &'a AiGatewayConfig,
    routing: &GatewayRoutingState,
    media: MediaInput,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let pending = routing.prediction.as_ref().ok_or_else(stale)?;
    let settings = &gw.codex_predictions;
    let now = Instant::now();
    if stamp.key != pending.key
        || now >= pending.expires
        || !gw.enabled
        || !settings.enabled
        || settings != &pending.settings
        || stamp.prediction_source_thread_id != pending.thread
        || stamp.prediction_source_turn_id != pending.turn
    {
        return Err(stale());
    }
    let model = request["model"].as_str().ok_or_else(stale)?;
    let provider = if settings.follows_thread() {
        // Reuse the source thread's sticky route. When resuming after a
        // restart, only an unambiguous source can replace an expired binding.
        let bound = routing
            .binding_for(&format!("composer:{}", pending.thread), now)
            .or_else(|| routing.binding_for(&pending.thread, now));
        let mut sources = gw.providers.iter().filter(|p| {
            supports(p, model) && bound.is_none_or(|route| provider_route_id(p) == route)
        });
        let provider = sources.next().ok_or_else(stale)?;
        if sources.next().is_some() || !gw.codex_visible_models.iter().any(|m| m == model) {
            return Err(stale());
        }
        provider
    } else {
        if model != settings.model {
            return Err(stale());
        }
        settings.source(gw).ok_or_else(stale)?
    };
    media.check(provider, model)?;
    if let Some(effort) = &settings.reasoning_effort {
        let actual = Settings {
            model: model.into(),
            provider: provider.name.clone(),
            ..Default::default()
        };
        if !actual.efforts(gw).contains(effort) {
            return Err(stale());
        }
        // Non-built-in providers can ignore the sample RPC's effort override.
        if request["reasoning"].is_null() {
            request["reasoning"] = json!({});
        }
        request["reasoning"]
            .as_object_mut()
            .ok_or_else(stale)?
            .insert("effort".into(), json!(effort));
    }
    Ok((provider, provider_route_id(provider)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_gateway::{
        config::{CodexModelProfile, ProviderType},
        handler,
    };
    use axum::{Json, Router, routing::post};
    use axum::{extract::State, response::IntoResponse};

    fn provider(name: &str) -> ProviderConfig {
        ProviderConfig {
            name: name.into(),
            models: vec!["gpt-6.3-astra".into(), "gpt-image-2".into()],
            model_aliases: [("quick".into(), "gpt-6.3-astra".into())].into(),
            ..Default::default()
        }
    }

    fn fixture() -> AiGatewayConfig {
        AiGatewayConfig {
            enabled: true,
            codex_visible_models: vec!["quick".into(), "gpt-image-2".into(), "absent".into()],
            providers: vec![provider("first"), provider("second"), provider("workbuddy")],
            codex_predictions: Settings {
                enabled: true,
                model: "quick".into(),
                provider: "second".into(),
                reasoning_effort: Some("low".into()),
            },
            ..Default::default()
        }
    }

    #[test]
    fn selection_is_optional_and_respects_each_route() {
        let empty: AiGatewayConfig = toml::from_str("enabled=true").unwrap();
        assert!(!empty.codex_predictions.enabled);
        assert!(
            !toml::to_string(&empty)
                .unwrap()
                .contains("codexPredictions")
        );
        let mut gw = fixture();
        let saved = toml::to_string(&gw).unwrap();
        assert_eq!(
            toml::from_str::<AiGatewayConfig>(&saved)
                .unwrap()
                .codex_predictions,
            gw.codex_predictions
        );
        assert_eq!(choices(&gw).len(), 2);
        assert!(gw.codex_predictions.available(&gw));
        assert!(
            !gw.codex_predictions
                .efforts(&gw)
                .contains(&"persistent".into())
        );
        gw.providers[1].enabled = false;
        assert!(!gw.codex_predictions.available(&gw));
        gw.providers[1].enabled = true;
        gw.providers[1].provider_type = ProviderType::ChatCompletions;
        gw.providers[1].chat_disable_reasoning = true;
        assert!(!gw.codex_predictions.available(&gw));
        gw.codex_predictions.reasoning_effort = None;
        assert!(gw.codex_predictions.available(&gw));
        gw.codex_model_profiles.push(CodexModelProfile {
            id: "quick".into(),
            supports_reasoning: Some(false),
            ..Default::default()
        });
        gw.codex_predictions.provider = "first".into();
        assert!(gw.codex_predictions.efforts(&gw).is_empty());
        gw.codex_visible_models.clear();
        assert!(!gw.codex_predictions.available(&gw));
    }

    #[tokio::test]
    async fn only_the_pinned_alias_receives_the_turn_and_effort() {
        let (_temp, state) = crate::remote_sessions::test_state();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let router = Router::new().route("/selected/v1/responses", post(move |headers:HeaderMap, Json(input):Json<Value>|{
            let tx = tx.clone();
            async move {
                assert!(!headers[TURN_META].to_str().unwrap().contains(KEY));
                tx.send(input).unwrap();
                let event = json!({"type":"response.completed","response":{"id":"test","status":"completed",
                    "output":[{"type":"message","role":"assistant","content":[{"type":"output_text","text":"帮我对比一下。"}]}]}});
                ([(axum::http::header::CONTENT_TYPE,"text/event-stream")],format!("data: {event}\n\n"))
            }
        }));
        let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let mut gw = fixture();
        gw.providers[0].weight = 1000;
        gw.providers[0].base_url = format!("{base}/wrong/v1");
        gw.providers[1].base_url = format!("{base}/selected/v1");
        state.config.lock().await.ai_gateway = gw;
        let params = plan(&state, target()).await["params"].clone();
        assert_eq!(params["model"], "quick");
        assert_eq!(params["effort"], "low");
        assert_eq!(params["expectedTurnId"], "turn");
        let raw = sample(&params);
        let mut headers = HeaderMap::new();
        headers.insert(
            TURN_META,
            raw["client_metadata"][TURN_META]
                .as_str()
                .unwrap()
                .parse()
                .unwrap(),
        );
        let post = || {
            handler::handle_responses(
                State(state.clone()),
                headers.clone(),
                raw.to_string().into(),
            )
        };
        assert!(post().await.into_response().status().is_success());
        let input = rx.try_recv().unwrap();
        assert_eq!(input["model"], "gpt-6.3-astra");
        assert_eq!(input["reasoning"]["effort"], "low");
        for field in ["input", "instructions", "tools", "prompt_cache_key"] {
            assert_eq!(input[field], raw[field], "{field}");
        }
        assert!(!input.to_string().contains(KEY));
        state
            .config
            .lock()
            .await
            .ai_gateway
            .codex_predictions
            .enabled = false;
        assert!(post().await.into_response().status().is_client_error());
        assert_eq!(plan(&state, target()).await["status"], "off");
        assert!(rx.try_recv().is_err());
        task.abort();
    }

    fn target() -> Target {
        Target {
            id: uuid::Uuid::new_v4().to_string(),
            thread_id: "parent".into(),
            turn_id: "turn".into(),
        }
    }

    fn sample(params: &Value) -> Value {
        let mut meta = params["responsesapiClientMetadata"].clone();
        meta["thread_source"] = json!("composer_predictions");
        meta["prediction_trigger"] = json!("live");
        json!({
            "model":"quick","stream":true,"store":false,
            "instructions":"parent instructions", "prompt_cache_key":"existing",
            "tools":[{"type":"function","name":"parent_tool","parameters":{"type":"object","properties":{}}}],
            "reasoning":{"effort":"high","summary":"auto"},
            "input":[
                {"type":"compaction","encrypted_content":"test-only"},
                {"role":"user","content":"保留之前的约定"},
                {"role":"assistant","content":"比较结果"},
                {"role":"user","content":[{"type":"input_text","text":params["prompt"]}]}
            ],
            "client_metadata":{(TURN_META):meta.to_string(),"thread_id":"fork"}
        })
    }

    #[tokio::test]
    async fn inherited_route_never_guesses_between_channels_or_rebinds_the_parent() {
        let (_temp, state) = crate::remote_sessions::test_state();
        let mut gw = fixture();
        gw.codex_predictions = Settings {
            enabled: true,
            ..Default::default()
        };
        state.config.lock().await.ai_gateway = gw.clone();
        let params = plan(&state, target()).await["params"].clone();
        assert!(params.get("model").is_none() && params.get("effort").is_none());
        let mut raw = sample(&params);
        let stamp = take_stamp(&mut raw, &mut HeaderMap::new())
            .unwrap()
            .unwrap();
        let mut routing = state.ai_gateway_routing.lock().await;
        let media = MediaInput::default();
        assert!(route(&stamp, &mut raw, &gw, &routing, media).is_err());
        let parent = provider_route_id(&gw.providers[0]);
        let ctx = super::super::context::GatewayContext::extract(&HeaderMap::new(), None);
        remember_parent(
            &mut routing,
            &ctx,
            &json!({"client_metadata":{"thread_id":"parent"}}),
            &parent,
            Instant::now(),
        );
        let before = raw.clone();
        assert_eq!(
            route(&stamp, &mut raw, &gw, &routing, media).unwrap().1,
            parent
        );
        assert_eq!(raw, before);
        gw.providers[0]
            .text_only_models
            .insert("gpt-6.3-astra".into());
        let image = MediaInput::from_request(&json!({"input":[{"type":"input_image"}]}));
        assert!(route(&stamp, &mut raw, &gw, &routing, image).is_err());
        routing.prediction.as_mut().unwrap().expires = Instant::now();
        assert!(route(&stamp, &mut raw, &gw, &routing, media).is_err());
        assert_eq!(
            routing.binding_for("composer:parent", Instant::now()),
            Some(parent.as_str())
        );
    }

    #[tokio::test]
    async fn malformed_stale_and_missing_stamps_do_not_leak_to_ordinary_routes() {
        let (_temp, state) = crate::remote_sessions::test_state();
        let gw = fixture();
        state.config.lock().await.ai_gateway = gw.clone();
        let mut old = sample(&plan(&state, target()).await["params"]);
        let mut headers = HeaderMap::new();
        headers.insert(
            TURN_META,
            old["client_metadata"][TURN_META]
                .as_str()
                .unwrap()
                .parse()
                .unwrap(),
        );
        let mut new = sample(&plan(&state, target()).await["params"]);
        assert!(take_stamp(&mut new, &mut headers).is_err());
        let stamp = take_stamp(&mut old, &mut headers).unwrap().unwrap();
        assert!(!headers[TURN_META].to_str().unwrap().contains(KEY));
        let routing = state.ai_gateway_routing.lock().await;
        assert!(route(&stamp, &mut old, &gw, &routing, MediaInput::default()).is_err());
        assert!(take_stamp(&mut old, &mut headers).is_err());
        let mut ordinary = json!({"input":[{"role":"user","content":"normal"}]});
        assert!(take_stamp(&mut ordinary, &mut headers).unwrap().is_none());
    }
}
