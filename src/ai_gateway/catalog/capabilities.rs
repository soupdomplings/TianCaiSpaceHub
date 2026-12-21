//! Codex wire fields for a single selected upstream. These protocol fragments
//! contain no selectable IDs, priorities, upgrades or product recommendations.
use std::sync::LazyLock;

use crate::ai_gateway::config::CodexModelProfile;
use crate::codex_app_config::{ContextSettings, MODEL_REASONING_EFFORTS};
use serde_json::{Value, json};

fn parse(data: &str) -> Value {
    serde_json::from_str(data).expect("valid Codex protocol fields")
}

static CODING: LazyLock<Value> = LazyLock::new(|| parse(include_str!("coding.json")));
static LITE: LazyLock<Value> = LazyLock::new(|| parse(include_str!("lite.json")));
static RESPONSES: LazyLock<Value> = LazyLock::new(|| parse(include_str!("responses.json")));
static DEEPSEEK: LazyLock<Value> = LazyLock::new(|| parse(include_str!("deepseek.json")));
static KIMI: LazyLock<Value> = LazyLock::new(|| parse(include_str!("kimi.json")));
static GROK: LazyLock<Value> = LazyLock::new(|| parse(include_str!("grok.json")));
static MESSAGES: LazyLock<Value> = LazyLock::new(|| parse(include_str!("messages.json")));

fn leaf(id: &str) -> &str {
    id.rsplit('/').next().unwrap_or(id)
}

pub(super) fn is_persistent_model(id: &str) -> bool {
    leaf(id).eq_ignore_ascii_case("gpt-6.3-astra")
}

fn coding(id: &str, persistent: bool) -> Value {
    let mut model = CODING.clone();
    if matches!(id, "gpt-6.1-sol" | "gpt-6.1-terra" | "gpt-6.2-sol") {
        model["context_window"] = json!(500_000);
    }
    if matches!(id, "gpt-6.2-sol" | "gpt-6.2-astra" | "gpt-6.3-astra") {
        model["minimal_client_version"] = json!(if is_persistent_model(id) {
            "0.177.0"
        } else {
            "0.166.0"
        });
        if is_persistent_model(id) {
            model["input_modalities"] = json!(["text", "image", "audio"]);
        }
        model["experimental_supported_tools"] = json!([
            "request_user_input_async",
            "send_message_to_user_async",
            "clock",
            "literature_search_query",
            "multi_agent_v2_in_code_mode"
        ]);
    }
    if is_persistent_model(id) && persistent {
        model["supported_reasoning_levels"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "effort": "persistent", "description": "Keep working on long-running tasks"
            }));
        // Let the client supply its current mode instructions, not a stale prompt.
        model["model_messages"]["persistent_instructions"] = Value::Null;
        model["model_messages"]["persistent_turn_budget"] = json!({
            "instructions": "Use the time available to complete and verify the requested work. Check the clock during long tasks and respect the deadline.",
            "deadline_template": "Task deadline: {{ deadline }}.",
            "budget_seconds": 86400,
            "refresh_interval_seconds": 43200
        });
    }
    if matches!(id, "gpt-6-luna" | "gpt-6-sol") {
        model["minimal_client_version"] = json!("0.155.0");
        model["default_reasoning_level"] = json!("medium");
        model["multi_agent_reasoning_effort"] = Value::Null;
        model["default_service_tier"] = json!("priority");
        model["service_tiers"][0]["description"] = json!("1.5x speed");
        if id == "gpt-6-luna" {
            model["node_repl_auto_review_required"] = json!(false);
            remove_effort(&mut model, "ultra");
        }
    }
    model
}

fn remove_effort(model: &mut Value, effort: &str) {
    model["supported_reasoning_levels"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v["effort"] != effort);
}

pub(super) fn is_gpt(upstream: &str, preset: Option<&str>) -> bool {
    [Some(upstream), preset].into_iter().flatten().any(|id| {
        leaf(id)
            .get(..4)
            .is_some_and(|s| s.eq_ignore_ascii_case("gpt-"))
    })
}

