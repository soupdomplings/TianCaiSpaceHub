use super::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
};
use serde_json::{Value, json};
use std::sync::Mutex;

use crate::{
    ai_gateway::{config::ProviderConfig, handler::handle_responses},
    app_state::SharedState,
    config::{AppConfig, OutboundProxyMode},
    remote_sessions::test_state,
};

const CHANNEL: &str = "discovery-fixture";
const MODEL: &str = "gpt-6.3-astra";
const UNSELECTED: &str = "gpt-6.3-sol";
const ALIAS: &str = "existing-public-alias";

#[derive(Clone)]
struct Fixture {
    hub: SharedState,
    calls: Arc<Mutex<Vec<&'static str>>>,
}

async fn request_model(hub: &SharedState, model: &str) -> (StatusCode, Value) {
    let response = handle_responses(
        State(hub.clone()),
        HeaderMap::new(),
        serde_json::to_vec(&json!({"model": model, "input": "fixture", "stream": false}))
            .unwrap()
            .into(),
    )
    .await
    .into_response();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 16 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn selected_remote_model_save_enables_responses_routing() {
    let (_directory, hub) = test_state();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let source = ProviderConfig {
        name: CHANNEL.into(),
        base_url: format!("{url}/v1"),
        api_key: "fixture-token".into(),
        models: vec!["existing-upstream-model".into()],
        model_aliases: [(ALIAS.into(), "existing-upstream-model".into())].into(),
        timeout_secs: 5,
        ..Default::default()
    };
    let other = ProviderConfig {
        name: "other-fixture".into(),
        base_url: format!("{url}/other/v1"),
        models: vec!["other-model".into()],
        ..Default::default()
    };
    {
        let mut initial = hub.config.lock().await;
        initial.outbound_proxy.mode = OutboundProxyMode::Direct;
        initial.ai_gateway.enabled = true;
        initial.ai_gateway.codex_visible_models = vec![ALIAS.into()];
        initial.ai_gateway.providers = vec![source.clone(), other.clone()];
        initial.save(&hub.config_path).unwrap();
    }

    let calls = Arc::new(Mutex::new(Vec::new()));
    let router = Router::new()
        .route(
            "/api/config",
            get(|State(f): State<Fixture>| async move {
                Json(AppConfig::load_or_default(&f.hub.config_path).unwrap())
            })
            .post(|State(f): State<Fixture>, Json(mut config): Json<AppConfig>| async move {
                let mut current = f.hub.config.lock().await;
                config.save(&f.hub.config_path).unwrap();
                crate::outbound_http::init(&config.outbound_proxy, config.local_listen_port()).unwrap();
                *current = config;
                f.calls.lock().unwrap().push("save");
                Json(json!({"ok": true}))
            }),
        )
        .route(
            "/api/codex-app/models/refresh",
            post(|State(f): State<Fixture>| async move {
                let disk = AppConfig::load_or_default(&f.hub.config_path).unwrap();
                assert_eq!(disk.ai_gateway.codex_visible_models, [ALIAS, MODEL]);
                assert_eq!(disk.ai_gateway.select_provider(MODEL).unwrap().name, CHANNEL);
                f.calls.lock().unwrap().push("refresh");
                Json(json!({"modelListRefreshed": true, "count": 2}))
            }),
        )
        .route(
            "/v1/models",
            get(|State(f): State<Fixture>, headers: HeaderMap| async move {
                assert_eq!(headers["authorization"], "Bearer fixture-token");
                f.calls.lock().unwrap().push("discover");
                Json(json!({"object": "list", "data": [{"id": MODEL}, {"id": UNSELECTED}]}))
            }),
        )
        .route(
            "/v1/responses",
            post(|State(f): State<Fixture>, Json(body): Json<Value>| async move {
                f.calls.lock().unwrap().push("responses");
                Json(json!({"id": "resp_fixture", "object": "response", "status": "completed", "model": body["model"], "output": []}))
            }),
        )
        .with_state(Fixture { hub: hub.clone(), calls: calls.clone() });
    let server = tokio::spawn(async { axum::serve(listener, router).await.unwrap() });

    let (before, error) = request_model(&hub, MODEL).await;
    assert_eq!(before, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_model");
    assert!(calls.lock().unwrap().is_empty());

    let saved = tokio::task::spawn_blocking(move || {
        let text = GuiText::new(super::super::text::GuiLocale::ZhCn);
        let api = ApiClient::new(url, text);
        let discovery = fetch_channel_models(&api, CHANNEL).unwrap();
        assert_eq!(discovery.models, [MODEL, UNSELECTED]);
        let discoveries = Discoveries::from([(CHANNEL.to_owned(), discovery)]);
        let origins = BTreeMap::from([(MODEL.to_owned(), CHANNEL.to_owned())]);
        let result = save_visible_models(
            &api,
            vec![ALIAS.into(), MODEL.into()],
            Some(vec![ALIAS.into()]),
            &discoveries,
            &origins,
        )
        .unwrap();
        assert_eq!(result.confirmed, [ALIAS, MODEL]);
        assert!(result.unmatched.is_empty());
        assert_eq!(result.refresh, ModelListRefresh::Queried);
        api.get_app_config().unwrap()
    })
    .await
    .unwrap();

    let disk = AppConfig::load_or_default(&hub.config_path).unwrap();
    assert_eq!(disk.revision, saved.revision);
    assert_eq!(saved.ai_gateway.codex_visible_models, [ALIAS, MODEL]);
    let mut expected_source = source;
    expected_source.models.push(MODEL.into());
    assert_eq!(
        serde_json::to_value(&saved.ai_gateway.providers).unwrap(),
        serde_json::to_value([expected_source, other]).unwrap(),
    );

    let (status, reply) = request_model(&hub, MODEL).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["id"], "resp_fixture");
    assert_eq!(reply["model"], MODEL);
    assert_eq!(
        *calls.lock().unwrap(),
        ["discover", "save", "refresh", "responses"]
    );
    server.abort();
}
