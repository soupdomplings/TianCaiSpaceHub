use std::{
    io::{Cursor, Read},
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

use axum::{
    Json,
    body::{Bytes, to_bytes},
    extract::{Path, Query, RawQuery, State},
    http::{
        HeaderMap, HeaderName, HeaderValue,
        header::{CONTENT_ENCODING, ETAG},
    },
    response::{IntoResponse, Response},
};
use serde::{Deserialize, de::IntoDeserializer};
use serde_json::json;
use tracing::info;

use crate::app_state::SharedState;

use super::catalog::{desktop_models_etag, desktop_models_with_etag};
use super::config::{ProviderConfig, ProviderType};
use super::context::GatewayContext;
use super::error::GatewayError;
use super::model::GatewayRequest;
use super::providers::{
    anthropic_messages, deepseek_chat, openai_alpha_search, openai_images, openai_responses,
};
use super::request_log::{
    self, RequestLogContext, RequestLogModel, RequestLogRecord, RequestLogStore, RequestLogUpdate,
};
use super::responses_lite_tools::prepare_for_provider;
use super::router::{
    resolve_gmclaw_entry_provider_with_state, resolve_gmclaw_provider_with_state,
    resolve_provider_with_state, resolve_provider_with_state_for_type,
    resolve_workbuddy_entry_provider_with_state, resolve_workbuddy_provider_with_state,
};
use super::workbuddy;

static AI_GATEWAY_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
const MAX_DECOMPRESSED_REQUEST_BODY_BYTES: usize = 512 * 1024 * 1024;

/// POST /ai-gateway/v1/alpha/search
pub async fn handle_alpha_search(
    State(state): State<SharedState>,
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let started_at = Instant::now();
    let created_at_ms = request_log::now_ms();
    let body = match decode_request_body(&headers, body) {
        Ok(body) => body,
        Err(error) => return error.into_response(),
    };
    let config = state.config.lock().await;
    let gateway_config = config.ai_gateway.clone();
    let request_logging_enabled = gateway_config.request_logging_enabled;
    let request_log_details_enabled = gateway_config.request_log_details_enabled;
    drop(config);

    let inspection = match openai_alpha_search::inspect_request(&body) {
        Ok(inspection) => inspection,
        Err(error) => return error.into_response(),
    };
    let request_model = inspection.model.clone();
    let context = GatewayContext::extract(&headers, None).with_state(&state);
    let routing_session_id = context
        .session_id
        .as_deref()
        .or(inspection.session_id.as_deref());
    let routing_now = Instant::now();
    let (provider, route_id) = {
        let mut routing = state.ai_gateway_routing.lock().await;
        routing.evict_stale(routing_now);
        match resolve_provider_with_state_for_type(
            &request_model,
            routing_session_id,
            &gateway_config,
            &mut routing,
            routing_now,
            &ProviderType::OpenAiResponses,
        ) {
            Ok(result) => result,
            Err(error) => {
                drop(routing);
                let log_context = request_logging_enabled
                    .then(|| {
                        insert_initial_alpha_search_log(
                            &state.ai_gateway_request_logs,
                            &context,
                            &headers,
                            &request_model,
                            None,
                            &inspection.body,
                            started_at,
                            created_at_ms,
                            request_log_details_enabled,
                        )
                    })
                    .flatten();
                update_failed_log(&log_context, &error.message);
                return error.into_response();
            }
        }
    };
    let upstream_model = provider
        .resolve_upstream_model(&request_model)
        .unwrap_or(request_model.as_str())
        .to_string();

    info!(
        model = %request_model,
        upstream_model = %upstream_model,
        provider = %provider.name,
        "ai-gateway alpha search request routed"
    );

    context.bind_activity(&request_model, provider, &route_id);
    let log_context = request_logging_enabled
        .then(|| {
            insert_initial_alpha_search_log(
                &state.ai_gateway_request_logs,
                &context,
                &headers,
                &request_model,
                Some(provider),
                &inspection.body,
                started_at,
                created_at_ms,
                request_log_details_enabled,
            )
        })
        .flatten();
    let client = crate::outbound_http::get();
    let result = openai_alpha_search::passthrough(
        &client,
        &context,
        inspection.body,
        &upstream_model,
        provider,
        raw_query.as_deref(),
        log_context.clone(),
    )
    .await;
    let outcome = match &result {
        Ok(response) => classify_response_status(response.status()),
        Err(error) if is_circuit_breaker_failure(error.status) => RoutingOutcome::UpstreamFailure,
        Err(_) => RoutingOutcome::Ignore,
    };
    record_routing_outcome(&state, &route_id, outcome).await;
    match result {
        Ok(response) => response,
        Err(error) => {
            update_failed_log(&log_context, &error.message);
            error.into_response()
        }
    }
}

/// POST /ai-gateway/v1/images/generations
pub async fn handle_image_generations(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_image_request(
        state,
        headers,
        body,
        openai_images::ImageEndpoint::Generations,
    )
    .await
}

/// POST /ai-gateway/v1/images/edits
pub async fn handle_image_edits(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_image_request(state, headers, body, openai_images::ImageEndpoint::Edits).await
}

async fn handle_image_request(
    state: SharedState,
    headers: HeaderMap,
    body: Bytes,
    endpoint: openai_images::ImageEndpoint,
) -> Response {
    let started_at = Instant::now();
    let created_at_ms = request_log::now_ms();
    let config = state.config.lock().await;
    let gateway_config = config.ai_gateway.clone();
    let request_logging_enabled = gateway_config.request_logging_enabled;
    let request_log_details_enabled = gateway_config.request_log_details_enabled;
    drop(config);

    let default =
        openai_images::codex_default_model(gateway_config.codex_image_model.as_deref(), &headers);
    let inspection = match openai_images::inspect_request(&body, endpoint, default) {
        Ok(inspection) => inspection,
        Err(error) => return error.into_response(),
    };
    let request_model = inspection.model.clone();

    let context = GatewayContext::extract(&headers, None).with_state(&state);
    let routing_now = Instant::now();
    let (provider, route_id) = {
        let mut routing = state.ai_gateway_routing.lock().await;
        routing.evict_stale(routing_now);
        match resolve_provider_with_state(
            &request_model,
            context.session_id.as_deref(),
            &gateway_config,
            &mut routing,
            routing_now,
        ) {
            Ok(result) => result,
            Err(mut error) => {
                drop(routing);
                if openai_images::is_managed(&headers) && error.code == "invalid_model" {
                    error.message = openai_images::routing::missing_model_message(
                        &gateway_config,
                        &request_model,
                    );
                }
                let log_context = request_logging_enabled
                    .then(|| {
                        insert_initial_image_log(
                            &state.ai_gateway_request_logs,
                            &context,
                            &headers,
                            &request_model,
                            None,
                            endpoint,
                            &inspection.sanitized_log,
                            started_at,
                            created_at_ms,
                            request_log_details_enabled,
                        )
                    })
                    .flatten();
                update_failed_log(&log_context, &error.message);
                return error.into_response();
            }
        }
    };
    let upstream_model = provider
        .resolve_upstream_model(&request_model)
        .unwrap_or(request_model.as_str())
        .to_string();

    info!(
        model = %request_model,
        upstream_model = %upstream_model,
        provider = %provider.name,
        endpoint = endpoint.path(),
        "ai-gateway image request routed"
    );

    context.bind_activity(&request_model, provider, &route_id);
    let log_context = request_logging_enabled
        .then(|| {
            insert_initial_image_log(
                &state.ai_gateway_request_logs,
                &context,
                &headers,
                &request_model,
                Some(provider),
                endpoint,
                &inspection.sanitized_log,
                started_at,
                created_at_ms,
                request_log_details_enabled,
            )
        })
        .flatten();
    let upstream_request_log = request_log_details_enabled.then(|| {
        let mut value = inspection.sanitized_log.clone();
        value["model"] = json!(upstream_model);
        value
    });

    let client = crate::outbound_http::get();
    let result = openai_images::passthrough(
        &client,
        &context,
        body,
        inspection.original_model.as_deref(),
        &upstream_model,
        provider,
        endpoint,
        log_context.clone(),
        upstream_request_log,
    )
    .await;
    let outcome = classify_outcome(&result);
    record_routing_outcome(&state, &route_id, outcome).await;
    match result {
        Ok(response) => response,
        Err(mut error) => {
            if openai_images::is_managed(&headers) {
                openai_images::routing::explain_failure(&mut error, provider, endpoint);
            }
            update_failed_log(&log_context, &error.message);
            error.into_response()
        }
    }
}

/// POST /ai-gateway/v1/responses/compact
pub async fn handle_responses_compact(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let started_at = Instant::now();
    let created_at_ms = request_log::now_ms();
    let config = state.config.lock().await;
    let gw_config = config.ai_gateway.clone();
    let request_logging_enabled = gw_config.request_logging_enabled;
    let request_log_details_enabled = gw_config.request_log_details_enabled;
    drop(config);
    let models_etag = desktop_models_etag(&gw_config);
    let in_flight = AI_GATEWAY_IN_FLIGHT.fetch_add(1, Ordering::AcqRel) + 1;
    let _in_flight_guard = AiGatewayInFlightGuard;

    let body = match decode_request_body(&headers, body) {
        Ok(body) => body,
        Err(error) => return error.into_response(),
    };
    let raw_body: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(error) => {
            return GatewayError::bad_request(format!("invalid JSON: {error}")).into_response();
        }
    };
    let envelope: GatewayRequestEnvelope = match serde_json::from_value(raw_body.clone()) {
        Ok(envelope) => envelope,
        Err(error) => {
            return GatewayError::bad_request(format!("invalid compact request envelope: {error}"))
                .into_response();
        }
    };
    if envelope.stream {
        return GatewayError::bad_request("responses compact does not support streaming")
            .into_response();
    }

    let ctx =
        GatewayContext::extract(&headers, envelope.prompt_cache_key.as_deref()).with_state(&state);
    let routing_now = Instant::now();
    let route_started = Instant::now();
    let (provider, route_id) = {
        let mut routing = state.ai_gateway_routing.lock().await;
        routing.evict_stale(routing_now);
        match super::router::resolve_provider_with_state_matching(
            &envelope.model,
            ctx.session_id.as_deref(),
            &gw_config,
            &mut routing,
            routing_now,
            |p| {
                !p.is_client_reserved()
                    && (p.provider_type.is_openai() || p.tiangong_builtin.is_some() || p.workbuddy_builtin.is_some())
            },
        ) {
            Ok(result) => result,
            Err(error) => {
                drop(routing);
                let log_context = request_logging_enabled
                    .then(|| {
                        insert_initial_log(
                            &state.ai_gateway_request_logs,
                            &ctx,
                            &headers,
                            envelope.model.as_str().into(),
                            envelope.stream,
                            None,
                            &raw_body,
                            started_at,
                            created_at_ms,
                            request_log_details_enabled,
                        )
                    })
                    .flatten();
                update_failed_log(&log_context, &error.message);
                return error.into_response();
            }
        }
    };
    ctx.bind_activity(&envelope.model, provider, &route_id);
    let route_ms = request_log::elapsed_ms(route_started);
    let log_context = request_logging_enabled
        .then(|| {
            insert_initial_log(
                &state.ai_gateway_request_logs,
                &ctx,
                &headers,
                envelope.model.as_str().into(),
                envelope.stream,
                Some(provider),
                &raw_body,
                started_at,
                created_at_ms,
                request_log_details_enabled,
            )
        })
        .flatten();
    let upstream_model = provider
        .resolve_upstream_model(&envelope.model)
        .unwrap_or(envelope.model.as_str())
        .to_string();

    info!(
        model = %envelope.model,
        upstream_model = %upstream_model,
        provider = %provider.name,
        session_id = ?ctx.session_id,
        prompt_cache_key = %ctx.prompt_cache_key,
        in_flight,
        route_ms,
        details = request_log_details_enabled,
        "ai-gateway compact request routed"
    );

    let http_client = crate::outbound_http::get();
    let result = if provider.workbuddy_builtin.is_some() {
        Err(GatewayError::bad_request("WorkBuddy 内置模型分享暂未适配 Responses 压缩；原历史未替换，请新建会话或使用客户端本地摘要"))
    } else if provider.tiangong_builtin.is_some() {
        super::providers::tiangong_compact::handle(
            &http_client,
            &ctx,
            raw_body,
            &upstream_model,
            provider,
            log_context.clone(),
        )
        .await
    } else {
        openai_responses::passthrough_compact(
            &http_client,
            &ctx,
            raw_body,
            &upstream_model,
            provider,
            log_context.clone(),
        )
        .await
    };
    let outcome = classify_outcome(&result);
    record_routing_outcome(&state, &route_id, outcome).await;
    match result {
        Ok(mut response) => {
            set_models_etag_header(&mut response, &models_etag);
            response
        }
        Err(error) => {
            update_failed_log(&log_context, &error.message);
            error.into_response()
        }
    }
}

