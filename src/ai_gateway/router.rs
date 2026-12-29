use std::time::Instant;

use super::config::{
    AiGatewayConfig, GMCLAW_PROVIDER_NAME, ProviderConfig, ProviderType, WORKBUDDY_PROVIDER_NAME,
    gmclaw_provider_name, provider_route_id, select_by_priority, workbuddy_provider_name,
};
use super::error::GatewayError;
use super::routing_state::GatewayRoutingState;

pub fn resolve_desktop_provider_with_state<'a>(
    client: crate::desktop::clients::ClientId,
    entry: &str,
    model: &str,
    headers: &axum::http::HeaderMap,
    session: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let name = crate::desktop::models::name(client, entry)
        .map_err(|_| GatewayError::bad_request("客户端模型身份无效"))?;
    let provider = config
        .providers
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| GatewayError::invalid_model(model))?;
    let binding = provider
        .desktop_binding
        .as_ref()
        .ok_or_else(|| GatewayError::bad_request("客户端模型缺少受管身份"))?;
    let key = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .or_else(|| headers.get("x-api-key").and_then(|v| v.to_str().ok()));
    if binding.client != client || binding.id != entry || key != Some(binding.local_token.as_str())
    {
        return Err(GatewayError::upstream(
            axum::http::StatusCode::UNAUTHORIZED,
            "客户端接入凭据不匹配，请在 Hub 重新配置此模型",
        ));
    }
    resolve_provider_with_state_matching(model, session, config, state, now, |p| p.name == name)
}

/// 根据 model 名选择 provider（无状态版本），找不到则返回错误。
pub fn resolve_provider<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
) -> Result<&'a ProviderConfig, GatewayError> {
    config
        .select_provider_for_session(model, session_id)
        .ok_or_else(|| GatewayError::invalid_model(model))
}

/// 状态感知的路由选择：熔断健康过滤 + 会话粘性 + 权重优先级。
///
/// 顺序：
/// 1. 候选 = enabled && matches_model。
/// 2. healthy = 候选中未被拉黑的。
/// 3. 粘性：若该 session 已绑定某 route 且它在 healthy 中，直接复用（保 cache）。
/// 4. 否则在 healthy 中按优先级（权重降序 + 同权重 HRW）选，并写入绑定。
/// 5. 兜底：healthy 为空（全被拉黑）时，忽略健康在全部候选里按优先级选。
///
/// 返回选中的 provider 及其 `route_id`（供调用方在请求结束时反馈成功/失败）。
pub fn resolve_provider_with_state<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        !provider.is_client_reserved()
    })
}

/// Check actual message parts, not strings mentioning media or image-generation tools.
#[derive(Clone, Copy, Default)]
pub(super) struct MediaInput {
    image: bool,
    audio: bool,
}

impl MediaInput {
    pub(super) fn from_request(request: &serde_json::Value) -> Self {
        let mut media = Self::default();
        for item in request
            .get("input")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            let parts = item
                .get("content")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten();
            for part in std::iter::once(item).chain(parts) {
                match part.get("type").and_then(|v| v.as_str()) {
                    Some("input_image" | "image_url") => media.image = true,
                    Some("input_audio") => media.audio = true,
                    _ => {}
                }
            }
        }
        media
    }

    pub(super) fn check(self, provider: &ProviderConfig, model: &str) -> Result<(), GatewayError> {
        if (self.image || self.audio)
            && provider.has_model_input_switch()
            && provider
                .resolve_upstream_model(model)
                .is_some_and(|id| !provider.allows_multimodal(id))
        {
            return Err(GatewayError::bad_request(
                "此模型仅允许文字输入。请在「模型与渠道」的厂商模型列表开启多模态，或移除图片和音频。",
            ));
        }
        if self.audio && provider.provider_type == ProviderType::AnthropicMessages {
            return Err(GatewayError::bad_request(
                "当前 Anthropic Messages 渠道无法转发音频，请切换到支持音频输入的渠道。",
            ));
        }
        Ok(())
    }
}

pub(super) fn resolve_input_provider<'a>(
    model: &str,
    session: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
    media: MediaInput,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let mut rejected = None;
    let result = resolve_provider_with_state_matching(model, session, config, state, now, |p| {
        if p.is_client_reserved() {
            return false;
        }
        if let Err(error) = media.check(p, model) {
            rejected = Some(error);
            return false;
        }
        true
    });
    result.map_err(|err| rejected.unwrap_or(err))
}

