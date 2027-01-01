use std::collections::HashSet;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::config::{AiGatewayConfig, ProviderType};
use crate::codex_app_config::{ContextSettings, catalog_settings};

mod capabilities;

/// Use the same names for suggested aliases and for native upstream IDs.
/// Never infer a version from a partial match (e.g. "-preview").
pub(crate) fn claude_alias(id: &str) -> Option<&'static str> {
    match id.trim().rsplit('/').next()?.to_ascii_lowercase().as_str() {
        "claude-opus-4-8" => Some("opus-4.8"),
        "claude-sonnet-4-6" => Some("sonnet-4.6"),
        "claude-opus-5-5" => Some("opus-5.5"),
        "claude-sonnet-5" => Some("sonnet-5"),
        _ => None,
    }
}

/// Minimum Codex model protocol understood by this gateway, not a model ID.
pub(crate) fn codex_compatibility_version() -> String {
    "0.177.0".into()
}

/// One selection for /models, the local bootstrap and enhanced startup.
/// The internal reviewer must never be a user-selectable conversation model.
pub(crate) fn selected_codex_model_ids(config: &AiGatewayConfig) -> Vec<String> {
    let mut seen = HashSet::new();
    config
        .codex_visible_models
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty() && !id.eq_ignore_ascii_case("codex-auto-review"))
        .filter(|id| seen.insert(id.to_ascii_lowercase()))
        .map(str::to_owned)
        .collect()
}

pub fn configured_models_response(config: &AiGatewayConfig) -> Value {
    models_response(config, None)
}

fn models_response(config: &AiGatewayConfig, access: Option<&ContextSettings>) -> Value {
    let models = selected_codex_model_ids(config)
        .into_iter()
        .enumerate()
        .map(|(priority, id)| model_for_id(config, &id, priority, access))
        .collect::<Vec<_>>();
    json!({ "models": models })
}

#[cfg(test)]
fn configured_models_etag(config: &AiGatewayConfig) -> String {
    configured_models_etag_from_response(&configured_models_response(config))
}

pub fn configured_models_response_with_etag(config: &AiGatewayConfig) -> (Value, String) {
    response_with_etag(config, None)
}

// Only the desktop gateway uses the local Codex defaults. Assistant and
// isolated assistance catalogs keep their own configuration.
pub(super) fn desktop_models_with_etag(config: &AiGatewayConfig) -> (Value, String) {
    response_with_etag(config, Some(&catalog_settings(true)))
}

pub(super) fn desktop_models_etag(config: &AiGatewayConfig) -> String {
    response_with_etag(config, Some(&catalog_settings(false))).1
}

fn response_with_etag(
    config: &AiGatewayConfig,
    access: Option<&ContextSettings>,
) -> (Value, String) {
    let response = models_response(config, access);
    let etag = configured_models_etag_from_response(&response);
    (response, etag)
}

fn configured_models_etag_from_response(response: &Value) -> String {
    let serialized = serde_json::to_vec(response)
        .expect("configured models response should always serialize for etag");
    let digest = Sha256::digest(serialized);
    format!("\"sha256:{}\"", hex::encode(digest))
}

