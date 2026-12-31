use std::time::Duration;

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::ai_gateway::config::AiGatewayConfig;
use crate::codex_app_config::{ContextSettings, ContextSettingsRequest, ContextSettingsStatus};
use crate::config::{AppConfig, LocalConnectionMode};
use crate::daemon_process::DaemonIdentity;

use super::text::{GuiLocale, GuiText};
use super::{
    GUI_ACTION_TIMEOUT, GUI_CODEX_ENHANCED_PREFLIGHT_TIMEOUT, GUI_CONFIG_TIMEOUT,
    GUI_CONNECT_TIMEOUT, GUI_STATUS_TIMEOUT,
};

const GUI_SESSION_HISTORY_TIMEOUT: Duration = Duration::from_secs(30);
const GUI_CODEX_ENHANCED_LAUNCH_TIMEOUT: Duration =
    crate::codex_app_enhanced::ENHANCED_LAUNCH_TIMEOUT.saturating_add(Duration::from_secs(10));
const GUI_WECHAT_ONBOARD_POLL_TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Clone)]
pub(super) struct ApiClient {
    pub(super) base_url: String,
    pub(super) http: Client,
    text: GuiText,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ModelListRefresh {
    Queried,
    Disconnected,
    CcSwitchCatalog,
    NeedsSetup,
    CustomCatalog,
    Incomplete,
    MissingFromRuntime(String),
    Failed(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct EnhancedLaunchError {
    pub(super) detail: String,
    pub(super) cdp_start_timeout: bool,
    pub(super) report: Option<Value>,
}

#[derive(Debug)]
pub(super) enum RequestLogDetailError {
    Missing(&'static str),
    Other(String),
}

impl std::fmt::Display for RequestLogDetailError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(message) => f.write_str(message),
            Self::Other(error) => f.write_str(error),
        }
    }
}

impl From<String> for EnhancedLaunchError {
    fn from(detail: String) -> Self {
        Self {
            detail,
            cdp_start_timeout: false,
            report: None,
        }
    }
}

impl ApiClient {
    pub(super) fn desktop_post(&self, path: &str, body: &Value) -> Result<Value, String> {
        super::dialog_job::post(self, path, body)
    }
    pub(super) fn new(base_url: String, text: GuiText) -> Self {
        let http = Client::builder()
            .connect_timeout(GUI_CONNECT_TIMEOUT)
            .timeout(GUI_ACTION_TIMEOUT)
            // GUI API calls only target the local daemon; system proxies can break loopback.
            .no_proxy()
            .build()
            .expect("build HTTP client");
        Self {
            base_url,
            http,
            text,
        }
    }

    pub(super) fn get_quick<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let body = self.request_text(self.http.get(self.url(path)).timeout(GUI_STATUS_TIMEOUT))?;
        self.parse_response(path, &body)
    }

    pub(super) fn get_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T, String> {
        let body = self.request_text(self.http.get(self.url(path)).timeout(timeout))?;
        self.parse_response(path, &body)
    }

    pub(super) fn is_online(&self) -> bool {
        self.daemon_identity().is_ok()
    }

    pub(super) fn daemon_identity(&self) -> Result<DaemonIdentity, String> {
        let identity = self.get_quick::<DaemonIdentity>("/api/status")?;
        identity
            .is_codexhub()
            .then_some(identity)
            .ok_or_else(|| "local service identity does not match TianCaiSpaceHub".to_string())
    }

    pub(super) fn get_quick_json(&self, path: &str) -> Result<Value, String> {
        self.get_quick(path)
    }