/// 与普通状态路由相同，但只在指定 provider 类型中选择。
pub fn resolve_provider_with_state_for_type<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
    provider_type: &ProviderType,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        !provider.is_client_reserved()
            && (&provider.provider_type == provider_type
                || (provider_type == &ProviderType::OpenAiResponses
                    && provider.provider_type.is_openai()))
    })
}

/// Selects the provider reserved for the WorkBuddy compatibility endpoint.
pub fn resolve_workbuddy_provider_with_state<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        provider.name.eq_ignore_ascii_case(WORKBUDDY_PROVIDER_NAME)
    })
}

/// An entry may use the same model as another entry without sharing its route.
/// Missing, disabled or mismatched entries never fall back to another client.
pub fn resolve_workbuddy_entry_provider_with_state<'a>(
    entry_id: &str,
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let name = workbuddy_provider_name(entry_id)
        .ok_or_else(|| GatewayError::bad_request("WorkBuddy 条目身份无效"))?;
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        provider.name.eq_ignore_ascii_case(&name)
    })
}

/// GMClaw must never fall back to a Codex or WorkBuddy channel.
pub fn resolve_gmclaw_provider_with_state<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        provider.name.eq_ignore_ascii_case(GMCLAW_PROVIDER_NAME)
    })
}

/// Each GMClaw entry has an independent route even when model names are equal.
pub fn resolve_gmclaw_entry_provider_with_state<'a>(
    entry_id: &str,
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let name = gmclaw_provider_name(entry_id)
        .ok_or_else(|| GatewayError::bad_request("天工 Claw 条目身份无效"))?;
    resolve_provider_with_state_matching(model, session_id, config, state, now, |provider| {
        provider.name.eq_ignore_ascii_case(&name)
    })
}