pub(super) fn model_for_id(
    config: &AiGatewayConfig,
    id: &str,
    priority: usize,
    access: Option<&ContextSettings>,
) -> Value {
    let profile = config
        .codex_model_profiles
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(id));
    let mut routes = config
        .providers
        .iter()
        .filter(|p| p.enabled && !p.is_client_reserved())
        .filter_map(|p| p.resolve_upstream_model(id).map(|target| (p, target)));
    let first = routes.next();
    let provider = first.map(|(p, _)| p);
    let upstream = first.map_or(id, |(_, target)| target);
    // A public name can be served by several routes. Media requests are routed
    // only to enabled sources that allow them; plain text retains normal routing.
    let multimodal = access.is_some() && provider.is_some_and(|p| p.has_model_input_switch());
    let allow_media = multimodal
        && first
            .into_iter()
            .chain(routes.clone())
            .any(|(p, target)| p.has_model_input_switch() && p.allows_multimodal(target));
    // An alias may fail over between providers. Persistent requires native Responses
    // on every matching route, and cannot be granted by a display name or preset.
    let persistent = capabilities::is_persistent_model(upstream)
        && first.into_iter().chain(routes).all(|(p, target)| {
            matches!(
                p.provider_type,
                ProviderType::OpenAiResponses | ProviderType::ChatGptResponses
            ) && capabilities::is_persistent_model(target)
        })
        && !profile.is_some_and(|p| p.supports_reasoning == Some(false));
    let preset = profile
        .and_then(|p| p.capability_profile.as_deref())
        .map(str::trim)
        .filter(|name| !name.is_empty());
    let defaults = access.filter(|_| !capabilities::is_gpt(upstream, preset));
    let mut model = capabilities::descriptor(upstream, preset, persistent, defaults.is_some());
    if let Some(settings) = defaults {
        capabilities::apply_access_settings(&mut model, profile, settings);
    }
    let object = model.as_object_mut().expect("protocol descriptor");
    object.insert("slug".into(), json!(id));
    object.insert("priority".into(), json!(priority));
    object.insert("visibility".into(), json!("list"));
    object.insert("supported_in_api".into(), json!(true));
    object.insert(
        "display_name".into(),
        json!(
            profile
                .map(|p| p.display_name.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or(id)
        ),
    );
    object.insert("description".into(), json!(id));
    if let Some(profile) = profile {
        if let Some(value) = profile.context_window.filter(|v| *v > 0) {
            object.insert("context_window".to_string(), json!(value));
            let maximum = object["max_context_window"]
                .as_u64()
                .unwrap_or(value)
                .max(value);
            object.insert("max_context_window".to_string(), json!(maximum));
        }
        if let Some(value) = profile.max_context_window.filter(|v| *v > 0) {
            let value = value.max(object["context_window"].as_u64().unwrap_or(32768));
            object.insert("max_context_window".to_string(), json!(value));
        }
        if !multimodal && let Some(value) = profile.supports_images {
            let mut modalities = vec!["text"];
            if value {
                modalities.push("image");
            }
            if object["input_modalities"]
                .as_array()
                .is_some_and(|items| items.iter().any(|v| v == "audio"))
            {
                modalities.push("audio");
            }
            object.insert("input_modalities".into(), json!(modalities));
            object.insert(
                "supports_image_detail_original".to_string(),
                Value::Bool(value),
            );
        }
        if let Some(value) = profile.supports_reasoning {
            object.insert(
                "supports_reasoning_summaries".to_string(),
                Value::Bool(value),
            );
            object.insert(
                "supports_reasoning_summary_parameter".to_string(),
                json!(value),
            );
            if !value {
                object.insert("supported_reasoning_levels".to_string(), json!([]));
                object.insert("default_reasoning_level".to_string(), Value::Null);
            } else if object
                .get("supported_reasoning_levels")
                .and_then(Value::as_array)
                .is_none_or(Vec::is_empty)
            {
                object.insert(
                    "supported_reasoning_levels".to_string(),
                    json!([
                        {"effort":"low", "description":"Low"},
                        {"effort":"medium", "description":"Medium"},
                        {"effort":"high", "description":"High"}
                    ]),
                );
                object.insert("default_reasoning_level".to_string(), json!("medium"));
            }
        }
    }
    if allow_media {
        object.insert("input_modalities".into(), json!(["text", "image", "audio"]));
    } else if multimodal {
        object.insert("input_modalities".into(), json!(["text"]));
        object.insert("supports_image_detail_original".into(), Value::Bool(false));
    }
    if access.is_some()
        && provider.is_some_and(|p| {
            p.provider_type == ProviderType::ChatCompletions && p.chat_disable_reasoning
        })
    {
        object.insert("supported_reasoning_levels".into(), json!([]));
        object.insert("default_reasoning_level".into(), Value::Null);
        object.insert("supports_reasoning_summaries".into(), json!(false));
        object.insert("supports_reasoning_summary_parameter".into(), json!(false));
    }
    if let Some(parameters) =
        provider.and_then(crate::desktop::tiangong_models::parameters_for_provider)
    {
        // Native defaults win over a protocol preset or a generic 32K fallback.
        object.insert("context_window".into(), json!(parameters.context_window));
        object.insert(
            "max_context_window".into(),
            json!(parameters.context_window),
        );
        object.insert("effective_context_window_percent".into(), json!(100));
        object.insert(
            "auto_compact_token_limit".into(),
            json!(parameters.compact_threshold()),
        );
        object.insert("supported_reasoning_levels".into(), json!([]));
        object.insert("default_reasoning_level".into(), Value::Null);
        object.insert("supports_reasoning_summaries".into(), json!(false));
        object.insert("supports_reasoning_summary_parameter".into(), json!(false));
        object.insert(
            "input_modalities".into(),
            if parameters.supports_images == Some(true) {
                json!(["text", "image"])
            } else {
                json!(["text"])
            },
        );
    }
    if let Some(settings) = defaults {
        capabilities::filter_efforts(&mut model, settings);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::super::config::{CodexModelProfile, ProviderConfig};
    use super::*;
    fn config(models: &[&str]) -> AiGatewayConfig {
        AiGatewayConfig {
            codex_visible_models: models.iter().map(|model| model.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn configured_models_response_uses_codex_visible_models() {
        let config = config(&[
            "gpt-5.6-sol",
            "gpt-5.6-terra",
            "gpt-5.6-luna",
            "grok-4.6",
            "gpt-5.5",
            "deepseek-v4-pro",
            "deepseek-v4-flash",
            "GLM-5.3",
            "GLM-5.3-Flash",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-6.1-sol",
            "custom-model",
            "codex-auto-review",
        ]);

        let response = configured_models_response(&config);
        let slugs: Vec<&str> = response["models"]
            .as_array()
            .unwrap()
            .iter()
            .map(|model| model["slug"].as_str().unwrap())
            .collect();

        assert_eq!(
            slugs,
            vec![
                "gpt-5.6-sol",
                "gpt-5.6-terra",
                "gpt-5.6-luna",
                "grok-4.6",
                "gpt-5.5",
                "deepseek-v4-pro",
                "deepseek-v4-flash",
                "GLM-5.3",
                "GLM-5.3-Flash",
                "gpt-6-sol",
                "gpt-6-luna",
                "gpt-6.1-sol",
                "custom-model"
            ]
        );
        assert_eq!(response["models"][3]["display_name"], "grok-4.6");
        assert_eq!(
            response["models"][3]["comp_hash"],
            "codexhub-grok-summary-v1"
        );
        assert_eq!(response["models"][5]["display_name"], "deepseek-v4-pro");
        assert_eq!(response["models"][5]["comp_hash"], "3000");
        assert_eq!(response["models"][5]["apply_patch_tool_type"], "freeform");
        assert_eq!(response["models"][5]["supports_search_tool"], true);
        assert_eq!(
            response["models"][5]["supports_image_detail_original"],
            false
        );
        assert_eq!(response["models"][5]["input_modalities"], json!(["text"]));
        assert_eq!(
            response["models"][6]["supports_image_detail_original"],
            true
        );
        assert_eq!(
            response["models"][6]["input_modalities"],
            json!(["text", "image"])
        );
        assert_eq!(
            response["models"][7]["comp_hash"],
            "codexhub-anthropic-summary-v1"
        );
        assert_eq!(
            response["models"][8]["comp_hash"],
            "codexhub-anthropic-summary-v1"
        );
        assert_eq!(
            response["models"][8]["input_modalities"],
            json!(["text", "image"])
        );
    }

    #[test]
    fn configured_models_etag_is_stable_for_same_response() {
        let config = config(&["deepseek-v4-pro", "deepseek-v4-flash"]);

        let (response, etag) = configured_models_response_with_etag(&config);

        assert_eq!(response, configured_models_response(&config));
        assert_eq!(etag, configured_models_etag(&config));
        assert!(etag.starts_with("\"sha256:"));
        assert!(etag.ends_with('"'));
    }

    #[test]
    fn configured_models_etag_changes_when_visible_models_change() {
        let base_config = config(&["deepseek-v4-pro"]);
        let changed_config = config(&["deepseek-v4-pro", "deepseek-v4-flash"]);

        assert_ne!(
            configured_models_etag(&base_config),
            configured_models_etag(&changed_config)
        );
    }

    #[test]
    fn configured_models_response_exposes_unknown_configured_model() {
        let config = config(&["custom-model"]);

        let response = configured_models_response(&config);
        assert_eq!(response["models"][0]["slug"], "custom-model");
        assert_eq!(response["models"][0]["comp_hash"], "codexhub-dynamic-v1");
    }

    #[test]
    fn desktop_defaults_reach_aliases_unknown_models_and_presets_with_matching_etags() {
        let mut cfg = config(&[
            "team",
            "deepseek-chat",
            "deepseek-reasoner",
            "DeepSeek-V3.2",
            "deepseek-v4-pro",
            "kimi-k3",
            "GLM-5.3",
            "native",
        ]);
        cfg.providers.push(ProviderConfig {
            model_aliases: [
                ("team".into(), "vendor/deepseek-v4-pro:custom".into()),
                ("native".into(), "openai/GPT-6.3-astra".into()),
            ]
            .into(),
            ..Default::default()
        });
        let isolated = configured_models_response(&cfg);
        let mut defaults = ContextSettings::default();
        let (auto, etag) = response_with_etag(&cfg, Some(&defaults));
        assert_ne!(auto["models"][0]["context_window"], 32768);
        assert!(auto["models"][0]["default_reasoning_level"].is_null());
        assert_eq!(auto["models"][4]["context_window"], 372000);
        defaults.model_context_window = Some(512000);
        let (_, window_etag) = response_with_etag(&cfg, Some(&defaults));
        assert_ne!(window_etag, etag);
        let efforts = |model: &Value| {
            model["supported_reasoning_levels"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["effort"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            efforts(&auto["models"][0]),
            crate::codex_app_config::MODEL_REASONING_EFFORTS
        );
        assert_eq!(efforts(&auto["models"][4]), ["low", "high", "max"]);
        defaults.enabled_reasoning_efforts = vec!["high".into(), "xhigh".into(), "max".into()];
        let (body, current) = response_with_etag(&cfg, Some(&defaults));
        assert_ne!(window_etag, current);
        assert_eq!(current, configured_models_etag_from_response(&body));
        for (i, m) in body["models"]
            .as_array()
            .unwrap()
            .iter()
            .take(7)
            .enumerate()
        {
            assert_eq!(m["context_window"], 512000);
            assert_eq!(m["max_context_window"], 512000);
            assert_eq!(m["effective_context_window_percent"], 100);
            assert_eq!(m["default_reasoning_level"], "high");
            if i < 4 {
                assert_eq!(efforts(m), ["high", "xhigh", "max"]);
            } else {
                assert_eq!(efforts(m), ["high", "max"]);
            }
            assert!(!has_persistent(m));
            assert!(
                m["supported_reasoning_levels"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|e| e["effort"] == m["default_reasoning_level"])
            );
        }
        assert_eq!(body["models"][7], isolated["models"][7]);
        assert_eq!(isolated, configured_models_response(&cfg));
        assert_eq!(
            response_with_etag(&cfg, Some(&ContextSettings::default())).1,
            etag
        );
    }

    #[test]
    fn desktop_defaults_respect_profile_caps_and_disabled_reasoning() {
        let mut cfg = config(&["limited", "disabled", "chat"]);
        cfg.codex_model_profiles = vec![
            CodexModelProfile {
                id: "limited".into(),
                max_context_window: Some(64000),
                ..Default::default()
            },
            CodexModelProfile {
                id: "disabled".into(),
                context_window: Some(128000),
                max_context_window: Some(160000),
                supports_reasoning: Some(false),
                ..Default::default()
            },
        ];
        cfg.providers.push(ProviderConfig {
            models: vec!["chat".into()],
            provider_type: ProviderType::ChatCompletions,
            chat_disable_reasoning: true,
            ..Default::default()
        });
        let settings = ContextSettings::from_inputs("256000", "", vec!["high".into()]).unwrap();
        let body = models_response(&cfg, Some(&settings));
        let rows = body["models"].as_array().unwrap();
        assert_eq!(rows[0]["context_window"], 64000);
        assert_eq!(rows[0]["max_context_window"], 64000);
        assert_eq!(rows[0]["default_reasoning_level"], "high");
        assert_eq!(rows[1]["context_window"], 128000);
        assert_eq!(rows[1]["max_context_window"], 160000);
        for m in &rows[1..] {
            assert!(m["default_reasoning_level"].is_null());
            assert_eq!(m["supported_reasoning_levels"], json!([]));
        }
    }

    #[test]
    fn configured_models_response_skips_hidden_catalog_model() {
        let config = config(&["codex-auto-review"]);

        let response = configured_models_response(&config);
        assert!(response["models"].as_array().unwrap().is_empty());
    }

    #[test]
    fn desktop_multimodal_follows_upstream_and_only_changes_input_capabilities() {
        let mut cfg = config(&["vision", "MiniMax-M4", "MiniMax-M3"]);
        let provider: ProviderConfig = toml::from_str(
            r#"
            name = "MiniMax"
            models = ["MiniMax-M4", "MiniMax-M3"]
            [modelAliases]
            vision = "MiniMax-M4"
        "#,
        )
        .unwrap();
        assert!(
            !toml::to_string(&provider)
                .unwrap()
                .contains("textOnlyModels")
        );
        cfg.providers.push(provider);
        let settings = ContextSettings::default();
        let catalog = |config: &AiGatewayConfig| response_with_etag(config, Some(&settings));
        let (mut before, old) = catalog(&cfg);
        for model in before["models"].as_array().unwrap() {
            assert_eq!(model["input_modalities"], json!(["text", "image", "audio"]));
            assert_eq!(model["supports_image_detail_original"], false);
        }
        cfg.providers[0]
            .text_only_models
            .insert("MiniMax-M4".into());
        let cfg: AiGatewayConfig = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
        let (after, new) = catalog(&cfg);
        assert_ne!(old, new);
        for i in [0, 1] {
            before["models"][i]["input_modalities"] = json!(["text"]);
        }
        assert_eq!(before, after);
        let mut other = cfg.providers[0].clone();
        other.name = "another".into();
        other.text_only_models.clear();
        let mut cfg = cfg;
        cfg.providers.push(other);
        assert_eq!(catalog(&cfg).1, old);
        cfg.providers[1].enabled = false;
        assert_eq!(catalog(&cfg).1, new);
    }

    #[test]
    fn dynamic_profiles_roundtrip_and_refresh_etag() {
        let mut config = config(&["new-model"]);
        let before = configured_models_etag(&config);
        config
            .codex_model_profiles
            .push(super::super::config::CodexModelProfile {
                id: "new-model".into(),
                display_name: "New Model".into(),
                context_window: Some(64000),
                max_context_window: Some(128000),
                supports_images: Some(true),
                supports_reasoning: Some(true),
                ..Default::default()
            });
        let encoded = toml::to_string(&config).unwrap();
        let decoded: AiGatewayConfig = toml::from_str(&encoded).unwrap();
        assert_eq!(decoded.codex_model_profiles, config.codex_model_profiles);
        assert_ne!(before, configured_models_etag(&decoded));
        let response = configured_models_response(&decoded);
        assert_eq!(response["models"][0]["display_name"], "New Model");
        assert_eq!(response["models"][0]["context_window"], 64000);
        assert_eq!(response["models"][0]["max_context_window"], 128000);
        assert_eq!(
            response["models"][0]["input_modalities"],
            json!(["text", "image"])
        );
        assert_eq!(response["models"][0]["default_reasoning_level"], "medium");
    }

    #[test]
    fn deepseek_models_preserve_apply_patch_tool_from_catalog() {
        let response = configured_models_response(&config(&["deepseek-v4-pro"]));
        let model = &response["models"][0];
        assert_eq!(model["apply_patch_tool_type"], "freeform");
        assert_eq!(model["supports_image_detail_original"], false);
        assert_eq!(model["input_modalities"], json!(["text"]));
        assert_eq!(model["web_search_tool_type"], "text");
        assert_eq!(model["supports_search_tool"], true);

        let vision_model =
            &configured_models_response(&config(&["deepseek-v4-flash"]))["models"][0];
        assert_eq!(vision_model["supports_image_detail_original"], true);
        assert_eq!(vision_model["input_modalities"], json!(["text", "image"]));
    }

    #[test]
    fn configured_models_response_returns_empty_when_no_models_configured() {
        let config = config(&[]);

        let response = configured_models_response(&config);
        assert!(response["models"].as_array().unwrap().is_empty());
    }

    #[test]
    fn kimi_model_uses_official_efforts_and_native_responses_tools() {
        let response = configured_models_response(&config(&["kimi-k3"]));
        let model = &response["models"][0];
        assert_eq!(model["slug"], "kimi-k3");
        assert_eq!(model["context_window"], 372_000);
        assert_eq!(model["max_context_window"], 372_000);
        assert_eq!(model["effective_context_window_percent"], 95);
        assert_eq!(model["default_reasoning_level"], "high");
        let efforts: Vec<_> = model["supported_reasoning_levels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|effort| effort["effort"].as_str().unwrap())
            .collect();
        assert_eq!(efforts, ["low", "high", "max"]);
        assert_eq!(model["input_modalities"], json!(["text", "image"]));
        assert_eq!(model["shell_type"], "shell_command");
        assert_eq!(
            model["truncation_policy"],
            json!({"mode":"bytes", "limit":10000})
        );
        assert_eq!(model["support_verbosity"], false);
        assert_eq!(model["supports_reasoning_summaries"], true);
        assert_eq!(model["default_reasoning_summary"], "none");
        assert!(
            !model["base_instructions"]
                .as_str()
                .unwrap()
                .trim()
                .is_empty()
        );
        for slug in ["deepseek-v4-pro", "deepseek-v4-flash"] {
            let deepseek = &configured_models_response(&config(&[slug]))["models"][0];
            assert_eq!(model["base_instructions"], deepseek["base_instructions"]);
        }
        assert_eq!(model["prefer_websockets"], false);
        assert_eq!(model["use_responses_lite"], false);
        assert_eq!(model["supports_search_tool"], false);
        assert_eq!(model["apply_patch_tool_type"], "freeform");
        assert_eq!(model["web_search_tool_type"], "text");
        assert_eq!(model["comp_hash"], "codexhub-kimi-summary-v1");
    }

    fn has_persistent(model: &Value) -> bool {
        model["supported_reasoning_levels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["effort"] == "persistent")
    }

    #[test]
    fn selection_is_the_only_source_and_keeps_the_first_spelling() {
        let mut cfg = config(&[]);
        cfg.providers.push(ProviderConfig {
            models: vec!["gpt-6.3-astra".into(), "extra".into()],
            ..Default::default()
        });
        cfg.codex_model_profiles.push(CodexModelProfile {
            id: "not-selected".into(),
            ..Default::default()
        });
        assert_eq!(configured_models_response(&cfg)["models"], json!([]));
        cfg.codex_visible_models = vec![
            "  Team ".into(),
            "".into(),
            "team".into(),
            "GPT-6.3-Astra".into(),
        ];
        let (response, etag) = configured_models_response_with_etag(&cfg);
        let rows = response["models"].as_array().unwrap();
        assert_eq!(selected_codex_model_ids(&cfg), ["Team", "GPT-6.3-Astra"]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["slug"], "Team");
        assert_eq!(rows[1]["priority"], 1);
        assert_eq!(rows[1]["slug"], "GPT-6.3-Astra");
        cfg.providers[0].models.push("another".into());
        assert_eq!(etag, configured_models_etag(&cfg));
    }

    #[test]
    fn claude_models_follow_the_upstream_target_and_desktop_overrides() {
        let mut cfg = config(&[
            "opus-5.5",
            "claude-sonnet-5",
            "my-writing",
            "sonnet-5",
            "claude-opus-4-8",
            "sonnet-4.6",
            "claude-opus-5-5-preview",
        ]);
        cfg.providers.push(ProviderConfig {
            provider_type: ProviderType::AnthropicMessages,
            model_aliases: [
                ("opus-5.5".into(), "vendor/Claude-Opus-5-5".into()),
                ("my-writing".into(), "vendor/claude-sonnet-5".into()),
            ]
            .into(),
            ..Default::default()
        });
        let response = configured_models_response(&cfg);
        let models = response["models"].as_array().unwrap();
        for (i, model) in models.iter().take(6).enumerate() {
            assert_eq!(model["comp_hash"], "codexhub-anthropic-summary-v1");
            assert_eq!(model["context_window"], 372_000);
            let opus = matches!(i, 0 | 4);
            assert_eq!(
                model["default_reasoning_level"],
                if opus { "xhigh" } else { "medium" }
            );
            let efforts = model["supported_reasoning_levels"].as_array().unwrap();
            assert_eq!(efforts.iter().any(|v| v["effort"] == "xhigh"), opus);
        }
        assert_eq!(models[6]["comp_hash"], "codexhub-dynamic-v1");
        let settings = ContextSettings {
            model_context_window: Some(128000),
            enabled_reasoning_efforts: vec!["high".into(), "xhigh".into()],
            ..Default::default()
        };
        let (desktop, _) = response_with_etag(&cfg, Some(&settings));
        assert_eq!(desktop["models"][2]["context_window"], 128000);
        assert_eq!(desktop["models"][2]["default_reasoning_level"], "high");
        assert_eq!(
            desktop["models"][2]["supported_reasoning_levels"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn only_astra_63_exposes_persistent_and_keeps_normal_defaults() {
        let cfg = config(&[
            "openai/gpt-6.3-astra",
            "gpt-6.2-astra",
            "gpt-6.2-sol",
            "gpt-6.1-sol",
            "gpt-6.3-astra-preview",
            "gpt-60",
            "team",
            "gpt-6.3-sol",
        ]);
        let response = configured_models_response(&cfg);
        let rows = response["models"].as_array().unwrap();
        let model = &rows[0];
        assert!(has_persistent(model));
        assert!(
            model["model_messages"]["persistent_instructions"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        );
        assert_eq!(model["default_reasoning_level"], "low");
        assert_eq!(model["minimal_client_version"], "0.177.0");
        assert_eq!(model["input_modalities"], json!(["text", "image", "audio"]));
        assert_eq!(
            model["model_messages"]["persistent_turn_budget"]["budget_seconds"],
            86400
        );
        assert!(
            model["experimental_supported_tools"]
                .as_array()
                .unwrap()
                .contains(&json!("clock"))
        );
        for m in &rows[1..] {
            assert!(!has_persistent(m));
            assert!(m["model_messages"]["persistent_turn_budget"].is_null());
        }
        for m in &rows[1..=2] {
            assert!(m["model_messages"]["persistent_instructions"].is_null());
            assert_eq!(m["minimal_client_version"], "0.166.0");
            assert_eq!(m["comp_hash"], "3000");
        }
        let messages = |index: usize| &rows[index]["model_messages"];
        assert_ne!(
            messages(0)["instructions_template"],
            messages(1)["instructions_template"]
        );
        assert!(messages(1)["approvals"].is_null());
        assert!(messages(2)["approvals"].is_object());
        for (i, window) in [272_000, 272_000, 500_000, 500_000].into_iter().enumerate() {
            assert_eq!(rows[i]["context_window"], window);
            assert_eq!(rows[i]["max_context_window"], 872_000);
        }
    }

    #[test]
    fn persistent_respects_upstream_protocol_and_user_overrides() {
        let mut cfg = config(&["team"]);
        let route = ProviderConfig {
            provider_type: ProviderType::OpenAiResponses,
            model_aliases: [("team".into(), "gpt-6.3-astra".into())].into(),
            ..Default::default()
        };
        cfg.providers.push(route.clone());
        let first = |cfg: &AiGatewayConfig| configured_models_response(cfg)["models"][0].take();
        let before = configured_models_etag(&cfg);
        assert!(has_persistent(&first(&cfg)));
        cfg.providers[0].provider_type = ProviderType::ChatCompletions;
        assert!(!has_persistent(&first(&cfg)));
        assert!(first(&cfg)["model_messages"]["persistent_instructions"].is_null());
        assert!(first(&cfg)["model_messages"]["persistent_turn_budget"].is_null());
        assert_ne!(before, configured_models_etag(&cfg));
        cfg.providers[0] = route.clone();
        cfg.providers.push(ProviderConfig {
            model_aliases: [("team".into(), "gpt-6.2-astra".into())].into(),
            ..route
        });
        assert!(!has_persistent(&first(&cfg)));
        cfg.providers[1].enabled = false;
        assert!(has_persistent(&first(&cfg)));
        cfg.codex_model_profiles.push(CodexModelProfile {
            id: "team".into(),
            display_name: "Private".into(),
            supports_reasoning: Some(false),
            supports_images: Some(false),
            context_window: Some(64000),
            ..Default::default()
        });
        let model = first(&cfg);
        assert_eq!(model["display_name"], "Private");
        assert_eq!(model["context_window"], 64000);
        assert_eq!(model["input_modalities"], json!(["text", "audio"]));
        assert_eq!(model["supported_reasoning_levels"], json!([]));
        assert!(model["model_messages"]["persistent_turn_budget"].is_null());
        cfg.codex_model_profiles[0].supports_reasoning = None;
        cfg.codex_model_profiles[0].capability_profile = Some("deepseek-v4-flash".into());
        assert!(!has_persistent(&first(&cfg)));
        cfg.codex_model_profiles[0].capability_profile = Some("gpt-6.3-astra".into());
        cfg.providers[0]
            .model_aliases
            .insert("team".into(), "gpt-6.2-astra".into());
        assert!(!has_persistent(&first(&cfg)));
    }
}