pub(super) fn descriptor(
    upstream: &str,
    preset: Option<&str>,
    persistent: bool,
    desktop_defaults: bool,
) -> Value {
    let key = leaf(preset.unwrap_or(upstream)).to_ascii_lowercase();
    let id = key.as_str();
    match id {
        "gpt-6-astra" | "gpt-6.1-sol" | "gpt-6.1-terra" | "gpt-6-sol" | "gpt-6-luna"
        | "gpt-6.2-astra" | "gpt-6.2-sol" | "gpt-6.3-astra" => coding(id, persistent),
        "gpt-5.6-sol" | "gpt-5.6-terra" | "gpt-5.6-luna" => {
            let mut model = LITE.clone();
            if id != "gpt-5.6-sol" {
                model["default_reasoning_level"] = json!("medium");
            }
            if id == "gpt-5.6-luna" {
                model["multi_agent_version"] = json!("v1");
                remove_effort(&mut model, "ultra");
            }
            model
        }
        "gpt-5.5" => RESPONSES.clone(),
        "deepseek-v4-pro" | "deepseek-v4-flash" => {
            let mut model = DEEPSEEK.clone();
            if id.ends_with("-flash") {
                model["supports_image_detail_original"] = json!(true);
                model["input_modalities"] = json!(["text", "image"]);
            }
            model
        }
        "grok-4.6" => GROK.clone(),
        "kimi-k3" => KIMI.clone(),
        "glm-5.3" | "glm-5.3-flash" | "opus-4.8" | "sonnet-4.6" => {
            let mut model = MESSAGES.clone();
            if id.starts_with("glm-") {
                model["default_reasoning_level"] = json!("high");
                model["supported_reasoning_levels"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|v| matches!(v["effort"].as_str(), Some("high" | "max")));
            } else if id.starts_with("sonnet-") {
                model["default_reasoning_level"] = json!("medium");
                remove_effort(&mut model, "xhigh");
            }
            model
        }
        // Older profile settings may identify a protocol rather than a model.
        "openai" | "openai_responses" | "responses" | "chatgpt_responses" if preset.is_some() => {
            LITE.clone()
        }
        "chat" | "chat_completions" if preset.is_some() => RESPONSES.clone(),
        "kimi" | "kimi_responses" if preset.is_some() => KIMI.clone(),
        "grok" | "grok_responses" if preset.is_some() => GROK.clone(),
        "deepseek" | "deepseek_responses" if preset.is_some() => DEEPSEEK.clone(),
        "claude" | "anthropic" | "anthropic_messages" if preset.is_some() => MESSAGES.clone(),
        _ => generic(desktop_defaults),
    }
}

fn generic(desktop_defaults: bool) -> Value {
    let mut model = RESPONSES.clone();
    let object = model.as_object_mut().unwrap();
    object.insert("comp_hash".to_string(), json!("codexhub-dynamic-v1"));
    // A model ID does not prove capabilities. Do not advertise donor-only
    // transports, code mode, speed tiers or multimodal support for a new model.
    object.insert("prefer_websockets".to_string(), json!(false));
    object.insert("use_responses_lite".to_string(), json!(false));
    object.insert("tool_mode".to_string(), Value::Null);
    object.insert("multi_agent_version".to_string(), Value::Null);
    object.insert("service_tiers".to_string(), json!([]));
    object.insert("additional_speed_tiers".to_string(), json!([]));
    object.insert("default_service_tier".to_string(), Value::Null);
    if desktop_defaults {
        // No verified provider maximum. Keep the Responses default until the
        // user supplies a window; never clamp a local override to the old 32K.
        object.insert("max_context_window".into(), Value::Null);
        object.insert(
            "supported_reasoning_levels".into(),
            Value::Array(
                MODEL_REASONING_EFFORTS
                    .iter()
                    .map(|level| json!({"effort":level, "description":level}))
                    .collect(),
            ),
        );
    } else {
        object.insert("context_window".to_string(), json!(32768));
        object.insert("max_context_window".to_string(), json!(32768));
        object.insert("supported_reasoning_levels".to_string(), json!([]));
    }
    object.insert("input_modalities".to_string(), json!(["text"]));
    object.insert("supports_image_detail_original".to_string(), json!(false));
    object.insert("supports_search_tool".to_string(), json!(false));
    object.insert("support_verbosity".to_string(), json!(false));
    object.insert("default_reasoning_level".to_string(), Value::Null);
    object.insert("supports_reasoning_summaries".to_string(), json!(false));
    object.insert(
        "supports_reasoning_summary_parameter".to_string(),
        json!(false),
    );
    model
}

pub(super) fn apply_access_settings(
    model: &mut Value,
    profile: Option<&CodexModelProfile>,
    settings: &ContextSettings,
) {
    let maximum = profile
        .and_then(|p| p.max_context_window)
        .filter(|&v| v > 0);
    if let Some(window) = settings.model_context_window.filter(|&v| v > 0)
        && !profile.is_some_and(|p| p.context_window.is_some_and(|v| v > 0))
    {
        // Codex uses min(config, max_context_window), then applies the usable
        // percentage. The access field already denotes the desired usable size.
        let window = window as u64;
        model["context_window"] = json!(maximum.map_or(window, |m| m.min(window)));
        model["max_context_window"] = json!(maximum.unwrap_or(window));
        model["effective_context_window_percent"] = json!(100);
    } else if let Some(maximum) = maximum {
        model["context_window"] = json!(
            model["context_window"]
                .as_u64()
                .unwrap_or(maximum)
                .min(maximum)
        );
    }
}

// A preference controls which entries the client offers, never the effort
// of an individual request. A model-specific opt-out still wins.
pub(super) fn filter_efforts(model: &mut Value, settings: &ContextSettings) {
    let default = model["default_reasoning_level"]
        .as_str()
        .unwrap_or("medium")
        .to_owned();
    if let Some(levels) = model["supported_reasoning_levels"].as_array_mut() {
        levels.retain(|entry| {
            settings
                .enabled_reasoning_efforts
                .iter()
                .any(|s| entry["effort"] == *s)
        });
        if !levels.iter().any(|entry| entry["effort"] == default) {
            model["default_reasoning_level"] = levels
                .first()
                .map(|entry| entry["effort"].clone())
                .unwrap_or(Value::Null);
        }
    }
}
