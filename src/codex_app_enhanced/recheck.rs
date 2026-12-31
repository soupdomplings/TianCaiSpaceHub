//! The existing enhanced page socket owns one launch. No discovery, second
//! attachment, script installation or configuration changes on a recheck.
use super::*;
use crate::ai_gateway::predictions::{self, Target};
use tokio::sync::{Notify, mpsc, oneshot};

type Reply = oneshot::Sender<Result<Value>>;

pub(super) struct PageSession {
    id: String,
    requests: mpsc::Sender<Reply>,
    settings_changed: Arc<Notify>,
    task: tokio::task::JoinHandle<()>,
}

pub(crate) fn prediction_settings_changed() {
    if let Some(sessions) = ENHANCED_CDP_SESSIONS.get() {
        let retained = sessions.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(page) = &retained.page {
            page.settings_changed.notify_one();
        }
    }
}

// Keep only the immutable facts used by the overview, not the complete
// launch response (model names, CDP addresses, paths, raw errors).
fn startup_facts(report: &EnhancedLaunchReport) -> Value {
    let mut facts = json!(&report.progress);
    let fields = json!({
        "launchId": report.launch_id,
        "launched": report.launched,
        "earlyAttachApplied": report.early_attach_applied,
        "earlyAttachElapsedMs": report.early_attach_elapsed_ms,
        "keyGatesExpected": report.key_gates_expected,
        "keyGatesEnabled": report.key_gates_enabled,
        "modelCount": report.available_models.len(),
        "modelConfigSupported": report.model_config_supported,
        "useHiddenModels": report.use_hidden_models,
        "i18nLayerSupported": report.i18n_layer_supported,
        "i18nEnabled": report.i18n_enabled,
        "localInitializeActive": report.local_initialize_active,
        "localInitializeInstalled": report.local_initialize_installed,
        "fastInitializeApplied": report.fast_initialize_applied,
        "fastInitializeSource": report.fast_initialize_source,
        "bootstrapSource": report.bootstrap_source,
        "scriptAttempts": report.script_attempts,
        "remoteControlConfigured": report.remote_control_configured,
        "remoteControlSupported": report.remote_control_supported,
    });
    facts
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    if report
        .local_initialize_error
        .as_ref()
        .is_some_and(|e| !e.is_empty())
    {
        facts["localInitializeError"] = json!("unavailable");
    }
    facts
}

pub(super) fn retain_page(
    connection: ActiveInjection,
    report: &EnhancedLaunchReport,
    predictions: Option<SharedState>,
) {
    let (requests, polls) = mpsc::channel(1);
    let settings_changed = Arc::new(Notify::new());
    let session = PageSession {
        id: report.launch_id.clone(),
        requests,
        settings_changed: settings_changed.clone(),
        task: tokio::spawn(serve_page(
            connection,
            startup_facts(report),
            polls,
            predictions,
            settings_changed,
        )),
    };
    let sessions = ENHANCED_CDP_SESSIONS.get_or_init(Default::default);
    let mut retained = sessions.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(previous) = retained.page.replace(session) {
        previous.task.abort();
    }
}

const WAKE: &str = "__tiancaiDraftReady";
const COMPOSER: &str =
    "location.protocol==='app:' && window===top && window.__CODEXHUB_ENHANCED_MODE__?.predictions";

// A binding is just a wake-up signal. Only the original page's top-level
// composer can supply a pending turn; no message body, model or URL is trusted
// from an iframe. No HTTP listener, clipboard or persisted chat history.
async fn take_target(page: &mut ActiveInjection) -> Option<Target> {
    let reply = cdp_command_with_timeout(
        &mut page.socket,
        &mut page.command_id,
        "Runtime.evaluate",
        json!({"expression":format!("{COMPOSER}?.take()"), "returnByValue":true, "silent":true}),
        Duration::from_secs(2),
    )
    .await
    .ok()?;
    let target: Target = serde_json::from_value(reply.pointer("/result/value")?.clone()).ok()?;
    uuid::Uuid::parse_str(&target.id).ok()?;
    Some(target)
}

async fn enabled(state: &SharedState) -> bool {
    let config = state.config.lock().await;
    config.ai_gateway.enabled && config.ai_gateway.codex_predictions.enabled
}