    pub(super) fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.post_empty_with_timeout(path, GUI_ACTION_TIMEOUT)
    }

    pub(super) fn post_empty_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T, String> {
        let body = self.request_text(self.http.post(self.url(path)).timeout(timeout))?;
        self.parse_response(path, &body)
    }

    pub(super) fn post_json<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, String> {
        self.post_json_with_timeout(path, body, GUI_ACTION_TIMEOUT)
    }

    pub(super) fn post_json_with_timeout<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
        timeout: Duration,
    ) -> Result<T, String> {
        let body = self.request_text(self.http.post(self.url(path)).json(body).timeout(timeout))?;
        self.parse_response(path, &body)
    }

    pub(super) fn request_text(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> Result<String, String> {
        let response = self.send_request(request, false)?;
        let status = response.status();
        let body = response.text().map_err(|err| err.to_string())?;
        if status.is_success() {
            Ok(body)
        } else {
            Err(format!("HTTP {status}: {body}"))
        }
    }

    fn send_request(
        &self,
        request: reqwest::blocking::RequestBuilder,
        enhanced_launch: bool,
    ) -> Result<reqwest::blocking::Response, String> {
        request.send().map_err(|err| {
            let err_text = err.to_string();
            if err.is_timeout() {
                if enhanced_launch {
                    self.text.codex_enhanced_launch_timeout().to_string()
                } else {
                    self.text.api_timeout(&self.base_url, &err_text)
                }
            } else if err.is_connect() {
                self.text.api_connect_failed(&self.base_url, &err_text)
            } else {
                self.text.api_request_failed(&self.base_url, &err_text)
            }
        })
    }

    pub(super) fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }

    fn parse_response<T: DeserializeOwned>(&self, path: &str, body: &str) -> Result<T, String> {
        serde_json::from_str(body)
            .map_err(|err| self.text.api_response_parse_failed(path, &err.to_string()))
    }

    pub(super) fn local_port(&self) -> Option<u16> {
        let url = reqwest::Url::parse(&self.base_url).ok()?;
        let host = url.host_str()?;
        matches!(host, "127.0.0.1" | "localhost" | "::1").then_some(url.port_or_known_default()?)
    }

    pub(super) fn dashboard(&self) -> DashboardSnapshot {
        let dashboard = match self
            .get_with_timeout::<GuiDashboardResponse>("/api/gui/dashboard", Duration::from_secs(3))
        {
            Ok(dashboard) => dashboard,
            Err(_err) => {
                return self.dashboard_fallback();
            }
        };
        DashboardSnapshot::from_dashboard_response(dashboard)
    }

    fn dashboard_fallback(&self) -> DashboardSnapshot {
        let local_connection_mode = self.connection_mode();
        match self.get_quick::<ServerStatus>("/api/status") {
            Ok(status) => {
                let remote = self
                    .get_quick::<RemoteControlStatus>("/api/remote-control/status")
                    .ok();
                let codex_app = self
                    .get_quick::<CodexAppStatus>("/api/codex-app/status")
                    .ok();
                DashboardSnapshot::from_status_fallback(status, remote, codex_app)
            }
            Err(_err) => {
                let compatible_connection_available = local_connection_mode
                    == LocalConnectionMode::Standard
                    && self.probe_base_url("http://localhost:3847");
                DashboardSnapshot {
                    local_connection_mode,
                    compatible_connection_available,
                    ..DashboardSnapshot::default()
                }
            }
        }
    }

    pub(super) fn connection_mode(&self) -> LocalConnectionMode {
        if self
            .base_url
            .to_ascii_lowercase()
            .starts_with("http://localhost:")
        {
            LocalConnectionMode::VpnCompatible
        } else {
            LocalConnectionMode::Standard
        }
    }

    fn probe_base_url(&self, base_url: &str) -> bool {
        let url = format!("{}/api/status", base_url.trim_end_matches('/'));
        let Ok(response) = self.http.get(url).timeout(GUI_STATUS_TIMEOUT).send() else {
            return false;
        };
        response.status().is_success()
            && response
                .json::<DaemonIdentity>()
                .is_ok_and(|identity| identity.is_codexhub())
    }

    pub(super) fn configure_codex_app(
        &self,
        request: &ConfigureRequest,
    ) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout("/api/codex-app/configure", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn uninstall_codex_app(&self) -> Result<serde_json::Value, String> {
        self.post_empty_with_timeout("/api/codex-app/uninstall", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn codex_app_sessions(&self) -> Result<CodexAppSessionsResponse, String> {
        self.get_with_timeout("/api/codex-app/sessions", GUI_SESSION_HISTORY_TIMEOUT)
    }

    pub(super) fn codex_app_status(&self) -> Result<CodexAppStatus, String> {
        self.get_with_timeout("/api/codex-app/status", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn save_codex_context_settings(
        &self,
        request: &ContextSettingsRequest,
    ) -> Result<ContextSettings, String> {
        let path = "/api/codex-app/context-settings";
        let response = self.send_request(
            self.http.post(self.url(path)).json(request).timeout(GUI_CONFIG_TIMEOUT),
            false,
        )?;
        let status = response.status();
        let body = response.text().map_err(|err| err.to_string())?;
        if !status.is_success() {
            return Err(serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|body| body["error"].as_str().map(str::to_owned))
                .unwrap_or_else(|| format!("HTTP {status}")));
        }
        self.parse_response(path, &body)
    }

    pub(super) fn set_codex_websocket(&self, enabled: bool) -> Result<bool, String> {
        #[derive(Deserialize)]
        struct Updated {
            status: CodexAppStatus,
        }
        let response: Updated = self.post_json_with_timeout(
            "/api/codex-app/provider/websocket",
            &serde_json::json!({"providerName":"ai-gateway", "enabled":enabled}),
            GUI_CONFIG_TIMEOUT,
        )?;
        response
            .status
            .gateway_websocket_enabled()
            .filter(|actual| *actual == enabled)
            .ok_or_else(|| {
                "WebSocket setting could not be verified; refresh and try again".to_string()
            })
    }

    pub(super) fn move_codex_app_session_provider(
        &self,
        request: &MoveCodexAppSessionProviderRequest,
    ) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout(
            "/api/codex-app/session/provider",
            request,
            GUI_CONFIG_TIMEOUT,
        )
    }

    pub(super) fn repair_codex_app_gui_environment(&self) -> Result<serde_json::Value, String> {
        self.post_empty_with_timeout("/api/codex-app/repair-gui-environment", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn refresh_codex_app_models(&self) -> Result<ModelListRefresh, String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Response {
            model_list_refreshed: bool,
            reason: Option<String>,
            error: Option<String>,
            missing_model: Option<String>,
        }
        let response: Response =
            self.post_empty_with_timeout("/api/codex-app/models/refresh", GUI_CONFIG_TIMEOUT)?;
        Ok(
            match (
                response.model_list_refreshed,
                response.reason.as_deref(),
                response.missing_model,
            ) {
                (false, Some("ccSwitchCatalog"), _) => ModelListRefresh::CcSwitchCatalog,
                (false, Some("needsSetup"), _) => ModelListRefresh::NeedsSetup,
                (false, Some("customCatalog"), _) => ModelListRefresh::CustomCatalog,
                (false, Some("incompleteModelList"), _) => ModelListRefresh::Incomplete,
                (false, Some("disconnected"), _) => ModelListRefresh::Disconnected,
                (true, _, Some(id)) => ModelListRefresh::MissingFromRuntime(id),
                (true, _, None) => ModelListRefresh::Queried,
                _ => ModelListRefresh::Failed(response.error.unwrap_or_default()),
            },
        )
    }

    pub(super) fn launch_codex_app_enhanced(&self) -> Result<Option<Value>, EnhancedLaunchError> {
        let path = "/api/codex-app/enhanced-launch";
        let response = self.send_request(
            self.http
                .post(self.url(path))
                .timeout(GUI_CODEX_ENHANCED_LAUNCH_TIMEOUT),
            true,
        )?;
        let status = response.status();
        let body = response.text().map_err(|err| err.to_string())?;
        let mut parsed: Value = self.parse_response(path, &body)?;
        let report = parsed
            .get_mut("report")
            .filter(|v| v.is_object())
            .map(Value::take);
        if status.is_success() && parsed["ok"] == true {
            return Ok(report);
        }
        Err(EnhancedLaunchError {
            detail: parsed["error"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("HTTP {status}")),
            cdp_start_timeout: parsed["code"].as_str() == Some("codex_cdp_start_timeout"),
            report,
        })
    }

    pub(super) fn recheck_enhanced_launch(&self, launch_id: &str) -> Result<Option<Value>, String> {
        let body: Value = self.post_json_with_timeout(
            "/api/codex-app/enhanced-launch/recheck",
            &serde_json::json!({ "launchId": launch_id }),
            Duration::from_secs(6),
        )?;
        match body {
            Value::Null => Ok(None),
            report if report["launchId"] == launch_id => Ok(Some(report)),
            _ => Err("增强启动记录已更新，请重新检测。".into()),
        }
    }

    pub(super) fn codex_app_enhanced_preflight(
        &self,
    ) -> Result<CodexAppEnhancedPreflightResponse, String> {
        self.get_with_timeout(
            "/api/codex-app/enhanced-launch/preflight",
            GUI_CODEX_ENHANCED_PREFLIGHT_TIMEOUT,
        )
    }

    pub(super) fn set_im_account_enabled(
        &self,
        request: &SetImAccountEnabledRequest,
    ) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout("/api/im/account/enabled", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn delete_im_account(
        &self,
        request: &DeleteImAccountRequest,
    ) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout("/api/im/account/delete", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn shutdown(&self) -> Result<serde_json::Value, String> {
        self.post_empty("/api/shutdown")
    }

    pub(super) fn start_feishu_onboard(&self) -> Result<FeishuOnboardStart, String> {
        self.post_empty("/api/feishu/onboard/start")
    }

    pub(super) fn poll_feishu_onboard(
        &self,
        device_code: &str,
    ) -> Result<FeishuOnboardPoll, String> {
        self.post_json(
            "/api/feishu/onboard/poll",
            &serde_json::json!({ "deviceCode": device_code }),
        )
    }

    pub(super) fn configure_telegram_bot(
        &self,
        request: &ConfigureTelegramBotRequest,
    ) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout("/api/telegram/configure", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn start_wechat_onboard(&self) -> Result<WechatOnboardStart, String> {
        self.post_empty_with_timeout("/api/wechat/onboard/start", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn poll_wechat_onboard(
        &self,
        session_key: &str,
        verify_code: Option<&str>,
    ) -> Result<WechatOnboardPoll, String> {
        self.post_json_with_timeout(
            "/api/wechat/onboard/poll",
            &serde_json::json!({
                "sessionKey": session_key,
                "verifyCode": verify_code,
            }),
            GUI_WECHAT_ONBOARD_POLL_TIMEOUT,
        )
    }

    pub(super) fn start_wecom_onboard(&self) -> Result<WecomOnboardStart, String> {
        self.post_empty_with_timeout("/api/wecom/onboard/start", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn poll_wecom_onboard(&self, session_key: &str) -> Result<WecomOnboardPoll, String> {
        self.post_json_with_timeout(
            "/api/wecom/onboard/poll",
            &serde_json::json!({ "sessionKey": session_key }),
            GUI_WECHAT_ONBOARD_POLL_TIMEOUT,
        )
    }

    pub(super) fn get_app_config(&self) -> Result<AppConfig, String> {
        self.get_with_timeout("/api/config", GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn save_app_config(&self, config: &AppConfig) -> Result<serde_json::Value, String> {
        self.post_json_with_timeout("/api/config", config, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn start_gmclaw_desktop(
        &self,
        enhanced: bool,
        model_id: Option<String>,
    ) -> Result<String, String> {
        let config = self.get_app_config()?;
        let revision = config
            .revision
            .filter(|revision| !revision.is_empty())
            .ok_or_else(|| "无法读取最新配置版本，请刷新后重试".to_string())?;
        let status: crate::gmclaw_runtime::GmClawRuntimeStatus = self.post_json_with_timeout(
            "/api/gmclaw/runtime/start",
            &serde_json::json!({"expectedRevision": revision,"enhanced":enhanced,"modelId":model_id}),
            Duration::from_secs(if enhanced { 90 } else { 45 }),
        )?;
        gmclaw_start_feedback(status, enhanced)
    }

    pub(super) fn start_workbuddy_desktop(&self) -> Result<String, String> {
        #[derive(Deserialize)]
        struct StartResult {
            detail: String,
        }
        let result: StartResult = self.post_json_with_timeout(
            "/api/workbuddy/runtime/start",
            &serde_json::json!({"launch": true}),
            Duration::from_secs(20),
        )?;
        Ok(result.detail)
    }

    pub(super) fn get_workbuddy_config(
        &self,
        entry_id: Option<&str>,
    ) -> Result<crate::workbuddy_config::WorkBuddyConfigStatus, String> {
        let path = match entry_id {
            Some(id) => format!(
                "/api/workbuddy/config?{}",
                url::form_urlencoded::Serializer::new(String::new())
                    .append_pair("entryId", id)
                    .finish()
            ),
            None => "/api/workbuddy/config".to_string(),
        };
        self.get_with_timeout(&path, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn save_workbuddy_config(
        &self,
        request: &crate::workbuddy_config::WorkBuddySaveRequest,
    ) -> Result<crate::workbuddy_config::WorkBuddyConfigStatus, String> {
        self.post_json_with_timeout("/api/workbuddy/config", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn delete_workbuddy_config(
        &self,
        request: &crate::workbuddy_config::WorkBuddyEntryRequest,
    ) -> Result<crate::workbuddy_config::WorkBuddyConfigStatus, String> {
        self.post_json_with_timeout("/api/workbuddy/config/delete", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn restore_workbuddy_config(
        &self,
        revision: &str,
    ) -> Result<crate::workbuddy_config::WorkBuddyConfigStatus, String> {
        self.post_json_with_timeout(
            "/api/workbuddy/config/restore",
            &serde_json::json!({"revision": revision}),
            GUI_CONFIG_TIMEOUT,
        )
    }

    pub(super) fn get_gmclaw_config(
        &self,
        entry_id: Option<&str>,
    ) -> Result<crate::gmclaw_config::GmClawConfigStatus, String> {
        let path = match entry_id {
            Some(id) => format!(
                "/api/gmclaw/config?{}",
                url::form_urlencoded::Serializer::new(String::new())
                    .append_pair("entryId", id)
                    .finish()
            ),
            None => "/api/gmclaw/config".to_string(),
        };
        self.get_with_timeout(&path, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn delete_gmclaw_config(
        &self,
        request: &crate::gmclaw_config::GmClawEntryRequest,
    ) -> Result<crate::gmclaw_config::GmClawConfigStatus, String> {
        self.post_json_with_timeout("/api/gmclaw/config/delete", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn save_gmclaw_config(
        &self,
        request: &crate::gmclaw_config::GmClawSaveRequest,
    ) -> Result<crate::gmclaw_config::GmClawConfigStatus, String> {
        self.post_json_with_timeout("/api/gmclaw/config", request, GUI_CONFIG_TIMEOUT)
    }

    pub(super) fn restore_gmclaw_config(
        &self,
        revision: &str,
    ) -> Result<crate::gmclaw_config::GmClawConfigStatus, String> {
        self.post_json_with_timeout(
            "/api/gmclaw/config/restore",
            &serde_json::json!({"revision": revision}),
            GUI_CONFIG_TIMEOUT,
        )
    }

    pub(super) fn ai_gateway_request_log_detail(
        &self,
        id: i64,
    ) -> Result<RequestLogDetailResponse, RequestLogDetailError> {
        use RequestLogDetailError::{Missing, Other};

        let path = format!("/ai-gateway/request-logs/{id}");
        let response = self
            .send_request(
                self.http.get(self.url(&path)).timeout(GUI_CONFIG_TIMEOUT),
                false,
            )
            .map_err(Other)?;
        let status = response.status();
        let body = response.text().map_err(|error| Other(error.to_string()))?;
        if status == reqwest::StatusCode::NOT_FOUND
            && serde_json::from_str::<Value>(&body)
                .is_ok_and(|value| value["error"] == "request log not found")
        {
            return Err(Missing(match self.text.locale {
                GuiLocale::ZhCn => "这条请求日志已不存在，可能已被清理。",
                GuiLocale::EnUs => "This request log no longer exists. It may have been cleared.",
            }));
        }
        if !status.is_success() {
            return Err(Other(format!("HTTP {status}: {body}")));
        }
        self.parse_response(&path, &body).map_err(Other)
    }
}

#[derive(Clone, Default)]
pub(super) struct DashboardSnapshot {
    pub(super) service_online: bool,
    pub(super) log_usage: Option<crate::ai_gateway::request_log::retention::Usage>,
    pub(super) log_policy: Option<crate::config::LogPolicies>,
    pub(super) local_connection_mode: LocalConnectionMode,
    pub(super) compatible_connection_available: bool,
    pub(super) status: Option<ServerStatus>,
    pub(super) remote: Option<RemoteControlStatus>,
    pub(super) codex_app: Option<CodexAppStatus>,
    pub(super) im_accounts: Option<ImAccountsResponse>,
    pub(super) ai_gateway: Option<AiGatewayConfig>,
    pub(super) client_overview: Option<crate::client_overview::ClientOverview>,
}

impl DashboardSnapshot {
    fn from_dashboard_response(dashboard: GuiDashboardResponse) -> Self {
        let local_connection_mode = dashboard.status.local_connection_mode;
        Self {
            service_online: true,
            log_usage: dashboard.log_usage,
            log_policy: dashboard.log_policy,
            local_connection_mode,
            compatible_connection_available: false,
            remote: Some(dashboard.remote),
            codex_app: Some(dashboard.codex_app),
            im_accounts: Some(dashboard.im_accounts),
            status: Some(dashboard.status),
            ai_gateway: Some(dashboard.ai_gateway),
            client_overview: dashboard.client_overview,
        }
    }

    fn from_status_fallback(
        status: ServerStatus,
        remote: Option<RemoteControlStatus>,
        codex_app: Option<CodexAppStatus>,
    ) -> Self {
        let local_connection_mode = status.local_connection_mode;
        Self {
            service_online: true,
            local_connection_mode,
            compatible_connection_available: false,
            remote,
            codex_app,
            status: Some(status),
            ..Self::default()
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GuiDashboardResponse {
    status: ServerStatus,
    #[serde(default)]
    log_usage: Option<crate::ai_gateway::request_log::retention::Usage>,
    #[serde(default)]
    log_policy: Option<crate::config::LogPolicies>,
    remote: RemoteControlStatus,
    codex_app: CodexAppStatus,
    im_accounts: ImAccountsResponse,
    ai_gateway: AiGatewayConfig,
    #[serde(default)]
    client_overview: Option<crate::client_overview::ClientOverview>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ServerStatus {
    pub(super) bind: String,
    #[serde(default)]
    pub(super) local_connection_mode: LocalConnectionMode,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppEnhancedPreflightResponse {
    pub(super) status: CodexAppEnhancedPreflight,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppEnhancedPreflight {
    pub(super) running: bool,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ImAccountsResponse {
    pub(super) accounts: Vec<ImAccountItem>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ImAccountItem {
    pub(super) platform: String,
    pub(super) account_id: String,
    pub(super) display_name: Option<String>,
    pub(super) enabled: bool,
    pub(super) configured: bool,
    pub(super) secret_set: bool,
    pub(super) connecting: bool,
    pub(super) polling: bool,
    pub(super) connected: bool,
    pub(super) last_error: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RemoteControlStatus {
    #[allow(dead_code)]
    pub(super) connected: bool,
    #[allow(dead_code)]
    pub(super) initialized: bool,
    #[allow(dead_code)]
    pub(super) active_source_kind: Option<String>,
    #[serde(default)]
    pub(super) connections: Vec<RemoteControlConnectionStatus>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RemoteControlConnectionStatus {
    pub(super) connected: bool,
    pub(super) initialized: bool,
    pub(super) source_kind: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppStatus {
    pub(super) configured: bool,
    #[serde(default)]
    pub(super) config_up_to_date: bool,
    pub(super) provider: Option<CodexAppProviderStatus>,
    #[serde(default)]
    pub(super) providers: Vec<CodexAppProviderStatus>,
    #[serde(default = "default_true")]
    #[allow(dead_code)]
    pub(super) image_generation_enabled: bool,
    pub(super) context_settings: Option<ContextSettingsStatus>,
}

impl CodexAppStatus {
    pub(super) fn gateway_websocket_enabled(&self) -> Option<bool> {
        self.providers
            .iter()
            .chain(self.provider.iter())
            .find(|provider| provider.name == "ai-gateway")
            .map(|provider| provider.supports_websockets)
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppProviderStatus {
    pub(super) name: String,
    pub(super) base_url: Option<String>,
    pub(super) key: Option<String>,
    #[serde(default)]
    pub(super) supports_websockets: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppSessionsResponse {
    #[allow(dead_code)]
    pub(super) ok: bool,
    #[serde(default)]
    pub(super) threads: Vec<CodexAppThread>,
    #[serde(default)]
    pub(super) providers: Vec<String>,
    #[serde(default)]
    pub(super) total: usize,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) struct CodexAppThread {
    pub(super) id: String,
    #[serde(default)]
    pub(super) preview: String,
    pub(super) model_provider: String,
    #[serde(default)]
    pub(super) updated_at: i64,
    #[serde(default)]
    pub(super) path: Option<String>,
    #[serde(default)]
    pub(super) cwd: Option<Value>,
    #[serde(default)]
    pub(super) name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MoveCodexAppSessionProviderRequest {
    pub(super) thread_id: String,
    pub(super) rollout_path: Option<String>,
    pub(super) target_provider: String,
}

fn default_true() -> bool {
    true
}

fn gmclaw_start_feedback(
    status: crate::gmclaw_runtime::GmClawRuntimeStatus,
    enhanced: bool,
) -> Result<String, String> {
    use crate::gmclaw_runtime::GmClawConnectionState::*;
    match status.state {
        Connected => Ok(status.detail),
        Unverified if !enhanced => Ok(status.detail),
        Unverified => Err(format!(
            "天工增强工作区尚未就绪：{}。请等待天工初始化后重试增强启动。",
            status.detail
        )),
        _ => Err(status.detail),
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn enhanced_launch_recovers_only_from_the_reported_start_timeout() {
        use axum::{Json, Router, http::StatusCode, routing::post};
        use serde_json::json;
        use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

        let replies = Arc::new(AtomicUsize::new(0));
        let seen = replies.clone();
        let app = Router::new().route("/api/codex-app/enhanced-launch", post(move || {
            let index = seen.fetch_add(1, Ordering::SeqCst);
            async move {
                let detail = "The client did not respond in 30 seconds.";
                match index {
                    0 => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":detail}))),
                    1 => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":detail,"code":"different_timeout"}))),
                    2 => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
                        "error":detail, "code":"codex_cdp_start_timeout", "report":{"elapsedMs":30000}
                    }))),
                    3 => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
                        "ok":false, "error":detail, "report":{"elapsedMs":21}
                    }))),
                    4 => (StatusCode::OK, Json(json!({"ok":false,"error":detail,"report":"invalid"}))),
                    5 => (StatusCode::OK, Json(json!({"ok":true}))),
                    _ => (StatusCode::OK, Json(json!({"ok":true,"report":{"ready":true,"browserUi":false}}))),
                }
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        tokio::task::spawn_blocking(move || {
            let api = ApiClient::new(url, GuiText::new(crate::gui::text::GuiLocale::ZhCn));
            let text = "The client did not respond in 30 seconds.";
            for _ in 0..2 {
                assert_eq!(api.launch_codex_app_enhanced(), Err(text.to_owned().into()));
            }
            let timeout = api.launch_codex_app_enhanced().unwrap_err();
            assert!(timeout.cdp_start_timeout);
            assert_eq!(timeout.detail, text);
            assert_eq!(timeout.report, Some(json!({"elapsedMs":30000})));
            let failure = api.launch_codex_app_enhanced().unwrap_err();
            assert!(!failure.cdp_start_timeout);
            assert_eq!(failure.report, Some(json!({"elapsedMs":21})));
            assert_eq!(api.launch_codex_app_enhanced(), Err(text.to_owned().into()));
            assert_eq!(api.launch_codex_app_enhanced(), Ok(None));
            assert_eq!(
                api.launch_codex_app_enhanced(),
                Ok(Some(json!({"ready":true,"browserUi":false})))
            );
        }).await.unwrap();
        assert_eq!(replies.load(Ordering::SeqCst), 7);
        server.abort();
    }
    #[test]
    fn enhanced_tiangong_launch_does_not_report_unverified_as_ready() {
        use crate::gmclaw_runtime::{GmClawConnectionState, GmClawRuntimeStatus};
        let mut status = GmClawRuntimeStatus {
            state: GmClawConnectionState::Unverified,
            detail: "正在等待本地服务".into(),
            installed: true,
            running: true,
        };
        assert!(super::gmclaw_start_feedback(status.clone(), false).is_ok());
        let error = super::gmclaw_start_feedback(status.clone(), true).unwrap_err();
        assert!(error.contains("尚未就绪") && error.contains("正在等待本地服务"));
        status.state = GmClawConnectionState::Connected;
        assert!(super::gmclaw_start_feedback(status.clone(), true).is_ok());
        status.state = GmClawConnectionState::Error;
        assert!(super::gmclaw_start_feedback(status, true).is_err());
    }
    use super::*;

    #[test]
    fn status_fallback_keeps_service_online() {
        let snapshot = DashboardSnapshot::from_status_fallback(
            ServerStatus {
                bind: "127.0.0.1:3847".to_string(),
                local_connection_mode: LocalConnectionMode::Standard,
            },
            None,
            None,
        );

        assert!(snapshot.service_online);
        assert_eq!(
            snapshot.local_connection_mode,
            LocalConnectionMode::Standard
        );
        assert!(snapshot.status.is_some());
        assert!(snapshot.remote.is_none());
        assert!(snapshot.codex_app.is_none());
        assert!(snapshot.im_accounts.is_none());
        assert!(snapshot.ai_gateway.is_none());
    }

    #[test]
    fn status_fallback_keeps_terminal_status_when_available() {
        let remote = RemoteControlStatus {
            connected: true,
            initialized: true,
            active_source_kind: Some("vscode".to_string()),
            connections: vec![RemoteControlConnectionStatus {
                connected: true,
                initialized: true,
                source_kind: "vscode".to_string(),
            }],
        };
        let codex_app = CodexAppStatus {
            configured: true,
            config_up_to_date: true,
            provider: None,
            providers: Vec::new(),
            image_generation_enabled: true,
            context_settings: None,
        };
        let snapshot = DashboardSnapshot::from_status_fallback(
            ServerStatus {
                bind: "127.0.0.1:3847".to_string(),
                local_connection_mode: LocalConnectionMode::Standard,
            },
            Some(remote),
            Some(codex_app),
        );

        assert!(snapshot.service_online);
        assert!(snapshot.remote.is_some());
        assert!(snapshot.codex_app.is_some());
        assert!(snapshot.im_accounts.is_none());
        assert!(snapshot.ai_gateway.is_none());
    }
}

#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestLogItem {
    pub(super) id: i64,
    pub(super) request_id: String,
    pub(super) model_id: String,
    pub(super) stream: bool,
    #[serde(default)]
    pub(super) upstream_stream: Option<bool>,
    pub(super) channel: String,
    pub(super) provider_type: String,
    pub(super) status: String,
    pub(super) input_tokens: Option<i64>,
    pub(super) output_tokens: Option<i64>,
    pub(super) total_tokens: Option<i64>,
    pub(super) read_cache_tokens: Option<i64>,
    pub(super) read_cache_hit_rate: Option<f64>,
    pub(super) write_cache_tokens: Option<i64>,
    #[serde(default)]
    pub(super) write_cache_5m_tokens: Option<i64>,
    #[serde(default)]
    pub(super) write_cache_1h_tokens: Option<i64>,
    pub(super) cost_usd: Option<f64>,
    pub(super) latency_ms: Option<i64>,
    pub(super) ttft_ms: Option<i64>,
    pub(super) created_at: String,
    pub(super) error_message: Option<String>,
    pub(super) upstream_request_body_bytes: Option<i64>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestLogDetailResponse {
    pub(super) log: RequestLogDetail,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestLogDetail {
    #[serde(flatten)]
    pub(super) summary: RequestLogItem,
    #[serde(default)]
    pub(super) client_id: Option<String>,
    #[serde(default)]
    pub(super) client_model_id: Option<String>,
    #[serde(default)]
    pub(super) upstream_model_id: Option<String>,
    pub(super) request_headers_json: Option<String>,
    pub(super) request_json: Option<String>,
    pub(super) upstream_request_headers_json: Option<String>,
    pub(super) upstream_request_json: Option<String>,
    pub(super) upstream_response_headers_json: Option<String>,
    pub(super) upstream_response_sse: Option<String>,
    pub(super) response_json: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ConfigureRequest {
    pub(super) connection_mode: LocalConnectionMode,
    pub(super) provider_name: Option<String>,
    pub(super) provider_base_url: Option<String>,
    pub(super) provider_key: Option<String>,
    pub(super) activate: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) image_generation_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) supports_websockets: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ConfigureTelegramBotRequest {
    pub(super) bot_token: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SetImAccountEnabledRequest {
    pub(super) platform: String,
    pub(super) account_id: String,
    pub(super) enabled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DeleteImAccountRequest {
    pub(super) platform: String,
    pub(super) account_id: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct FeishuOnboardStart {
    pub(super) verification_uri_complete: String,
    pub(super) device_code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FeishuOnboardPoll {
    pub(super) done: bool,
    pub(super) error: Option<serde_json::Value>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct WechatOnboardStart {
    pub(super) session_key: String,
    pub(super) qrcode_url: String,
    pub(super) expires_in: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WechatOnboardPoll {
    pub(super) done: bool,
    pub(super) status: Option<String>,
    pub(super) error: Option<serde_json::Value>,
    pub(super) need_verify_code: Option<bool>,
    pub(super) already_connected: Option<bool>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct WecomOnboardStart {
    pub(super) session_key: String,
    pub(super) qrcode_url: String,
    pub(super) expires_in: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WecomOnboardPoll {
    pub(super) done: bool,
    pub(super) status: Option<String>,
    pub(super) error: Option<serde_json::Value>,
}