/// POST /ai-gateway/v1/responses
pub async fn handle_responses(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    handle_responses_scoped(state, headers, body, None, None).await
}

pub(super) async fn handle_responses_scoped(
    state: SharedState,
    headers: HeaderMap,
    body: Bytes,
    scope: Option<(crate::desktop::clients::ClientId, String)>,
    original: Option<serde_json::Value>,
) -> Response {
    handle_responses_pinned(state, headers, body, scope, original, None).await
}

/// Called only after the local-assistance endpoint authenticates its live task
/// and verifies the selected model. Public URLs/headers cannot set this source.
pub(crate) async fn handle_local_assistance_responses(
    state: SharedState,
    mut headers: HeaderMap,
    body: Bytes,
    pin: (String, String),
) -> Response {
    let guard = state.desktop_activity.begin_local_assistance();
    headers.insert(
        crate::desktop::activity::INTERNAL_HEADER,
        HeaderValue::from_str(&guard.id).expect("UUID header"),
    );
    let response = handle_responses_pinned(state, headers, body, None, None, Some(pin)).await;
    guard.response(response)
}

/// Only local assistance supplies a direct provider pin.
pub(crate) async fn handle_responses_pinned(
    state: SharedState,
    mut headers: HeaderMap,
    body: Bytes,
    scope: Option<(crate::desktop::clients::ClientId, String)>,
    original: Option<serde_json::Value>,
    pin: Option<(String,String)>,
) -> Response {
    let started_at = Instant::now();
    let created_at_ms = request_log::now_ms();
    let config = state.config.lock().await;
    let gw_config = config.ai_gateway.clone();
    let filter_image_generation_tool = gw_config.filter_image_generation_tool;
    let request_logging_enabled = gw_config.request_logging_enabled;
    let request_log_details_enabled = gw_config.request_log_details_enabled;
    drop(config);
    let models_etag = desktop_models_etag(&gw_config);
    let in_flight = AI_GATEWAY_IN_FLIGHT.fetch_add(1, Ordering::AcqRel) + 1;
    let _in_flight_guard = AiGatewayInFlightGuard;

    // 1. 解析请求 body
    let body = match decode_request_body(&headers, body) {
        Ok(body) => body,
        Err(error) => return error.into_response(),
    };
    let mut raw_body: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return GatewayError::bad_request(format!("invalid JSON: {e}")).into_response();
        }
    };
    let envelope: GatewayRequestEnvelope = match serde_json::from_value(raw_body.clone()) {
        Ok(envelope) => envelope,
        Err(e) => {
            return GatewayError::bad_request(format!("invalid request envelope: {e}"))
                .into_response();
        }
    };

    let codex_request = scope.is_none() && pin.is_none() && original.is_none();
    let sample = if codex_request {
        match super::predictions::take_stamp(&mut raw_body, &mut headers) {
            Ok(stamp) => stamp,
            Err(err) => return err.into_response(),
        }
    } else {
        None
    };
    // 2. 提取上下文
    let body_cache_key = envelope.prompt_cache_key.as_deref();
    let mut ctx = GatewayContext::extract(&headers, body_cache_key).with_state(&state);
    if let Some((client, entry)) = &scope {
        ctx.prompt_cache_key = format!("{}:{entry}:{}", client.key(), ctx.prompt_cache_key);
        ctx.session_id = ctx
            .session_id
            .map(|s| format!("{}:{entry}:{s}", client.key()));
    }

    // 3. 路由到 provider（状态感知：熔断健康 + 会话粘性 + 权重优先级）
    let media = super::router::MediaInput::from_request(&raw_body);
    let routing_now = Instant::now();
    let route_started = Instant::now();
    let (provider, route_id) = {
        let mut routing = state.ai_gateway_routing.lock().await;
        routing.evict_stale(routing_now);
        let resolved = if let Some((client, entry)) = &scope {
            super::router::resolve_desktop_provider_with_state(
                *client,
                entry,
                &envelope.model,
                &headers,
                ctx.session_id.as_deref(),
                &gw_config,
                &mut routing,
                routing_now,
            )
        } else if let Some((pin,fingerprint)) = &pin {
            super::router::resolve_provider_with_state_matching(
                &envelope.model, ctx.session_id.as_deref(), &gw_config,
                &mut routing, routing_now,
                |p| !p.is_client_reserved() && super::config::provider_route_id(p) == *pin &&
                    crate::local_assistance::settings::source_fingerprint(p).ok().as_ref()==Some(fingerprint),
            )
        } else if let Some(stamp) = &sample {
            super::predictions::route(stamp, &mut raw_body, &gw_config, &routing, media)
        } else {
            super::router::resolve_input_provider(
                &envelope.model,
                ctx.session_id.as_deref(),
                &gw_config,
                &mut routing,
                routing_now,
                media,
            )
        };
        match resolved {
            Ok((provider, route_id)) => {
                if codex_request && sample.is_none() && gw_config.codex_predictions.enabled {
                    super::predictions::remember_parent(
                        &mut routing, &ctx, &raw_body, &route_id, routing_now,
                    );
                }
                (provider, route_id)
            }
            Err(e) => {
                drop(routing);
                let log_context = request_logging_enabled
                    .then(|| {
                        insert_initial_log(
                            &state.ai_gateway_request_logs,
                            &ctx,
                            &headers,
                            envelope.model.as_str().into(),
                            envelope.stream,
                            None,
                            original.as_ref().unwrap_or(&raw_body),
                            started_at,
                            created_at_ms,
                            request_log_details_enabled,
                        )
                    })
                    .flatten();
                update_failed_log(&log_context, &e.message);
                return e.into_response();
            }
        }
    };
    ctx.bind_activity(&envelope.model, provider, &route_id);
    let route_ms = request_log::elapsed_ms(route_started);

    let log_context = request_logging_enabled
        .then(|| {
            insert_initial_log(
                &state.ai_gateway_request_logs,
                &ctx,
                &headers,
                envelope.model.as_str().into(),
                envelope.stream,
                Some(provider),
                original.as_ref().unwrap_or(&raw_body),
                started_at,
                created_at_ms,
                request_log_details_enabled,
            )
        })
        .flatten();

    // Preserve request_json as the Codex input; mutations below belong in upstream_request_json.
    crate::desktop::models::apply_request_defaults(&mut raw_body, provider, true);
    filter_image_generation_tools(&mut raw_body, filter_image_generation_tool);

    info!(
        model = %envelope.model,
        provider = %provider.name,
        provider_type = ?provider.provider_type,
        session_id = ?ctx.session_id,
        prompt_cache_key = %ctx.prompt_cache_key,
        stream = envelope.stream,
        in_flight,
        route_ms,
        details = request_log_details_enabled,
        "ai-gateway request routed"
    );

    // 4. 按 provider_type 分发
    let upstream_model = provider
        .resolve_upstream_model(&envelope.model)
        .unwrap_or(envelope.model.as_str())
        .to_string();
    // Responses Lite rejects hosted tools such as web_search:
    // "only supports function tools, custom tools, and client-executed tool search."
    // Never inject hosted web_search into Lite requests; strip if present.
    let stripped_hosted_web_search =
        strip_hosted_web_search_from_lite_request_tools(&mut raw_body, &provider.provider_type);
    if stripped_hosted_web_search > 0 {
        info!(
            model = %envelope.model,
            provider = %provider.name,
            stripped = stripped_hosted_web_search,
            "stripped hosted web_search from Responses Lite request tools"
        );
    }
    let tool_preparation = match prepare_for_provider(&mut raw_body, &provider.provider_type) {
        Ok(preparation) => preparation,
        Err(error) => {
            update_failed_log(&log_context, &format!("invalid Responses tools: {error}"));
            return GatewayError::bad_request(format!("invalid Responses tools: {error}"))
                .into_response();
        }
    };
    if tool_preparation.changed() {
        info!(
            model = %envelope.model,
            provider = %provider.name,
            carriers_removed = tool_preparation.carriers_removed,
            tools_added = tool_preparation.tools_added,
            duplicates_removed = tool_preparation.duplicates_removed,
            grok_tools_converted = tool_preparation.grok_tools_converted,
            grok_hosted_tools_normalized = tool_preparation.grok_hosted_tools_normalized,
            "prepared Responses tools for upstream provider"
        );
    }
    let grok_tool_names = tool_preparation.grok_tool_names;
    let http_client = crate::outbound_http::get();
    match provider.provider_type {
        ProviderType::OpenAiResponses
        | ProviderType::ChatGptResponses
        | ProviderType::DeepSeekResponses
        | ProviderType::KimiResponses
        | ProviderType::GrokResponses => {
            if codex_request {
                normalize_codex_effort(&mut raw_body, &provider.provider_type);
            }
            ctx.watch_large_codex_requests =
                codex_request && sample.is_none() && gw_config.codex_auto_compact_large_requests;
            if scope.is_none() && pin.is_none() && !filter_image_generation_tool {
                let default = openai_images::codex_default_model(
                    gw_config.codex_image_model.as_deref(),
                    &headers,
                );
                openai_images::apply_hosted_default(&mut raw_body, provider, default);
            }
            let result = openai_responses::passthrough_with_tool_names(
                &http_client,
                &ctx,
                raw_body,
                &upstream_model,
                provider,
                grok_tool_names,
                log_context.clone(),
            )
            .await;
            let outcome = classify_outcome(&result);
            record_routing_outcome(&state, &route_id, outcome).await;
            match result {
                Ok(mut resp) => {
                    set_models_etag_header(&mut resp, &models_etag);
                    resp.into_response()
                }
                Err(mut e) => {
                    if codex_request {
                        add_codex_request_size_hint(&mut e);
                    }
                    update_failed_log(&log_context, &e.message);
                    e.into_response()
                }
            }
        }
        ProviderType::ChatCompletions => {
            let request = match deserialize_gateway_request(raw_body.clone()) {
                Ok(request) => request,
                Err(e) => {
                    update_failed_log(&log_context, &format!("invalid request: {e}"));
                    return GatewayError::bad_request(format!("invalid request: {e}"))
                        .into_response();
                }
            };
            let mut upstream_request = request.clone();
            upstream_request.model = upstream_model;
            let result = deepseek_chat::handle(
                &http_client,
                &ctx,
                &upstream_request,
                &request.model,
                provider,
                log_context.clone(),
            )
            .await;
            let outcome = classify_outcome(&result);
            record_routing_outcome(&state, &route_id, outcome).await;
            match result {
                Ok(mut resp) => {
                    set_models_etag_header(&mut resp, &models_etag);
                    resp.into_response()
                }
                Err(e) => {
                    update_failed_log(&log_context, &e.message);
                    e.into_response()
                }
            }
        }
        ProviderType::AnthropicMessages => {
            let request = match deserialize_gateway_request(raw_body.clone()) {
                Ok(request) => request,
                Err(e) => {
                    update_failed_log(&log_context, &format!("invalid request: {e}"));
                    return GatewayError::bad_request(format!("invalid request: {e}"))
                        .into_response();
                }
            };
            let mut upstream_request = request.clone();
            upstream_request.model = upstream_model;
            let result = anthropic_messages::handle(
                &http_client,
                &ctx,
                &upstream_request,
                &request.model,
                provider,
                log_context.clone(),
            )
            .await;
            let outcome = classify_outcome(&result);
            record_routing_outcome(&state, &route_id, outcome).await;
            match result {
                Ok(mut resp) => {
                    set_models_etag_header(&mut resp, &models_etag);
                    resp.into_response()
                }
                Err(e) => {
                    update_failed_log(&log_context, &e.message);
                    e.into_response()
                }
            }
        }
    }
}