async fn serve_page(
    mut page: ActiveInjection,
    mut facts: Value,
    mut polls: mpsc::Receiver<Reply>,
    predictions: Option<SharedState>,
    settings_changed: Arc<Notify>,
) {
    let expression = format!("location.protocol==='app:' ? ({RUNTIME_STATUS})() : null");
    if predictions.is_some() {
        let _ = send_cdp_request(
            &mut page.socket,
            &mut page.command_id,
            None,
            "Runtime.addBinding",
            json!({"name":WAKE}),
        )
        .await;
    }
    loop {
        tokio::select! {
            _ = settings_changed.notified(), if predictions.is_some() => {
                let Some(state) = &predictions else { continue };
                predictions::invalidate(state).await;
                let status = if enabled(state).await { "changed" } else { "off" };
                let script = format!("{COMPOSER}?.reset('{status}')");
                if send_cdp_request(&mut page.socket, &mut page.command_id, None, "Runtime.evaluate",
                    json!({"expression":script, "silent":true})).await.is_err() { break; }
            }
            request = polls.recv() => {
                let Some(reply) = request else { break };
                if reply.is_closed() {
                    continue;
                }
                let current = cdp_command_with_timeout(
                    &mut page.socket,
                    &mut page.command_id,
                    "Runtime.evaluate",
                    json!({"expression": expression, "returnByValue":true, "silent":true}),
                    Duration::from_secs(3),
                ).await;
                let mut result = current.and_then(|data| combine(&facts, data));
                // A cold start can initialize its preference database late.
                // Only inspect a missing preference, never enable or migrate it.
                if let Ok(report) = &mut result
                    && facts["remoteControlSupported"] != false
                    && facts["remoteControlConfigured"] != true
                    && let Ok(status) = tokio::task::spawn_blocking(|| {
                        use crate::codex_app_config as config;
                        config::inspect_remote_control_switch_in_home(&config::default_codex_home())
                    }).await
                    && status.error.is_none()
                {
                    for (key, value) in [
                        ("remoteControlSupported", status.supported),
                        ("remoteControlConfigured", status.configured),
                    ] {
                        facts[key] = json!(value);
                        report[key] = json!(value);
                    }
                }
                let _ = reply.send(result);
            }
            message = page.socket.next() => {
                match message {
                    Some(Ok(Message::Ping(payload))) => {
                        if page.socket.send(Message::Pong(payload)).await.is_err() { break; }
                    }
                    Some(Ok(Message::Text(text))) if predictions.is_some() && text.len() < 1024 => {
                        if let Some(state) = &predictions
                            && text.contains(WAKE)
                            && let Ok(event) = serde_json::from_str::<Value>(&text)
                            && event["method"] == "Runtime.bindingCalled"
                            && event["params"]["name"] == WAKE
                            && enabled(state).await
                            && let Some(target) = take_target(&mut page).await
                        {
                            let id = target.id.clone();
                            let plan = predictions::plan(state, target).await;
                            let args = json!([id, plan]);
                            let script = format!("void ({COMPOSER}?.sample(...{args}))");
                            if send_cdp_request(&mut page.socket, &mut page.command_id, None, "Runtime.evaluate",
                                json!({"expression":script, "silent":true})).await.is_err() { break; }
                        }
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                    _ => {}
                }
            }
        }
    }
}

fn combine(facts: &Value, mut data: Value) -> Result<Value> {
    let mut runtime = data
        .pointer_mut("/result/value")
        .context("缺少检测结果")?
        .take();
    if runtime["scriptInstalled"] != true
        || runtime["scriptApplied"] != true
        || runtime["scriptVersion"] != ENHANCED_SCRIPT_VERSION
    {
        bail!("客户端页面尚未就绪");
    }
    let Some(fields) = runtime.as_object_mut() else {
        bail!("客户端状态缺少字段");
    };
    fields.extend(facts.as_object().context("没有本次启动信息")?.clone());
    Ok(runtime)
}

pub(crate) async fn recheck_launch(id: &str) -> Result<Option<Value>> {
    let Some(sessions) = ENHANCED_CDP_SESSIONS.get() else {
        return Ok(None);
    };
    let requests = {
        let retained = sessions.lock().unwrap_or_else(|p| p.into_inner());
        let Some(page) = retained.page.as_ref().filter(|page| page.id == id) else {
            return Ok(None);
        };
        page.requests.clone()
    };
    let (reply, rx) = oneshot::channel();
    match requests.try_send(reply) {
        Ok(()) => {}
        Err(mpsc::error::TrySendError::Closed(_)) => return Ok(None),
        Err(mpsc::error::TrySendError::Full(_)) => bail!("增强启动检测进行中"),
    }
    let Ok(report) = tokio::time::timeout(Duration::from_secs(4), rx).await? else {
        return Ok(None);
    };
    let report = report?;
    let retained = sessions.lock().unwrap_or_else(|p| p.into_inner());
    Ok(retained
        .page
        .as_ref()
        .is_some_and(|page| page.id == id)
        .then_some(report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_tungstenite::{accept_async, connect_async};

    #[tokio::test]
    async fn sampling_requires_only_target_identifiers_and_stops_when_disabled() {
        let (_temp, state) = crate::remote_sessions::test_state();
        {
            let mut config = state.config.lock().await;
            config.ai_gateway.enabled = true;
            config.ai_gateway.codex_predictions.enabled = true;
            config.ai_gateway.codex_visible_models = vec!["gpt-test".into()];
            config.ai_gateway.providers = vec![crate::ai_gateway::config::ProviderConfig {
                name: "mock".into(),
                models: vec!["gpt-test".into()],
                ..Default::default()
            }];
        }
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let address = listener.local_addr().unwrap();
        let (client, mut peer) = tokio::join!(connect_async(format!("ws://{address}")), async {
            accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap()
        });
        let page = ActiveInjection {
            socket: client.unwrap().0,
            target: CdpTarget {
                id: "test".into(),
                url: "app://-/".into(),
                target_type: "page".into(),
                web_socket_debugger_url: None,
            },
            command_id: 0,
            installed_at: Instant::now(),
        };
        let (_tx, polls) = mpsc::channel(1);
        let changed = Arc::new(Notify::new());
        let worker = tokio::spawn(serve_page(
            page,
            json!({}),
            polls,
            Some(state.clone()),
            changed.clone(),
        ));
        let wake = Message::Text(
            json!({"method":"Runtime.bindingCalled",
            "params":{"name":WAKE,"payload":"ignored"}})
            .to_string()
            .into(),
        );
        tokio::time::timeout(Duration::from_secs(3), async {
            assert!(
                peer.next()
                    .await
                    .unwrap()
                    .unwrap()
                    .to_text()
                    .unwrap()
                    .contains("Runtime.addBinding")
            );
            peer.send(wake.clone()).await.unwrap();
            let query: Value =
                serde_json::from_str(peer.next().await.unwrap().unwrap().to_text().unwrap())
                    .unwrap();
            let expression = query["params"]["expression"].as_str().unwrap();
            assert!(expression.contains("window===top") && expression.ends_with("?.take()"));
            let id = uuid::Uuid::new_v4().to_string();
            let reply = json!({"id":query["id"],"result":{"result":{"value":{
                "id":id, "threadId":"thread", "turnId":"turn"
            }}}});
            peer.send(Message::Text(reply.to_string().into()))
                .await
                .unwrap();
            let finish = peer.next().await.unwrap().unwrap().into_text().unwrap();
            assert!(
                finish.contains(&id)
                    && finish.contains("?.sample")
                    && finish.contains("expectedTurnId")
            );
            assert!(!finish.contains("mock") && !finish.contains("gpt-test"));
            state
                .config
                .lock()
                .await
                .ai_gateway
                .codex_predictions
                .enabled = false;
            changed.notify_one();
            let reset = peer.next().await.unwrap().unwrap().into_text().unwrap();
            assert!(reset.contains("reset('off')"));
            peer.send(wake).await.unwrap();
            peer.send(Message::Ping(vec![1].into())).await.unwrap();
            assert!(matches!(
                peer.next().await.unwrap().unwrap(),
                Message::Pong(_)
            ));
        })
        .await
        .unwrap();
        peer.close(None).await.unwrap();
        worker.await.unwrap();
    }

    #[tokio::test]
    async fn recheck_keeps_launch_facts_and_uses_only_the_original_page() {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut peer = accept_async(tcp).await.unwrap();
            for applied in [false, true] {
                let request = peer.next().await.unwrap().unwrap().into_text().unwrap();
                let request: Value = serde_json::from_str(&request).unwrap();
                assert_eq!(request["method"], "Runtime.evaluate");
                assert!(request["params"]["silent"] == true);
                let result = json!({"id": request["id"], "result": {"result":{"value":{
                    "scriptInstalled":true, "scriptApplied":applied,
                    "scriptVersion": ENHANCED_SCRIPT_VERSION,
                    "inAppBrowser":{"available":true,"reason":"available"},
                    "historyResumeAdapted":true,"startupElapsedMs":70000
                }}}});
                peer.send(Message::Text(result.to_string().into()))
                    .await
                    .unwrap();
            }
            peer.close(None).await.unwrap();
        });
        let (socket, _) = connect_async(format!("ws://{addr}")).await.unwrap();
        let connection = ActiveInjection {
            socket,
            target: CdpTarget {
                id: "test".into(),
                url: "app://-/".into(),
                target_type: "page".into(),
                web_socket_debugger_url: None,
            },
            command_id: 4,
            installed_at: Instant::now(),
        };
        let facts = json!({
            "launchId": "original",
            "startupElapsedMs": 720,
            "remoteControlConfigured": true
        });
        let (tx, polls) = mpsc::channel(1);
        let worker = tokio::spawn(serve_page(
            connection,
            facts,
            polls,
            None,
            Default::default(),
        ));
        let (send, receive) = oneshot::channel();
        tx.send(send).await.unwrap();
        assert!(receive.await.unwrap().is_err());
        let (send, receive) = oneshot::channel();
        tx.send(send).await.unwrap();
        let result = receive.await.unwrap().unwrap();
        assert_eq!(result["launchId"], "original");
        assert_eq!(result["startupElapsedMs"], 720);
        assert_eq!(result["inAppBrowser"]["available"], true);
        assert_eq!(result["historyResumeAdapted"], true);
        server.await.unwrap();
        tokio::time::timeout(Duration::from_secs(2), worker)
            .await
            .unwrap()
            .unwrap();
        assert!(tx.is_closed());
    }
}
