//! Read-only image route diagnostics. Only the gateway router selects a channel.
use super::{ImageEndpoint, uses_client_default};
use crate::ai_gateway::{
    config::{AiGatewayConfig, ProviderConfig, ProviderType},
    error::GatewayError,
};

pub(crate) const LEGACY: &str = "gpt-image-2";
pub(crate) const SHORT_LEGACY: &str = "image2";
pub(crate) const SUNBURST: &str = "gpt-image-2.6-sunburst";

/// Only suggest an alternative when the public ID has no competing mapping.
fn suggest_sunburst(config: &AiGatewayConfig, model: &str) -> bool {
    if config
        .codex_image_model
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty())
        || !uses_client_default(Some(model))
    {
        return false;
    }
    let mut found = false;
    for p in config
        .providers
        .iter()
        .filter(|p| p.enabled && !p.is_client_reserved())
    {
        if p.matches_model(model) {
            return false;
        }
        let Some(wire) = p.resolve_upstream_model(SUNBURST) else {
            continue;
        };
        if !p.is_client_model_source()
            || p.provider_type != ProviderType::OpenAiResponses
            || !wire.eq_ignore_ascii_case(SUNBURST)
        {
            return false;
        }
        found = true;
    }
    found
}

pub(crate) fn missing_model_message(config: &AiGatewayConfig, model: &str) -> String {
    let disabled = config
        .providers
        .iter()
        .any(|p| !p.enabled && !p.is_client_reserved() && p.matches_model(model));
    let reason = if disabled {
        "匹配的渠道均已停用，请在「模型与渠道」中启用相应渠道"
    } else {
        "没有匹配的渠道，请在「模型与渠道」中添加这个型号或别名"
    };
    let mut message = format!("独立生图/改图模型「{model}」{reason}。");
    if suggest_sunburst(config, model) {
        message.push_str(&format!(
            "也可在「接入设置 → 默认生图模型」中手动选择 {SUNBURST}。"
        ));
    }
    message
}

/// Only annotate the user-facing message, after recording the routing outcome.
pub(crate) fn explain_failure(
    error: &mut GatewayError,
    provider: &ProviderConfig,
    endpoint: ImageEndpoint,
) {
    let status = error.status.as_u16();
    let code = error.code.to_ascii_lowercase();
    let detail = error.message.trim();
    let lower = detail.to_ascii_lowercase();
    let hint = match status {
        401 | 403 => "渠道拒绝访问，请检查渠道凭据和生图权限。",
        429 => "渠道已限流或额度不足，请检查配额或稍后重试。",
        408 | 504 => "请求超时，请检查网络和渠道响应时间。",
        _ if matches!(
            code.as_str(),
            "model_not_found" | "invalid_model" | "unsupported_model" | "model_not_supported"
        ) || lower.contains("model is not supported")
            || lower.contains("unsupported model")
            || lower.contains("不支持该模型") =>
        {
            "渠道未提供该型号或无权使用，请核对实际转发的模型和别名。"
        }
        405 | 501 => "渠道未接受此接口或请求方法，请核对 Images 接口支持情况。",
        _ if matches!(
            code.as_str(),
            "unsupported_endpoint" | "endpoint_not_supported"
        ) || lower.contains("unsupported endpoint")
            || lower.contains("不支持该接口") =>
        {
            "渠道不支持此接口，请确认渠道是否提供相应的 Images 接口。"
        }
        404 => "未找到资源，请核对渠道地址、Images 接口路径和实际转发的模型。",
        502 if error.provider.is_none() => "渠道通信失败，请检查网络、代理和渠道地址。",
        500..=599 => "渠道服务异常，请稍后重试或查看渠道状态。",
        _ => "渠道请求失败，请核对图片参数和渠道要求。",
    };
    // Transport errors may contain the request URL. Never copy echoed credentials,
    // image payloads or long/HTML error pages into the diagnostic.
    let safe_detail = error.provider.is_some()
        && !detail.is_empty()
        && detail.len() <= 512
        && (provider.api_key.is_empty() || !detail.contains(&provider.api_key))
        && ![
            "https:",
            "http:",
            "data:",
            "base64",
            "b64_json",
            "bearer ",
            "sk-",
            "<html",
            "<!doctype",
        ]
        .iter()
        .any(|s| lower.contains(s));
    let mut message = format!("{}（HTTP {status}）：{hint}", endpoint.path());
    if safe_detail {
        message.push_str(" 上游：");
        message.push_str(detail);
    }
    error.message = message;
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn suggestions_require_unambiguous_public_api_support_and_no_preference() {
        let mut config = AiGatewayConfig {
            providers: vec![ProviderConfig {
                name: "art".into(),
                models: vec![SUNBURST.into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(suggest_sunburst(&config, LEGACY) && suggest_sunburst(&config, SHORT_LEGACY));
        assert!(!suggest_sunburst(&config, "gpt-image-2-custom"));
        config.providers[0]
            .model_aliases
            .insert(LEGACY.into(), SUNBURST.into());
        assert!(!suggest_sunburst(&config, LEGACY));
        config.providers[0].model_aliases.clear();
        config.codex_image_model = Some(LEGACY.into());
        assert!(!suggest_sunburst(&config, LEGACY));
        config.codex_image_model = None;
        config.providers[0].enabled = false;
        assert!(!suggest_sunburst(&config, LEGACY));
        config.providers[0].enabled = true;
        config.providers[0].provider_type = ProviderType::ChatGptResponses;
        assert!(!suggest_sunburst(&config, LEGACY));
        config.providers[0].provider_type = ProviderType::OpenAiResponses;
        config.providers[0].name = "Codex · art · 123abc".into();
        config.providers[0]
            .model_aliases
            .insert("art-123abc".into(), SUNBURST.into());
        assert!(!suggest_sunburst(&config, LEGACY));
        config.providers[0].name = "public".into();
        config.providers.push(config.providers[0].clone());
        assert!(suggest_sunburst(&config, LEGACY));
        config.providers[1]
            .model_aliases
            .insert(SUNBURST.into(), "another-model".into());
        assert!(!suggest_sunburst(&config, LEGACY));
    }

    #[test]
    fn endpoint_errors_distinguish_access_limits_transport_and_ambiguous_404() {
        let provider = ProviderConfig {
            api_key: "test-private-key".into(),
            ..Default::default()
        };
        for (status, code, hint) in [
            (401, "invalid_api_key", "凭据"),
            (403, "denied", "权限"),
            (429, "quota", "限流"),
            (404, "not_found", "核对渠道地址"),
            (404, "model_not_found", "别名"),
            (400, "unsupported_endpoint", "不支持此接口"),
            (504, "gateway_timeout", "超时"),
            (503, "unavailable", "服务异常"),
        ] {
            let mut error = GatewayError::upstream_provider(
                StatusCode::from_u16(status).unwrap(),
                "test",
                "test-private-key",
                None,
                Some(code.into()),
            );
            explain_failure(&mut error, &provider, ImageEndpoint::Edits);
            assert!(error.message.contains(hint) && error.message.contains("images/edits"));
            assert!(!error.message.contains("test-private-key"));
        }
        let mut transport =
            GatewayError::upstream(StatusCode::BAD_GATEWAY, "https://private.invalid");
        explain_failure(&mut transport, &provider, ImageEndpoint::Generations);
        assert!(
            transport.message.contains("网络") && !transport.message.contains("private.invalid")
        );
    }
}