pub(super) fn resolve_provider_with_state_matching<'a>(
    model: &str,
    session_id: Option<&str>,
    config: &'a AiGatewayConfig,
    state: &mut GatewayRoutingState,
    now: Instant,
    mut matches: impl FnMut(&ProviderConfig) -> bool,
) -> Result<(&'a ProviderConfig, String), GatewayError> {
    let candidates: Vec<&ProviderConfig> = config
        .providers
        .iter()
        .filter(|provider| provider.enabled && provider.matches_model(model) && matches(provider))
        .collect();
    if candidates.is_empty() {
        return Err(GatewayError::invalid_model(model));
    }

    let session_id = session_id.map(str::trim).filter(|value| !value.is_empty());
    let healthy: Vec<&ProviderConfig> = candidates
        .iter()
        .copied()
        .filter(|provider| !state.is_blacklisted(&provider_route_id(provider), now))
        .collect();

    // 粘性：只要绑定的 route 还健康且仍服务该 model，就继续用它。
    if let Some(sid) = session_id
        && let Some(bound) = state.binding_for(sid, now)
        && let Some(provider) = healthy
            .iter()
            .copied()
            .find(|provider| provider_route_id(provider) == bound)
    {
        let route_id = bound.to_string();
        state.bind(sid, &route_id, now);
        return Ok((provider, route_id));
    }

    // 否则按优先级在健康集里选；全被拉黑时退回到全部候选（宁可试也不 500）。
    let pool = if healthy.is_empty() {
        &candidates
    } else {
        &healthy
    };
    let selected = select_by_priority(pool, session_id).ok_or_else(|| {
        // pool 非空时 select_by_priority 必返回 Some，此分支理论不可达。
        GatewayError::invalid_model(model)
    })?;
    let route_id = provider_route_id(selected);
    if let Some(sid) = session_id {
        state.bind(sid, &route_id, now);
    }
    Ok((selected, route_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_gateway::routing_state::{COOLDOWN, FAILURE_THRESHOLD};
    use std::time::Duration;

    fn provider(name: &str, weight: u32, model: &str) -> ProviderConfig {
        ProviderConfig {
            name: name.into(),
            provider_type: ProviderType::OpenAiResponses,
            base_url: format!("https://{name}.example.com"),
            models: vec![model.into()],
            weight,
            ..Default::default()
        }
    }

    fn config(providers: Vec<ProviderConfig>) -> AiGatewayConfig {
        AiGatewayConfig {
            enabled: true,
            providers,
            ..Default::default()
        }
    }

    #[test]
    fn multimodal_input_does_not_follow_a_text_only_sticky_alias() {
        use serde_json::json;
        let mut text = provider("text", 200, "base");
        text.model_aliases.insert("alias".into(), "base".into());
        text.text_only_models.insert("base".into());
        let mut cfg = config(vec![text, provider("vision", 100, "alias")]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        let mut route = |cfg: &AiGatewayConfig, input: serde_json::Value| {
            let media = MediaInput::from_request(
                &json!({"input":input,"tools":[{"type":"image_generation"}]}),
            );
            resolve_input_provider("alias", Some("s"), cfg, &mut state, now, media)
                .map(|(p, _)| p.name.clone())
        };
        assert_eq!(route(&cfg, json!("input_audio")).unwrap(), "text");
        let image = json!([{"role":"user","content":[{"type":"input_image","image_url":"data:image/png;base64,QQ=="}]}]);
        assert_eq!(route(&cfg, image.clone()).unwrap(), "vision");
        cfg.providers[1].provider_type = ProviderType::AnthropicMessages;
        let audio = json!([{"type":"input_audio","input_audio":{"data":"QQ==","format":"wav"}}]);
        assert!(route(&cfg, audio).is_err());
        cfg.providers[1].enabled = false;
        assert!(route(&cfg, image).unwrap_err().message.contains("多模态"));
    }

    #[test]
    fn priority_selects_highest_weight() {
        let cfg = config(vec![
            provider("openai", 100, "m"),
            provider("deepseek", 99, "m"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        let (p, _) = resolve_provider_with_state("m", Some("s1"), &cfg, &mut state, now).unwrap();
        assert_eq!(p.name, "openai");
    }

    #[test]
    fn sticky_keeps_channel_even_if_higher_weight_healthy() {
        let cfg = config(vec![
            provider("openai", 100, "m"),
            provider("deepseek", 99, "m"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        // 人为把 session 绑定到低权重的 deepseek。
        let deepseek_route = provider_route_id(&cfg.providers[1]);
        state.bind("s1", &deepseek_route, now);
        let (p, _) = resolve_provider_with_state("m", Some("s1"), &cfg, &mut state, now).unwrap();
        // 粘性优先：即使 openai 权重更高且健康，也留在 deepseek。
        assert_eq!(p.name, "deepseek");
    }

    #[test]
    fn blacklisted_channel_fails_over_to_next() {
        let cfg = config(vec![
            provider("openai", 100, "m"),
            provider("deepseek", 99, "m"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        let openai_route = provider_route_id(&cfg.providers[0]);
        for _ in 0..FAILURE_THRESHOLD {
            state.record_failure(&openai_route, now);
        }
        let (p, _) = resolve_provider_with_state("m", Some("s1"), &cfg, &mut state, now).unwrap();
        assert_eq!(p.name, "deepseek");

        // 冷却后 openai 恢复；但 session 已粘到 deepseek，仍留 deepseek。
        let later = now + COOLDOWN + Duration::from_secs(1);
        let (p2, _) =
            resolve_provider_with_state("m", Some("s1"), &cfg, &mut state, later).unwrap();
        assert_eq!(p2.name, "deepseek");
    }

    #[test]
    fn all_blacklisted_falls_back_to_priority() {
        let cfg = config(vec![
            provider("openai", 100, "m"),
            provider("deepseek", 99, "m"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        for p in &cfg.providers {
            let route = provider_route_id(p);
            for _ in 0..FAILURE_THRESHOLD {
                state.record_failure(&route, now);
            }
        }
        // 全被拉黑：忽略健康，按优先级兜底选最高权重。
        let (p, _) = resolve_provider_with_state("m", Some("s1"), &cfg, &mut state, now).unwrap();
        assert_eq!(p.name, "openai");
    }

    #[test]
    fn unknown_model_errors() {
        let cfg = config(vec![provider("openai", 100, "m")]);
        let mut state = GatewayRoutingState::default();
        assert!(
            resolve_provider_with_state("nope", Some("s1"), &cfg, &mut state, Instant::now())
                .is_err()
        );
    }

    #[test]
    fn provider_type_filter_ignores_sticky_incompatible_route() {
        let openai = provider("openai", 50, "m");
        let mut grok = provider("grok", 100, "m");
        grok.provider_type = ProviderType::GrokResponses;
        let cfg = config(vec![openai, grok]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        let grok_route = provider_route_id(&cfg.providers[1]);
        state.bind("s1", &grok_route, now);

        let (selected, _) = resolve_provider_with_state_for_type(
            "m",
            Some("s1"),
            &cfg,
            &mut state,
            now,
            &ProviderType::OpenAiResponses,
        )
        .unwrap();

        assert_eq!(selected.name, "openai");
    }

    #[test]
    fn codex_workbuddy_and_gmclaw_routes_are_isolated_for_the_same_model() {
        let codex = provider("codex-provider", 1, "gpt-5.6-sol");
        let workbuddy = provider("workbuddy", 10_000, "gpt-5.6-sol");
        let gmclaw = provider("gmclaw", 20_000, "gpt-5.6-sol");
        let cfg = config(vec![codex, workbuddy, gmclaw]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();

        let (codex_selected, _) =
            resolve_provider_with_state("gpt-5.6-sol", Some("shared"), &cfg, &mut state, now)
                .unwrap();
        assert_eq!(codex_selected.name, "codex-provider");

        let (workbuddy_selected, _) = resolve_workbuddy_provider_with_state(
            "gpt-5.6-sol",
            Some("workbuddy:shared"),
            &cfg,
            &mut state,
            now,
        )
        .unwrap();
        assert_eq!(workbuddy_selected.name, "workbuddy");
        let (gmclaw_selected, _) = resolve_gmclaw_provider_with_state(
            "gpt-5.6-sol",
            Some("gmclaw:shared"),
            &cfg,
            &mut state,
            now,
        )
        .unwrap();
        assert_eq!(gmclaw_selected.name, "gmclaw");
        assert_eq!(
            cfg.select_provider("gpt-5.6-sol").unwrap().name,
            "codex-provider"
        );
    }

    #[test]
    fn responses_type_filter_keeps_account_and_workbuddy_routes_isolated() {
        let mut account = provider("account", 1, "gpt-6-luna");
        account.provider_type = ProviderType::ChatGptResponses;
        let mut workbuddy = provider("workbuddy", 10_000, "gpt-6-luna");
        workbuddy.provider_type = ProviderType::ChatGptResponses;
        let cfg = config(vec![account, workbuddy]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        state.bind("shared", &provider_route_id(&cfg.providers[1]), now);
        let (selected, _) = resolve_provider_with_state_for_type(
            "gpt-6-luna",
            Some("shared"),
            &cfg,
            &mut state,
            now,
            &ProviderType::OpenAiResponses,
        )
        .unwrap();
        assert_eq!(selected.name, "account");
        let (selected, _) = resolve_workbuddy_provider_with_state(
            "gpt-6-luna",
            Some("workbuddy:shared"),
            &cfg,
            &mut state,
            now,
        )
        .unwrap();
        assert_eq!(selected.name, "workbuddy");
    }

    #[test]
    fn workbuddy_route_does_not_fall_back_to_codex_provider() {
        let cfg = config(vec![provider("codex-provider", 100, "gpt-5.6-sol")]);
        let mut state = GatewayRoutingState::default();

        assert!(
            resolve_workbuddy_provider_with_state(
                "gpt-5.6-sol",
                Some("workbuddy:session"),
                &cfg,
                &mut state,
                Instant::now(),
            )
            .is_err()
        );
        assert!(
            resolve_gmclaw_provider_with_state(
                "gpt-5.6-sol",
                Some("gmclaw:session"),
                &cfg,
                &mut state,
                Instant::now(),
            )
            .is_err()
        );
    }

    #[test]
    fn gmclaw_entry_routes_are_exact_even_for_same_model_and_session() {
        let cfg = config(vec![
            provider("codex", 1, "same-model"),
            provider("gmclaw", 10, "same-model"),
            provider("gmclaw:entry-a", 100, "same-model"),
            provider("gmclaw:entry-b", 10_000, "same-model"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        for entry_id in ["entry-a", "entry-b", "entry-a"] {
            let (selected, _) = resolve_gmclaw_entry_provider_with_state(
                entry_id,
                "same-model",
                Some("shared"),
                &cfg,
                &mut state,
                now,
            )
            .unwrap();
            assert_eq!(selected.name, format!("gmclaw:{entry_id}"));
        }
        assert_eq!(
            resolve_gmclaw_provider_with_state("same-model", Some("shared"), &cfg, &mut state, now)
                .unwrap()
                .0
                .name,
            "gmclaw"
        );
        assert_eq!(
            resolve_provider_with_state("same-model", Some("shared"), &cfg, &mut state, now)
                .unwrap()
                .0
                .name,
            "codex"
        );
        assert!(
            resolve_gmclaw_entry_provider_with_state(
                "missing",
                "same-model",
                Some("shared"),
                &cfg,
                &mut state,
                now
            )
            .is_err()
        );
        assert!(
            resolve_gmclaw_entry_provider_with_state(
                "../entry-a",
                "same-model",
                None,
                &cfg,
                &mut state,
                now
            )
            .is_err()
        );
        let only_entries = config(vec![provider("gmclaw:entry-a", 100, "same-model")]);
        assert!(
            resolve_gmclaw_provider_with_state("same-model", None, &only_entries, &mut state, now)
                .is_err()
        );
        assert!(
            resolve_provider_with_state("same-model", None, &only_entries, &mut state, now)
                .is_err()
        );
    }

    #[test]
    fn workbuddy_entries_stay_isolated_across_clients_and_sticky_routes() {
        let mut disabled = provider("workbuddy:disabled", 50_000, "same-model");
        disabled.enabled = false;
        let cfg = config(vec![
            provider("codex", 1, "same-model"),
            provider("workbuddy", 10, "same-model"),
            provider("workbuddy:entry-a", 100, "same-model"),
            provider("workbuddy:entry-b", 10_000, "same-model"),
            provider("gmclaw", 20_000, "same-model"),
            provider("gmclaw:entry-a", 30_000, "same-model"),
            disabled,
            provider("workbuddy:../invalid", 60_000, "same-model"),
        ]);
        let mut state = GatewayRoutingState::default();
        let now = Instant::now();
        for entry_id in ["entry-a", "entry-b", "entry-a"] {
            // The same session is deliberately bound to a different entry.
            // Neither stickiness nor provider weight may override the endpoint.
            let (selected, _) = resolve_workbuddy_entry_provider_with_state(
                entry_id,
                "same-model",
                Some("shared"),
                &cfg,
                &mut state,
                now,
            )
            .unwrap();
            assert_eq!(selected.name, format!("workbuddy:{entry_id}"));
        }
        assert_eq!(
            resolve_workbuddy_provider_with_state(
                "same-model",
                Some("shared"),
                &cfg,
                &mut state,
                now
            )
            .unwrap()
            .0
            .name,
            "workbuddy"
        );
        assert_eq!(
            resolve_gmclaw_provider_with_state("same-model", Some("shared"), &cfg, &mut state, now)
                .unwrap()
                .0
                .name,
            "gmclaw"
        );
        assert_eq!(
            resolve_provider_with_state("same-model", Some("shared"), &cfg, &mut state, now)
                .unwrap()
                .0
                .name,
            "codex"
        );
        assert_eq!(cfg.select_provider("same-model").unwrap().name, "codex");
        assert_eq!(
            resolve_provider_with_state_for_type(
                "same-model",
                Some("shared"),
                &cfg,
                &mut state,
                now,
                &ProviderType::OpenAiResponses,
            )
            .unwrap()
            .0
            .name,
            "codex"
        );
        for entry_id in ["missing", "disabled", "../invalid"] {
            assert!(
                resolve_workbuddy_entry_provider_with_state(
                    entry_id,
                    "same-model",
                    Some("shared"),
                    &cfg,
                    &mut state,
                    now,
                )
                .is_err()
            );
        }
        assert!(
            resolve_workbuddy_entry_provider_with_state(
                "entry-a",
                "other-model",
                None,
                &cfg,
                &mut state,
                now,
            )
            .is_err()
        );

        let only_entries = config(vec![
            provider("workbuddy:entry-a", 100, "same-model"),
            provider("gmclaw:entry-a", 100, "same-model"),
        ]);
        assert!(
            resolve_workbuddy_provider_with_state(
                "same-model",
                None,
                &only_entries,
                &mut state,
                now,
            )
            .is_err()
        );
        assert!(
            resolve_provider_with_state("same-model", None, &only_entries, &mut state, now,)
                .is_err()
        );
    }
}