/// POST /ai-gateway/v1/chat/completions
///
/// This is the WorkBuddy-facing compatibility endpoint.  WorkBuddy sends the
/// familiar Chat Completions shape. The gateway uses the provider reserved for
/// WorkBuddy so this endpoint cannot change native Codex provider selection.
pub async fn handle_workbuddy_chat_completions(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_client_chat_completions(state, headers, body, ChatClient::WorkBuddy, None).await
}

pub async fn handle_workbuddy_entry_chat_completions(
    State(state): State<SharedState>,
    Path(entry_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_client_chat_completions(state, headers, body, ChatClient::WorkBuddy, Some(entry_id))
        .await
}

/// POST /ai-gateway/gmclaw/v1/chat/completions
pub async fn handle_gmclaw_chat_completions(
    State(state): State<SharedState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_client_chat_completions(state, headers, body, ChatClient::GmClaw, None).await
}

pub async fn handle_gmclaw_entry_chat_completions(
    State(state): State<SharedState>,
    Path(entry_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    handle_client_chat_completions(state, headers, body, ChatClient::GmClaw, Some(entry_id)).await
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ChatClient {
    WorkBuddy,
    GmClaw,
    Desktop(crate::desktop::clients::ClientId),
}

impl ChatClient {
    fn namespace(self) -> &'static str {
        match self {
            Self::WorkBuddy => "workbuddy",
            Self::GmClaw => "gmclaw",
            Self::Desktop(client) => client.key(),
        }
    }

    fn routed_log_model(
        self,
        client: &str,
        selected: Option<&str>,
        upstream: &str,
    ) -> RequestLogModel {
        match self {
            Self::WorkBuddy => RequestLogModel::workbuddy(client, selected, upstream),
            _ => client.into(),
        }
    }
}

pub(super) async fn handle_client_chat_completions(
    state: SharedState,
    headers: HeaderMap,
    body: Bytes,
    chat_client: ChatClient,
    client_entry: Option<String>,
) -> Response {
    if let Some(entry_id) = client_entry.as_deref() {
        let valid = match chat_client {
            ChatClient::WorkBuddy => super::config::is_valid_workbuddy_entry_id(entry_id),
            ChatClient::GmClaw => super::config::is_valid_gmclaw_entry_id(entry_id),
            ChatClient::Desktop(_) => uuid::Uuid::parse_str(entry_id).is_ok(),
        };
        if !valid {
            return GatewayError::bad_request("无效的接入条目 / Invalid client entry")
                .into_response();
        }
    }
    let namespace = client_entry
        .as_ref()
        .map(|id| format!("{}:{id}", chat_client.namespace()))
        .unwrap_or_else(|| chat_client.namespace().to_string());
    let started_at = Instant::now();
    let created_at_ms = request_log::now_ms();
    let config = state.config.lock().await;
    let gmclaw_activity_config = (chat_client == ChatClient::GmClaw).then(|| config.clone());
    let gw_config = config.ai_gateway.clone();
    let request_logging_enabled = gw_config.request_logging_enabled;
    let request_log_details_enabled = gw_config.request_log_details_enabled;
    drop(config);
    let models_etag = desktop_models_etag(&gw_config);
    let in_flight = AI_GATEWAY_IN_FLIGHT.fetch_add(1, Ordering::AcqRel) + 1;
    let _in_flight_guard = AiGatewayInFlightGuard;

    let body = match decode_request_body(&headers, body) {
        Ok(body) => body,
        Err(error) => return error.into_response(),
    };
    let mut raw_chat: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(error) => {
            return GatewayError::bad_request(format!("invalid JSON: {error}")).into_response();
        }
    };
    let model = match workbuddy::chat_request_model(&raw_chat) {
        Ok(model) => model,
        Err(error) => return GatewayError::bad_request(error).into_response(),
    };
    let defaults = if chat_client == ChatClient::WorkBuddy {
        let defaults_gateway = gw_config.clone();
        let defaults_entry = client_entry.clone();
        let defaults_model = model.clone();
        match tokio::task::spawn_blocking(move || {
            crate::workbuddy_config::configured_request_defaults(
                &defaults_gateway,
                defaults_entry.as_deref(),
                &defaults_model,
            )
        })
        .await
        {
            Ok(defaults) => defaults,
            Err(_) => {
                return GatewayError::bad_request("无法读取 WorkBuddy 条目参数，请重试")
                    .into_response();
            }
        }
    } else {
        Default::default()
    };
    workbuddy::apply_default_reasoning_effort(&mut raw_chat, defaults.effort.as_deref());
    let stream = workbuddy::chat_request_stream(&raw_chat);
    let cache_key = workbuddy::chat_request_cache_key(&raw_chat)
        .or_else(|| {
            headers
                .get(match chat_client {
                    ChatClient::WorkBuddy => "x-workbuddy-session-id",
                    ChatClient::GmClaw => "x-gmclaw-session-id",
                    ChatClient::Desktop(_) => "x-tiancai-session-id",
                })
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .or(defaults.cache_key)
        .unwrap_or_else(|| format!("{namespace}:{model}"));
    let ctx = GatewayContext::extract(&headers, Some(&cache_key)).with_state(&state);
    let routing_session_id = ctx
        .session_id
        .as_deref()
        .map(|session_id| format!("{namespace}:{session_id}"));
    let routing_now = Instant::now();
    let route_started = Instant::now();
    let (provider, route_id) = {
        let mut routing = state.ai_gateway_routing.lock().await;
        routing.evict_stale(routing_now);
        let resolved = match chat_client {
            ChatClient::WorkBuddy if client_entry.is_some() => {
                resolve_workbuddy_entry_provider_with_state(
                    client_entry.as_deref().unwrap(),
                    &model,
                    routing_session_id.as_deref(),
                    &gw_config,
                    &mut routing,
                    routing_now,
                )
            }
            ChatClient::WorkBuddy => resolve_workbuddy_provider_with_state(
                &model,
                routing_session_id.as_deref(),
                &gw_config,
                &mut routing,
                routing_now,
            ),
            ChatClient::GmClaw if client_entry.is_some() => {
                resolve_gmclaw_entry_provider_with_state(
                    client_entry.as_deref().unwrap(),
                    &model,
                    routing_session_id.as_deref(),
                    &gw_config,
                    &mut routing,
                    routing_now,
                )
            }
            ChatClient::GmClaw => resolve_gmclaw_provider_with_state(
                &model,
                routing_session_id.as_deref(),
                &gw_config,
                &mut routing,
                routing_now,
            ),
            ChatClient::Desktop(client) => super::router::resolve_desktop_provider_with_state(
                client,
                client_entry.as_deref().unwrap_or(""),
                &model,
                &headers,
                routing_session_id.as_deref(),
                &gw_config,
                &mut routing,
                routing_now,
            ),
        };
        match resolved {
            Ok(result) => result,
            Err(error) => {
                drop(routing);
                let log_context = request_logging_enabled
                    .then(|| {
                        insert_initial_log(
                            &state.ai_gateway_request_logs,
                            &ctx,
                            &headers,
                            model.as_str().into(),
                            stream,
                            None,
                            &raw_chat,
                            started_at,
                            created_at_ms,
                            request_log_details_enabled,
                        )
                    })
                    .flatten();
                update_failed_log(&log_context, &error.message);
                return error.into_response();
            }
        }
    };
    ctx.bind_activity(&model, provider, &route_id);
    let route_ms = request_log::elapsed_ms(route_started);
    let upstream_model = provider
        .resolve_upstream_model(&model)
        .unwrap_or(model.as_str())
        .to_string();
    let log_context = request_logging_enabled
        .then(|| {
            insert_initial_log(
                &state.ai_gateway_request_logs,
                &ctx,
                &headers,
                chat_client.routed_log_model(
                    &model,
                    defaults.selected_model.as_deref(),
                    &upstream_model,
                ),
                stream,
                Some(provider),
                &raw_chat,
                started_at,
                created_at_ms,
                request_log_details_enabled,
            )
        })
        .flatten();

    crate::desktop::models::apply_request_defaults(&mut raw_chat, provider, false);
    info!(
        model = %model,
        upstream_model = %upstream_model,
        provider = %provider.name,
        provider_type = ?provider.provider_type,
        session_id = ?ctx.session_id,
        prompt_cache_key = %ctx.prompt_cache_key,
        stream,
        in_flight,
        route_ms,
        client = chat_client.namespace(),
        "client chat request routed"
    );

    if let Some(config) = gmclaw_activity_config.as_ref() {
        crate::client_overview::record_model_activity(config, client_entry.as_deref(), &headers)
            .await;
    }

    let client = crate::outbound_http::get();
    let gmclaw_replay = if chat_client == ChatClient::GmClaw
        && provider.provider_type != ProviderType::ChatCompletions
    {
        let replay = super::gmclaw_replay::ReplayContext::new(&raw_chat, provider, &upstream_model);
        if let Err(error) =
            super::gmclaw::prepare_chat_request(&mut raw_chat, provider, &upstream_model)
        {
            update_failed_log(&log_context, &error.message);
            return error.into_response();
        }
        Some(replay)
    } else {
        None
    };
    let result = match provider.provider_type {
        ProviderType::ChatCompletions => {
            workbuddy::proxy_chat_completion(
                &client,
                &ctx,
                raw_chat,
                &model,
                &upstream_model,
                provider,
                log_context.clone(),
            )
            .await
        }
        ProviderType::OpenAiResponses | ProviderType::ChatGptResponses => {
            // Keep the WorkBuddy OpenAI wire shape compatible with the
            // standalone adapter. In particular, ordinary role/content items
            // remain strings where WorkBuddy supplied strings, and `store`
            // defaults to false. This avoids changing the serialized prompt
            // prefix used by compatible upstream cache implementations.
            let converted = match &gmclaw_replay {
                Some(replay) => replay.to_responses(&raw_chat, true),
                None => workbuddy::chat_request_to_openai_responses(&raw_chat),
            };
            let mut raw_responses = match converted {
                Ok(value) => value,
                Err(error) => return GatewayError::bad_request(error).into_response(),
            };
            if gmclaw_replay.is_some() {
                // Stateless reasoning/tool continuations need this opaque state.
                raw_responses["include"] = json!(["reasoning.encrypted_content"]);
            }
            raw_responses["prompt_cache_key"] = json!(cache_key);
            openai_responses::passthrough_with_tool_names(
                &client,
                &ctx,
                raw_responses,
                &upstream_model,
                provider,
                None,
                log_context.clone(),
            )
            .await
        }
        ProviderType::DeepSeekResponses
        | ProviderType::KimiResponses
        | ProviderType::GrokResponses => {
            let converted = match &gmclaw_replay {
                Some(replay) => replay.to_responses(&raw_chat, false),
                None => workbuddy::chat_request_to_responses(&raw_chat),
            };
            let mut raw_responses = match converted {
                Ok(value) => value,
                Err(error) => return GatewayError::bad_request(error).into_response(),
            };
            if provider.provider_type != ProviderType::KimiResponses
                && !(gmclaw_replay.is_some()
                    && provider.provider_type == ProviderType::DeepSeekResponses)
            {
                raw_responses["prompt_cache_key"] = json!(cache_key);
            }
            openai_responses::passthrough_with_tool_names(
                &client,
                &ctx,
                raw_responses,
                &upstream_model,
                provider,
                None,
                log_context.clone(),
            )
            .await
        }
        ProviderType::AnthropicMessages => {
            let converted = match &gmclaw_replay {
                Some(replay) => replay.to_responses(&raw_chat, false),
                None => workbuddy::chat_request_to_responses(&raw_chat),
            };
            let mut raw_responses = match converted {
                Ok(value) => value,
                Err(error) => return GatewayError::bad_request(error).into_response(),
            };
            raw_responses["prompt_cache_key"] = json!(cache_key);
            let request = match deserialize_gateway_request(raw_responses) {
                Ok(request) => request,
                Err(error) => {
                    update_failed_log(&log_context, &format!("invalid converted request: {error}"));
                    return GatewayError::bad_request(format!(
                        "invalid converted request: {error}"
                    ))
                    .into_response();
                }
            };
            let mut upstream_request = request;
            upstream_request.model = upstream_model;
            if gmclaw_replay.is_some()
                && let Err(error) =
                    super::gmclaw::prepare_anthropic_request(&mut upstream_request, provider)
            {
                update_failed_log(&log_context, &error.message);
                return error.into_response();
            }
            anthropic_messages::handle(
                &client,
                &ctx,
                &upstream_request,
                &model,
                provider,
                log_context.clone(),
            )
            .await
        }
    };
    let outcome = classify_outcome(&result);
    record_routing_outcome(&state, &route_id, outcome).await;

    match result {
        Ok(response) if provider.provider_type == ProviderType::ChatCompletions => {
            let mut response = response;
            set_models_etag_header(&mut response, &models_etag);
            response
        }
        Ok(response) if stream => {
            let body = response.into_body();
            let body = match gmclaw_replay {
                Some(replay) => replay.capture_stream(
                    body,
                    super::gmclaw_stream::Protocol::Responses,
                    provider.name.clone(),
                ),
                None => body,
            };
            let body = workbuddy::responses_sse_to_chat(body, model);
            let mut converted = Response::new(body);
            *converted.status_mut() = axum::http::StatusCode::OK;
            converted.headers_mut().insert(
                HeaderName::from_static("content-type"),
                HeaderValue::from_static("text/event-stream"),
            );
            converted.headers_mut().insert(
                HeaderName::from_static("cache-control"),
                HeaderValue::from_static("no-cache"),
            );
            set_models_etag_header(&mut converted, &models_etag);
            converted
        }
        Ok(response) => {
            let body = match to_bytes(response.into_body(), 64 * 1024 * 1024).await {
                Ok(body) => body,
                Err(error) => {
                    let gateway_error = GatewayError::upstream(
                        axum::http::StatusCode::BAD_GATEWAY,
                        format!("read upstream response: {error}"),
                    );
                    update_failed_log(&log_context, &gateway_error.message);
                    return gateway_error.into_response();
                }
            };
            let value: serde_json::Value = match serde_json::from_slice(&body) {
                Ok(value) => value,
                Err(error) => {
                    let gateway_error = GatewayError::upstream(
                        axum::http::StatusCode::BAD_GATEWAY,
                        format!("invalid Responses response: {error}"),
                    );
                    update_failed_log(&log_context, &gateway_error.message);
                    return gateway_error.into_response();
                }
            };
            let converted = match client_responses_to_chat(&value, &model, &provider.name) {
                Ok(converted) => converted,
                Err(error) => {
                    update_failed_log(&log_context, &error.message);
                    return error.into_response();
                }
            };
            if let Some(replay) = &gmclaw_replay {
                replay.remember_responses(&value, &converted);
            }
            if let Some(log_context) = &log_context {
                let update = RequestLogUpdate {
                    status: Some("completed".to_string()),
                    usage: Some(request_log::usage_from_response_value(&value)),
                    latency_ms: Some(request_log::elapsed_ms(log_context.started_at)),
                    response_json: log_context
                        .details_enabled
                        .then(|| serde_json::to_string(&converted).ok())
                        .flatten(),
                    ..RequestLogUpdate::default()
                };
                if let Err(error) = log_context.store.update_record(log_context.log_id, &update) {
                    request_log::log_update_error(error);
                }
            }
            let mut converted_response = Json(converted).into_response();
            set_models_etag_header(&mut converted_response, &models_etag);
            converted_response
        }
        Err(error) => {
            update_failed_log(&log_context, &error.message);
            error.into_response()
        }
    }
}

fn client_responses_to_chat(
    value: &serde_json::Value,
    model: &str,
    provider: &str,
) -> Result<serde_json::Value, GatewayError> {
    // A Responses provider can fail a generation while returning HTTP 200.
    // Preserve that failure instead of presenting an empty successful chat reply.
    if matches!(
        value.get("status").and_then(serde_json::Value::as_str),
        Some("failed" | "cancelled")
    ) || value.get("error").is_some_and(|error| !error.is_null())
    {
        let message = value
            .get("error")
            .and_then(|error| error.get("message"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("upstream Responses generation failed or was cancelled");
        return Err(GatewayError::upstream_provider(
            axum::http::StatusCode::BAD_GATEWAY,
            provider,
            message,
            None,
            value
                .get("error")
                .and_then(|error| error.get("code"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
        ));
    }
    Ok(workbuddy::responses_to_chat(value, model))
}

pub(super) fn decode_request_body(headers: &HeaderMap, body: Bytes) -> Result<Bytes, GatewayError> {
    let mut encodings = Vec::new();
    for value in headers.get_all(CONTENT_ENCODING) {
        let value = value
            .to_str()
            .map_err(|_| GatewayError::bad_request("invalid Content-Encoding header"))?;
        encodings.extend(
            value.split(',').map(str::trim).filter(|encoding| {
                !encoding.is_empty() && !encoding.eq_ignore_ascii_case("identity")
            }),
        );
    }

    if encodings.is_empty() {
        return Ok(body);
    }
    if encodings.len() != 1 || !encodings[0].eq_ignore_ascii_case("zstd") {
        return Err(GatewayError::bad_request(format!(
            "unsupported Content-Encoding: {}",
            encodings.join(", ")
        )));
    }

    let decoder =
        zstd::stream::read::Decoder::new(Cursor::new(body.as_ref())).map_err(|error| {
            GatewayError::bad_request(format!("invalid zstd request body: {error}"))
        })?;
    let mut decoded = Vec::new();
    decoder
        .take((MAX_DECOMPRESSED_REQUEST_BODY_BYTES as u64) + 1)
        .read_to_end(&mut decoded)
        .map_err(|error| {
            GatewayError::bad_request(format!("invalid zstd request body: {error}"))
        })?;
    if decoded.len() > MAX_DECOMPRESSED_REQUEST_BODY_BYTES {
        return Err(GatewayError::bad_request(format!(
            "decompressed request body exceeds {} bytes",
            MAX_DECOMPRESSED_REQUEST_BODY_BYTES
        )));
    }
    Ok(Bytes::from(decoded))
}

struct AiGatewayInFlightGuard;

impl Drop for AiGatewayInFlightGuard {
    fn drop(&mut self) {
        AI_GATEWAY_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
    }
}

/// 上游调用结果对熔断的分类。从 `Result<Response, _>` 提炼成只含 Send 信息的值，
/// 避免把 `!Sync` 的 axum Response body 跨 await 持有。
#[derive(Clone, Copy)]
pub(super) enum RoutingOutcome {
    /// 成功：清零失败计数、解除拉黑。
    Success,
    /// 上游故障（5xx / 429 / 408 / 504）：计入熔断。
    UpstreamFailure,
    /// 客户端错误等：不影响熔断健康。
    Ignore,
}

pub(super) fn classify_outcome<T>(result: &Result<T, GatewayError>) -> RoutingOutcome {
    match result {
        Ok(_) => RoutingOutcome::Success,
        Err(e) if is_circuit_breaker_failure(e.status) => RoutingOutcome::UpstreamFailure,
        Err(_) => RoutingOutcome::Ignore,
    }
}

fn classify_response_status(status: axum::http::StatusCode) -> RoutingOutcome {
    if status.is_success() {
        RoutingOutcome::Success
    } else if is_circuit_breaker_failure(status) {
        RoutingOutcome::UpstreamFailure
    } else {
        RoutingOutcome::Ignore
    }
}

/// 根据上游调用结果更新渠道熔断健康：成功清零、可熔断失败累加。
pub(super) async fn record_routing_outcome(
    state: &SharedState,
    route_id: &str,
    outcome: RoutingOutcome,
) {
    let mut routing = state.ai_gateway_routing.lock().await;
    match outcome {
        RoutingOutcome::Success => routing.record_success(route_id),
        RoutingOutcome::UpstreamFailure => routing.record_failure(route_id, Instant::now()),
        RoutingOutcome::Ignore => {}
    }
}

/// 该 HTTP 状态是否属于「上游渠道故障」，应计入熔断。
fn is_circuit_breaker_failure(status: axum::http::StatusCode) -> bool {
    status.is_server_error()
        || status == axum::http::StatusCode::TOO_MANY_REQUESTS
        || status == axum::http::StatusCode::REQUEST_TIMEOUT
}

// Codex can send the global TOML effort in preference to a model's catalog
// default. Only translate unsupported levels on the corresponding native route.
pub(super) fn normalize_codex_effort(body: &mut serde_json::Value, provider: &ProviderType) {
    let Some(effort) = body.pointer_mut("/reasoning/effort") else { return };
    match (provider, effort.as_str()) {
        (ProviderType::DeepSeekResponses | ProviderType::KimiResponses, Some("medium")) => {
            *effort = json!("high");
        }
        (ProviderType::DeepSeekResponses | ProviderType::KimiResponses, Some("xhigh" | "ultra")) => {
            *effort = json!("max");
        }
        (ProviderType::GrokResponses, Some("max" | "ultra")) => *effort = json!("xhigh"),
        _ => {}
    }
}

fn deserialize_gateway_request(raw_body: serde_json::Value) -> Result<GatewayRequest, String> {
    let deserializer = raw_body.into_deserializer();
    serde_path_to_error::deserialize(deserializer).map_err(|err| err.to_string())
}

pub(super) fn filter_image_generation_tools(
    raw_body: &mut serde_json::Value,
    filter_enabled: bool,
) {
    if !filter_enabled {
        return;
    }

    if let Some(tools) = raw_body
        .get_mut("tools")
        .and_then(serde_json::Value::as_array_mut)
    {
        filter_image_generation_tool_array(tools);
    }

    let Some(input) = raw_body
        .get_mut("input")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };

    for item in input {
        if item.get("type").and_then(serde_json::Value::as_str) != Some("additional_tools") {
            continue;
        }
        if let Some(tools) = item
            .get_mut("tools")
            .and_then(serde_json::Value::as_array_mut)
        {
            filter_image_generation_tool_array(tools);
        }
    }
}

fn filter_image_generation_tool_array(tools: &mut Vec<serde_json::Value>) {
    for tool in tools.iter_mut() {
        strip_image_generation_from_code_mode_exec(tool);
    }
    tools.retain(|tool| !is_image_generation_tool(tool));
}

fn is_image_generation_tool(tool: &serde_json::Value) -> bool {
    let tool_type = tool.get("type").and_then(serde_json::Value::as_str);
    let name = tool.get("name").and_then(serde_json::Value::as_str);
    let namespace = tool.get("namespace").and_then(serde_json::Value::as_str);

    tool_type == Some("image_generation")
        || (tool_type == Some("namespace") && name == Some("image_gen"))
        || matches!(name, Some("image_gen__imagegen" | "image_gen.imagegen"))
        || (namespace == Some("image_gen") && name == Some("imagegen"))
}

fn strip_image_generation_from_code_mode_exec(tool: &mut serde_json::Value) {
    if tool.get("type").and_then(serde_json::Value::as_str) != Some("custom")
        || tool.get("name").and_then(serde_json::Value::as_str) != Some("exec")
    {
        return;
    }

    let Some(description) = tool.get_mut("description") else {
        return;
    };
    let Some(filtered) = description
        .as_str()
        .and_then(|description| remove_markdown_h2_section(description, "image_gen"))
    else {
        return;
    };
    *description = serde_json::Value::String(filtered);
}

fn remove_markdown_h2_section(text: &str, heading: &str) -> Option<String> {
    let target = format!("## {heading}");
    let mut section_start = None;
    let mut offset = 0;

    for segment in text.split_inclusive('\n') {
        let line_start = offset;
        offset += segment.len();
        let line = segment.trim_end_matches(&['\r', '\n'][..]);

        if let Some(start) = section_start {
            if line.starts_with("## ") {
                let mut filtered = String::with_capacity(text.len() - (line_start - start));
                filtered.push_str(&text[..start]);
                filtered.push_str(&text[line_start..]);
                return Some(filtered);
            }
        } else if line == target {
            section_start = Some(line_start);
        }
    }

    section_start.map(|start| {
        let prefix = &text[..start];
        let start = if prefix.ends_with("\r\n\r\n") {
            start - 4
        } else if prefix.ends_with("\n\n") {
            start - 2
        } else {
            start
        };
        text[..start].to_string()
    })
}

/// Responses Lite upstream rejects hosted tools (`web_search`, etc.) with:
/// `X-OpenAI-Internal-Codex-Responses-Lite only supports function tools,
/// custom tools, and client-executed tool search.`
///
/// Strip any hosted web_search entries from both top-level `tools` and Lite
/// `input[].additional_tools.tools`.
/// Do not inject hosted web_search as a compatibility path for Lite.
pub(super) fn strip_hosted_web_search_from_lite_request_tools(
    raw_body: &mut serde_json::Value,
    provider_type: &ProviderType,
) -> usize {
    if !provider_type.is_openai() || !is_responses_lite_request(raw_body) {
        return 0;
    }

    let mut stripped = raw_body
        .get_mut("tools")
        .and_then(serde_json::Value::as_array_mut)
        .map(strip_hosted_web_search_tools)
        .unwrap_or(0);

    if let Some(input) = raw_body
        .get_mut("input")
        .and_then(serde_json::Value::as_array_mut)
    {
        for item in input {
            if item.get("type").and_then(serde_json::Value::as_str) != Some("additional_tools") {
                continue;
            }
            stripped += item
                .get_mut("tools")
                .and_then(serde_json::Value::as_array_mut)
                .map(strip_hosted_web_search_tools)
                .unwrap_or(0);
        }
    }

    stripped
}

fn strip_hosted_web_search_tools(tools: &mut Vec<serde_json::Value>) -> usize {
    let before = tools.len();
    tools.retain(|tool| !is_hosted_web_search_tool(tool));
    before.saturating_sub(tools.len())
}

fn is_responses_lite_request(raw_body: &serde_json::Value) -> bool {
    raw_body
        .get("input")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|input| {
            input.iter().any(|item| {
                item.get("type").and_then(serde_json::Value::as_str) == Some("additional_tools")
                    && item.get("tools").is_some_and(serde_json::Value::is_array)
            })
        })
}

fn is_hosted_web_search_tool(tool: &serde_json::Value) -> bool {
    matches!(
        tool.get("type").and_then(serde_json::Value::as_str),
        Some("web_search") | Some("web_search_preview")
    )
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct GatewayRequestEnvelope {
    pub(super) model: String,
    #[serde(default)]
    pub(super) stream: bool,
    #[serde(default)]
    pub(super) prompt_cache_key: Option<String>,
}

/// GET /ai-gateway/v1/models
pub async fn handle_models(State(state): State<SharedState>) -> impl IntoResponse {
    let config = state.config.lock().await;
    let gw_config = config.ai_gateway.clone();
    drop(config);

    let (models, models_etag) = desktop_models_with_etag(&gw_config);
    let mut response = Json(models).into_response();
    set_etag_header(&mut response, &models_etag);
    response
}

#[derive(Debug, Deserialize)]
pub struct RequestLogsQuery {
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct ClearOldRequestLogsQuery {
    days: Option<u64>,
}

/// GET /ai-gateway/request-logs
pub async fn handle_request_logs(
    State(state): State<SharedState>,
    Query(query): Query<RequestLogsQuery>,
) -> impl IntoResponse {
    match state
        .ai_gateway_request_logs
        .list_recent(query.limit.unwrap_or(200))
    {
        Ok(logs) => Json(json!({ "logs": logs })).into_response(),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

/// DELETE /ai-gateway/request-logs
pub async fn handle_clear_request_logs(State(state): State<SharedState>) -> impl IntoResponse {
    let store = state.ai_gateway_request_logs.clone();
    match run_request_log_cleanup(move || store.delete_all()).await {
        Ok(deleted) => Json(json!({ "deleted": deleted })).into_response(),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )
            .into_response(),
    }
}

/// DELETE /ai-gateway/request-logs/old?days=3
pub async fn handle_clear_old_request_logs(
    State(state): State<SharedState>,
    Query(query): Query<ClearOldRequestLogsQuery>,
) -> impl IntoResponse {
    let days = query.days.unwrap_or(3).clamp(1, 3650);
    let cutoff_ms = request_log::now_ms().saturating_sub((days as i64) * 24 * 60 * 60 * 1000);
    let store = state.ai_gateway_request_logs.clone();
    match run_request_log_cleanup(move || store.delete_older_than(cutoff_ms)).await {
        Ok(deleted) => Json(json!({ "deleted": deleted })).into_response(),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )
            .into_response(),
    }
}

async fn run_request_log_cleanup(
    operation: impl FnOnce() -> rusqlite::Result<usize> + Send + 'static,
) -> Result<usize, String> {
    tokio::task::spawn_blocking(operation)
        .await
        .map_err(|err| format!("request log cleanup task failed: {err}"))?
        .map_err(|err| err.to_string())
}

/// GET /ai-gateway/request-logs/{id}
pub async fn handle_request_log_detail(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.ai_gateway_request_logs.get_detail(id) {
        Ok(Some(log)) => Json(json!({ "log": log })).into_response(),
        Ok(None) => (
            axum::http::StatusCode::NOT_FOUND,
            Json(json!({ "error": "request log not found" })),
        )
            .into_response(),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

pub(super) fn insert_initial_log(
    store: &RequestLogStore,
    ctx: &GatewayContext,
    headers: &HeaderMap,
    model: RequestLogModel,
    stream: bool,
    provider: Option<&ProviderConfig>,
    raw_body: &serde_json::Value,
    started_at: Instant,
    created_at_ms: i64,
    details_enabled: bool,
) -> Option<RequestLogContext> {
    let record = RequestLogRecord {
        request_id: ctx.request_id.clone(),
        model,
        stream,
        channel: provider
            .map(|provider| provider.name.clone())
            .unwrap_or_else(|| "-".to_string()),
        provider_type: provider
            .map(|provider| provider_type_key(&provider.provider_type).to_string())
            .unwrap_or_else(|| "-".to_string()),
        status: "running".to_string(),
        usage: Default::default(),
        cost_usd: None,
        latency_ms: None,
        ttft_ms: None,
        created_at_ms,
        error_message: None,
        request_headers_json: details_enabled
            .then(|| request_log::headers_to_json(headers))
            .flatten(),
        request_json: details_enabled
            .then(|| serde_json::to_string(raw_body).ok())
            .flatten(),
        upstream_request_body_bytes: None,
        upstream_request_headers_json: None,
        upstream_request_json: None,
        upstream_response_sse: None,
        response_json: None,
    };
    match store.insert_record(&record) {
        Ok(log_id) => {
            ctx.bind_log_identity(store, log_id);
            Some(RequestLogContext {
                store: store.clone(),
                log_id,
                started_at,
                details_enabled,
            })
        }
        Err(err) => {
            request_log::log_insert_error(err);
            None
        }
    }
}

fn insert_initial_image_log(
    store: &RequestLogStore,
    ctx: &GatewayContext,
    headers: &HeaderMap,
    model: &str,
    provider: Option<&ProviderConfig>,
    endpoint: openai_images::ImageEndpoint,
    sanitized_body: &serde_json::Value,
    started_at: Instant,
    created_at_ms: i64,
    details_enabled: bool,
) -> Option<RequestLogContext> {
    let record = RequestLogRecord {
        request_id: ctx.request_id.clone(),
        model: model.into(),
        stream: false,
        channel: provider
            .map(|provider| provider.name.clone())
            .unwrap_or_else(|| "-".to_string()),
        provider_type: endpoint.log_type().to_string(),
        status: "running".to_string(),
        usage: Default::default(),
        cost_usd: None,
        latency_ms: None,
        ttft_ms: None,
        created_at_ms,
        error_message: None,
        request_headers_json: details_enabled
            .then(|| request_log::headers_to_redacted_json(headers))
            .flatten(),
        request_json: details_enabled
            .then(|| serde_json::to_string(sanitized_body).ok())
            .flatten(),
        upstream_request_body_bytes: None,
        upstream_request_headers_json: None,
        upstream_request_json: None,
        upstream_response_sse: None,
        response_json: None,
    };
    match store.insert_record(&record) {
        Ok(log_id) => {
            ctx.bind_log_identity(store, log_id);
            Some(RequestLogContext {
                store: store.clone(),
                log_id,
                started_at,
                details_enabled,
            })
        }
        Err(error) => {
            request_log::log_insert_error(error);
            None
        }
    }
}

fn insert_initial_alpha_search_log(
    store: &RequestLogStore,
    ctx: &GatewayContext,
    headers: &HeaderMap,
    model: &str,
    provider: Option<&ProviderConfig>,
    raw_body: &serde_json::Value,
    started_at: Instant,
    created_at_ms: i64,
    details_enabled: bool,
) -> Option<RequestLogContext> {
    let record = RequestLogRecord {
        request_id: ctx.request_id.clone(),
        model: model.into(),
        stream: false,
        channel: provider
            .map(|provider| provider.name.clone())
            .unwrap_or_else(|| "-".to_string()),
        provider_type: "alpha_search".to_string(),
        status: "running".to_string(),
        usage: Default::default(),
        cost_usd: None,
        latency_ms: None,
        ttft_ms: None,
        created_at_ms,
        error_message: None,
        request_headers_json: details_enabled
            .then(|| request_log::headers_to_redacted_json(headers))
            .flatten(),
        request_json: details_enabled
            .then(|| serde_json::to_string(raw_body).ok())
            .flatten(),
        upstream_request_body_bytes: None,
        upstream_request_headers_json: None,
        upstream_request_json: None,
        upstream_response_sse: None,
        response_json: None,
    };
    match store.insert_record(&record) {
        Ok(log_id) => {
            ctx.bind_log_identity(store, log_id);
            Some(RequestLogContext {
                store: store.clone(),
                log_id,
                started_at,
                details_enabled,
            })
        }
        Err(error) => {
            request_log::log_insert_error(error);
            None
        }
    }
}

fn add_codex_request_size_hint(error: &mut GatewayError) {
    if error.upstream_status == Some(413)
        || super::endpoint_repair::is_payload_too_large(&error.message)
        || super::endpoint_repair::is_payload_too_large(&error.code)
        || error
            .upstream_error_type
            .as_deref()
            .is_some_and(super::endpoint_repair::is_payload_too_large)
    {
        error.message.push_str(
            "\n上游拒绝了过大的请求。请减少本次附件或粘贴内容。如果仍超限，请新建会话并带上必要的摘要。",
        );
    }
}

fn update_failed_log(log_context: &Option<RequestLogContext>, message: &str) {
    let Some(log_context) = log_context else {
        return;
    };
    let update = RequestLogUpdate {
        status: Some("failed".to_string()),
        latency_ms: Some(request_log::elapsed_ms(log_context.started_at)),
        error_message: Some(message.to_string()),
        ..RequestLogUpdate::default()
    };
    if let Err(err) = log_context.store.update_record(log_context.log_id, &update) {
        request_log::log_update_error(err);
    }
}

fn provider_type_key(provider_type: &ProviderType) -> &'static str {
    match provider_type {
        ProviderType::OpenAiResponses => "responses",
        ProviderType::ChatGptResponses => "chatgpt_responses",
        ProviderType::DeepSeekResponses => "deepseek_responses",
        ProviderType::KimiResponses => "kimi_responses",
        ProviderType::GrokResponses => "grok_responses",
        ProviderType::ChatCompletions => "chat_completions",
        ProviderType::AnthropicMessages => "anthropic_messages",
    }
}

fn set_models_etag_header(response: &mut axum::response::Response, etag: &str) {
    response.headers_mut().insert(
        HeaderName::from_static("x-models-etag"),
        HeaderValue::from_str(etag).expect("models etag should be a valid header value"),
    );
}

fn set_etag_header(response: &mut axum::response::Response, etag: &str) {
    response.headers_mut().insert(
        ETAG,
        HeaderValue::from_str(etag).expect("models etag should be a valid header value"),
    );
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::time::Instant;

    use axum::{
        body::Bytes,
        http::{HeaderMap, HeaderValue, header::CONTENT_ENCODING},
    };
    use serde_json::json;

    use crate::ai_gateway::config::{ProviderConfig, ProviderType};
    use crate::ai_gateway::context::GatewayContext;
    use crate::ai_gateway::providers::openai_images;
    use crate::ai_gateway::request_log::RequestLogStore;

    use super::{
        GatewayRequestEnvelope, client_responses_to_chat, decode_request_body,
        deserialize_gateway_request, filter_image_generation_tools, insert_initial_image_log,
        strip_hosted_web_search_from_lite_request_tools,
    };

    #[test]
    fn codex_effort_matches_native_routes_and_preserves_client_choice() {
        use ProviderType::*;
        for (provider, effort, expected) in [
            (DeepSeekResponses, "medium", "high"),
            (DeepSeekResponses, "xhigh", "max"),
            (DeepSeekResponses, "low", "low"),
            (KimiResponses, "ultra", "max"),
            (GrokResponses, "max", "xhigh"),
            (OpenAiResponses, "ultra", "ultra"),
            (ChatGptResponses, "disabled", "disabled"),
        ] {
            let mut body = json!({"reasoning":{"effort":effort,"summary":"none"}});
            super::normalize_codex_effort(&mut body, &provider);
            assert_eq!(body, json!({"reasoning":{"effort":expected,"summary":"none"}}));
        }
        let mut body = json!({});
        super::normalize_codex_effort(&mut body, &DeepSeekResponses);
        assert_eq!(body, json!({}));
    }

    fn lite_request(model: &str) -> serde_json::Value {
        json!({
            "model": model,
            "input": [
                {
                    "type": "additional_tools",
                    "role": "developer",
                    "tools": [
                        {"type": "custom", "name": "exec"},
                        {"type": "function", "name": "request_user_input"}
                    ]
                },
                {
                    "type": "message",
                    "role": "user",
                    "content": [{"type": "input_text", "text": "latest Rust news"}]
                }
            ]
        })
    }

    #[test]
    fn large_request_hint_preserves_provider_errors_and_ignores_unrelated_failures() {
        use super::{GatewayError, add_codex_request_size_hint};
        use axum::http::StatusCode;

        for (status, message, hint) in [
            (StatusCode::PAYLOAD_TOO_LARGE, "Rejected", true),
            (StatusCode::BAD_REQUEST, "Request Payload Too Large", true),
            (
                StatusCode::BAD_REQUEST,
                "Failed to read request body",
                false,
            ),
            (StatusCode::BAD_REQUEST, "Response payload too large", false),
            (StatusCode::BAD_REQUEST, "Context length exceeded", false),
        ] {
            let mut error = GatewayError::upstream_provider(
                status,
                "test",
                message,
                None,
                Some("original".into()),
            );
            add_codex_request_size_hint(&mut error);
            assert_eq!(error.status, status);
            assert_eq!(error.upstream_status, Some(status.as_u16()));
            assert_eq!(error.code, "original");
            assert!(error.message.starts_with(message));
            assert_eq!(error.message.contains("减少本次附件"), hint);
        }
    }

    #[test]
    fn failed_responses_are_not_reported_as_successful_chat_completions() {
        let failure = json!({"status":"failed","error":{"code":"server_error","message":"generation failed"},"output":[]});
        let error = client_responses_to_chat(&failure, "test-model", "gmclaw").unwrap_err();
        assert_eq!(error.status, axum::http::StatusCode::BAD_GATEWAY);
        assert_eq!(error.message, "generation failed");
        let incomplete = json!({"status":"incomplete","error":null,"output":[],"incomplete_details":{"reason":"max_output_tokens"}});
        let chat = client_responses_to_chat(&incomplete, "test-model", "gmclaw").unwrap();
        assert_eq!(chat["choices"][0]["finish_reason"], "length");
    }

    #[test]
    fn decode_request_body_accepts_codex_zstd_payload() {
        let original = br#"{"model":"gpt-5.6-sol","stream":true,"input":"hello"}"#;
        let compressed =
            zstd::stream::encode_all(Cursor::new(original), 3).expect("compress request body");
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static("zstd"));

        let decoded = decode_request_body(&headers, Bytes::from(compressed))
            .expect("decode zstd request body");

        assert_eq!(decoded.as_ref(), original);
        serde_json::from_slice::<serde_json::Value>(&decoded).expect("decoded JSON");
    }

    #[test]
    fn decode_request_body_rejects_unknown_content_encoding() {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static("gzip"));

        let error = decode_request_body(&headers, Bytes::from_static(b"payload"))
            .expect_err("unsupported encoding should fail");

        assert_eq!(error.status, axum::http::StatusCode::BAD_REQUEST);
        assert!(error.message.contains("unsupported Content-Encoding"));
    }

    #[test]
    fn workbuddy_log_model_names_match_list_filter_and_routed_detail() {
        use super::{ChatClient, insert_initial_log};
        use crate::ai_gateway::request_log::desktop::LogFilter;

        let dir = tempfile::tempdir().unwrap();
        let store = RequestLogStore::new(dir.path().join("fixture.sqlite"));
        let headers = HeaderMap::new();
        let ctx = GatewayContext::extract(&headers, None);
        let client = "tiancaispacehub-slot";
        let workbuddy = ProviderConfig {
            name: "workbuddy:slot".into(),
            ..Default::default()
        };
        let other = ProviderConfig {
            name: "gmclaw:slot".into(),
            ..Default::default()
        };
        let raw = json!({"model":client,"messages":[]});
        let write = |model, provider| {
            insert_initial_log(
                &store,
                &ctx,
                &headers,
                model,
                false,
                provider,
                &raw,
                Instant::now(),
                100,
                false,
            )
            .unwrap()
            .log_id
        };
        let named = write(
            ChatClient::WorkBuddy.routed_log_model(client, Some("my-gpt"), "gpt-a"),
            Some(&workbuddy),
        );
        let next = write(
            ChatClient::WorkBuddy.routed_log_model(client, None, "gpt-b"),
            Some(&workbuddy),
        );
        let unrelated = write(
            ChatClient::GmClaw.routed_log_model(client, Some("my-gpt"), "gpt-c"),
            Some(&other),
        );
        let no_route = write(client.into(), None);

        let filter = LogFilter {
            model: Some("my-gpt".into()),
            from: 1,
            to: 200,
            ..Default::default()
        };
        let list = store.desktop_page(&filter).unwrap();
        assert_eq!(list["total"], 1);
        assert_eq!(list["rows"][0]["id"], named);
        assert_eq!(list["rows"][0]["modelId"], "my-gpt");
        let usage = store.desktop_usage(&filter).unwrap();
        assert_eq!(usage["breakdown"]["models"][0]["name"], "my-gpt");
        assert_eq!(
            usage["filters"]["models"],
            json!(["gpt-b", "my-gpt", client])
        );
        let detail = |id| store.get_detail(id).unwrap().unwrap();
        let d = detail(named);
        assert_eq!(d.summary.model_id, "my-gpt");
        assert_eq!(d.client_model_id.as_deref(), Some(client));
        assert_eq!(d.upstream_model_id.as_deref(), Some("gpt-a"));
        assert!(d.request_json.is_none());
        assert_eq!(detail(next).summary.model_id, "gpt-b");
        for id in [unrelated, no_route] {
            let d = detail(id);
            assert_eq!(d.summary.model_id, client);
            assert!(d.client_model_id.is_none() && d.upstream_model_id.is_none());
        }
    }

    #[test]
    fn initial_image_log_is_listed_with_redacted_headers() {
        let db_path = std::env::temp_dir().join(format!(
            "codexhub-image-handler-log-test-{}.sqlite",
            uuid::Uuid::new_v4()
        ));
        let store = RequestLogStore::new(db_path.clone());
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            HeaderValue::from_static("Bearer local-codex-token"),
        );
        let context = GatewayContext::extract(&headers, None);
        let provider = ProviderConfig {
            name: "image-provider".to_string(),
            ..ProviderConfig::default()
        };
        let sanitized = json!({
            "model": "gpt-image-2",
            "images": [{"payloadRedacted": true, "base64Chars": 16}]
        });

        let log_context = insert_initial_image_log(
            &store,
            &context,
            &headers,
            "gpt-image-2",
            Some(&provider),
            openai_images::ImageEndpoint::Edits,
            &sanitized,
            Instant::now(),
            1,
            true,
        )
        .expect("insert initial image log");

        let entries = store.list_recent(10).expect("list image logs");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].model_id, "gpt-image-2");
        assert_eq!(entries[0].channel, "image-provider");
        assert_eq!(entries[0].provider_type, "image_edit");
        let detail = store
            .get_detail(log_context.log_id)
            .expect("read image log")
            .expect("image log exists");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(
                detail
                    .request_headers_json
                    .as_deref()
                    .expect("request headers")
            )
            .expect("request headers JSON")["authorization"],
            "<redacted>"
        );
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(
                detail.request_json.as_deref().expect("request JSON")
            )
            .expect("request log JSON")["images"][0]["payloadRedacted"],
            true
        );

        drop(log_context);
        drop(store);
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn filter_image_generation_tools_removes_only_builtin_image_tool() {
        let mut body = json!({
            "model": "gpt-5.5",
            "tools": [
                {"type": "image_generation", "output_format": "png"},
                {"type": "web_search"},
                {"type": "function", "name": "apply_patch"}
            ]
        });

        filter_image_generation_tools(&mut body, true);

        let tools = body["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0]["type"], "web_search");
        assert_eq!(tools[1]["type"], "function");
    }

    #[test]
    fn filter_image_generation_tools_keeps_tools_when_filter_disabled() {
        let mut body = json!({
            "model": "gpt-5.5",
            "tools": [
                {"type": "image_generation", "output_format": "png"},
                {
                    "type": "namespace",
                    "name": "image_gen",
                    "tools": [{"type": "function", "name": "imagegen"}]
                }
            ]
        });

        filter_image_generation_tools(&mut body, false);

        assert_eq!(body["tools"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn filter_image_generation_tools_removes_standalone_namespace_tools() {
        let mut body = json!({
            "model": "gpt-5.6-sol",
            "tools": [
                {
                    "type": "namespace",
                    "name": "image_gen",
                    "tools": [{"type": "function", "name": "imagegen"}]
                },
                {
                    "type": "namespace",
                    "name": "web",
                    "tools": [{"type": "function", "name": "run"}]
                }
            ],
            "input": [{
                "type": "additional_tools",
                "role": "developer",
                "tools": [
                    {"type": "function", "name": "image_gen__imagegen"},
                    {"type": "function", "name": "request_user_input"}
                ]
            }]
        });

        filter_image_generation_tools(&mut body, true);

        let top_level_tools = body["tools"].as_array().unwrap();
        assert_eq!(top_level_tools.len(), 1);
        assert_eq!(top_level_tools[0]["name"], "web");
        let additional_tools = body["input"][0]["tools"].as_array().unwrap();
        assert_eq!(additional_tools.len(), 1);
        assert_eq!(additional_tools[0]["name"], "request_user_input");
    }

    #[test]
    fn filter_image_generation_tools_removes_code_mode_exec_section() {
        let mut body = json!({
            "model": "gpt-5.6-sol",
            "input": [{
                "type": "additional_tools",
                "role": "developer",
                "tools": [{
                    "type": "custom",
                    "name": "exec",
                    "description": concat!(
                        "Run JavaScript.\r\n\r\n",
                        "## shell\r\nShell tools.\r\n\r\n",
                        "## image_gen\r\nTools in the image_gen namespace.\r\n\r\n",
                        "### `image_gen__imagegen`\r\nGenerate images.\r\n\r\n",
                        "## codex_app\r\nCodex App tools.\r\n"
                    )
                }]
            }]
        });

        filter_image_generation_tools(&mut body, true);

        let description = body["input"][0]["tools"][0]["description"]
            .as_str()
            .unwrap();
        assert!(description.contains("## shell"));
        assert!(description.contains("## codex_app"));
        assert!(!description.contains("## image_gen"));
        assert!(!description.contains("image_gen__imagegen"));
    }

    #[test]
    fn filter_image_generation_tools_removes_final_code_mode_exec_section() {
        let mut body = json!({
            "model": "gpt-5.6-sol",
            "input": [
                {
                    "type": "additional_tools",
                    "role": "developer",
                    "tools": [{
                        "type": "custom",
                        "name": "exec",
                        "description": concat!(
                            "Run JavaScript.\n",
                            "- `generatedImage(result)`: Appends a generated image.\n",
                            "- `ALL_TOOLS`: metadata for enabled nested tools.\n\n",
                            "## image_gen\nTools in the image_gen namespace.\n\n",
                            "### `image_gen__imagegen`\nGenerate images."
                        )
                    }]
                },
                {
                    "type": "message",
                    "role": "developer",
                    "content": [{
                        "type": "input_text",
                        "text": concat!(
                            "<skills_instructions>\n",
                            "### Available skills\n",
                            "- imagegen: Generate or edit raster images.\n",
                            "</skills_instructions>"
                        )
                    }]
                }
            ]
        });

        filter_image_generation_tools(&mut body, true);

        assert_eq!(
            body["input"][0]["tools"][0]["description"],
            concat!(
                "Run JavaScript.\n",
                "- `generatedImage(result)`: Appends a generated image.\n",
                "- `ALL_TOOLS`: metadata for enabled nested tools."
            )
        );
        assert!(
            body["input"][1]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("- imagegen: Generate or edit raster images.")
        );
    }

    #[test]
    fn does_not_add_hosted_web_search_to_lite_request_tools() {
        let mut body = lite_request("gpt-5.6-sol");

        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut body,
                &ProviderType::OpenAiResponses,
            ),
            0
        );
        assert!(body.get("tools").is_none());
        assert_eq!(body["input"][0]["tools"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn strips_hosted_web_search_from_lite_top_level_tools() {
        let mut body = lite_request("gpt-5.6-terra");
        body["tools"] = json!([
            {
                "type": "function",
                "name": "existing_tool",
                "parameters": {"type": "object", "properties": {}}
            },
            {
                "type": "web_search",
                "external_web_access": true,
                "search_content_types": ["text", "image"]
            },
            {"type": "web_search_preview"}
        ]);

        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut body,
                &ProviderType::OpenAiResponses,
            ),
            2
        );

        let tools = body["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "existing_tool");
        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut body,
                &ProviderType::OpenAiResponses,
            ),
            0
        );
    }

    #[test]
    fn strips_hosted_web_search_from_lite_additional_tools() {
        let mut body = lite_request("gpt-5.6-sol");
        body["input"][0]["tools"] = json!([
            {
                "type": "function",
                "name": "existing_tool",
                "parameters": {"type": "object", "properties": {}}
            },
            {
                "type": "custom",
                "name": "exec",
                "description": "Run JavaScript."
            },
            {
                "type": "tool_search",
                "execution": "client",
                "description": "Search tools",
                "parameters": {"type": "object", "properties": {}}
            },
            {"type": "web_search"},
            {"type": "web_search_preview"}
        ]);

        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut body,
                &ProviderType::OpenAiResponses,
            ),
            2
        );

        let tools = body["input"][0]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[0]["type"], "function");
        assert_eq!(tools[1]["type"], "custom");
        assert_eq!(tools[2]["type"], "tool_search");
        assert_eq!(tools[2]["execution"], "client");
    }

    #[test]
    fn hosted_web_search_lite_strip_is_scoped_to_openai_lite() {
        let mut non_lite = json!({
            "model": "gpt-5.4",
            "input": [{"type": "message", "role": "user", "content": []}],
            "tools": [{"type": "web_search"}]
        });
        let mut grok_lite = lite_request("gpt-5.6-luna");
        grok_lite["tools"] = json!([{"type": "web_search"}]);

        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut non_lite,
                &ProviderType::OpenAiResponses,
            ),
            0
        );
        assert_eq!(non_lite["tools"].as_array().unwrap().len(), 1);
        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut grok_lite,
                &ProviderType::GrokResponses,
            ),
            0
        );
        assert_eq!(grok_lite["tools"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn hosted_web_search_lite_strip_requires_additional_tools() {
        let mut body = json!({
            "model": "gpt-5.6-sol",
            "input": [{"type": "message", "role": "user", "content": []}],
            "tools": [
                {"type": "function", "name": "exec"},
                {"type": "web_search"}
            ]
        });

        assert_eq!(
            strip_hosted_web_search_from_lite_request_tools(
                &mut body,
                &ProviderType::OpenAiResponses,
            ),
            0
        );
        assert_eq!(body["tools"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn responses_passthrough_envelope_accepts_future_payload_shapes() {
        let raw = json!({
            "model": "gpt-5.4",
            "stream": true,
            "prompt_cache_key": "thread-1",
            "previous_response_id": {
                "id": "resp_123"
            },
            "input": [
                {
                    "type": "message",
                    "role": "user",
                    "content": [
                        {
                            "type": "input_text",
                            "text": "preview this image"
                        },
                        {
                            "type": "input_image",
                            "image_url": {
                                "url": "data:image/png;base64,abc",
                                "detail": "high"
                            }
                        }
                    ]
                }
            ],
            "unknown_future_field": {
                "nested": {
                    "shape": "must not block Responses passthrough"
                }
            }
        });

        let envelope: GatewayRequestEnvelope =
            serde_json::from_value(raw.clone()).expect("envelope should parse");
        assert_eq!(envelope.model, "gpt-5.4");
        assert!(envelope.stream);
        assert_eq!(envelope.prompt_cache_key.as_deref(), Some("thread-1"));

        let full_parse = deserialize_gateway_request(raw).expect_err(
            "full GatewayRequest parsing should still reject incompatible Responses-only fields",
        );
        assert!(
            full_parse.contains("previous_response_id"),
            "expected field path in error, got: {full_parse}"
        );
    }
}
