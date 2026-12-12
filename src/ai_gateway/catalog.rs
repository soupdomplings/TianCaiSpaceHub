use std::collections::HashSet;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::config::{AiGatewayConfig, ProviderType};

mod capabilities;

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
    let models = selected_codex_model_ids(config)
        .into_iter()
        .enumerate()
        .map(|(priority, id)| model_for_id(config, &id, priority))
        .collect::<Vec<_>>();
    json!({ "models": models })
}

pub fn configured_models_etag(config: &AiGatewayConfig) -> String {
    configured_models_etag_from_response(&configured_models_response(config))
}

pub fn configured_models_response_with_etag(config: &AiGatewayConfig) -> (Value, String) {
    let response = configured_models_response(config);
    let etag = configured_models_etag_from_response(&response);
    (response, etag)
}

fn configured_models_etag_from_response(response: &Value) -> String {
    let serialized = serde_json::to_vec(response)
        .expect("configured models response should always serialize for etag");
    let digest = Sha256::digest(serialized);
    format!("\"sha256:{}\"", hex::encode(digest))
}

fn model_for_id(config: &AiGatewayConfig, id: &str, priority: usize) -> Value {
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
    let mut model = capabilities::descriptor(upstream, preset, persistent);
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
        if let Some(value) = profile.supports_images {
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
    fn configured_models_response_skips_hidden_catalog_model() {
        let config = config(&["codex-auto-review"]);

        let response = configured_models_response(&config);
        assert!(response["models"].as_array().unwrap().is_empty());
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
