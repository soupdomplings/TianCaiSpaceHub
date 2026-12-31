use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) const DEFAULT_PROVIDER_TIMEOUT_SECS: u64 = 600;
const DEFAULT_PROVIDER_WEIGHT: u32 = 100;
pub const WORKBUDDY_PROVIDER_NAME: &str = "workbuddy";
pub const GMCLAW_PROVIDER_NAME: &str = "gmclaw";

/// Reserve the whole namespace, including malformed suffixes, so ordinary
/// channels/imports cannot accidentally enter a client-specific route.
pub fn is_workbuddy_provider_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(WORKBUDDY_PROVIDER_NAME)
        || name
            .get(..10)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("workbuddy:"))
}

pub fn is_valid_workbuddy_entry_id(entry_id: &str) -> bool {
    !entry_id.is_empty()
        && entry_id.len() <= 64
        && entry_id.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

pub fn workbuddy_provider_name(entry_id: &str) -> Option<String> {
    if !is_valid_workbuddy_entry_id(entry_id) {
        return None;
    }
    Some(if entry_id == "legacy" {
        WORKBUDDY_PROVIDER_NAME.into()
    } else {
        format!("{WORKBUDDY_PROVIDER_NAME}:{entry_id}")
    })
}

/// Reserve the whole namespace, including malformed suffixes, so ordinary
/// channels/imports cannot accidentally enter a client-specific route.
pub fn is_gmclaw_provider_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(GMCLAW_PROVIDER_NAME)
        || name
            .get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("gmclaw:"))
}

pub fn is_valid_gmclaw_entry_id(entry_id: &str) -> bool {
    !entry_id.is_empty()
        && entry_id.len() <= 64
        && entry_id.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

pub fn gmclaw_provider_name(entry_id: &str) -> Option<String> {
    if !is_valid_gmclaw_entry_id(entry_id) {
        return None;
    }
    Some(if entry_id == "legacy" {
        GMCLAW_PROVIDER_NAME.into()
    } else {
        format!("{GMCLAW_PROVIDER_NAME}:{entry_id}")
    })
}

/// AI Gateway 顶层配置，对应 config.toml 中 `[aiGateway]` 段。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiGatewayConfig {
    pub enabled: bool,
    /// 兼容旧配置的遗留字段；路由不使用默认/兜底 provider。
    #[serde(skip_serializing)]
    pub default_provider: String,
    /// 全局 prompt_cache_retention 值（如 "1h"），可选。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache_retention: Option<String>,
    /// provider 列表。
    pub providers: Vec<ProviderConfig>,
    /// Codex App 前端模型选择器可见的模型列表。
    ///
    /// 旧版「内置与其他模型」勾选结果也保存在这个有序列表。
    /// 读取时不能根据现有渠道过滤或因列表为空补回默认模型。
    /// 该列表只控制 `/models` 暴露给 Codex App 的 catalog 模型，不参与上游 provider 路由。
    pub codex_visible_models: Vec<String>,
    /// User-defined metadata for models discovered from providers or entered manually.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub codex_model_profiles: Vec<CodexModelProfile>,
    /// 是否过滤 Codex 请求中的 image_generation tool。
    pub filter_image_generation_tool: bool,
    /// Hub 受管 Codex 客户端的默认生图模型；未设置时保留客户端请求。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codex_image_model: Option<String>,
    /// Optional next-message drafts, independent of the primary conversation.
    #[serde(skip_serializing_if = "super::predictions::Settings::is_empty")]
    pub codex_predictions: super::predictions::Settings,
    /// 转发大请求前通过当前渠道的 Responses 压缩历史，明确不支持触发项时再试独立压缩接口。
    pub codex_auto_compact_large_requests: bool,
    /// 是否启用请求日志记录。
    #[serde(default = "default_false")]
    pub request_logging_enabled: bool,
    /// 是否记录请求/响应/SSE 详情。关闭时仍保留摘要指标。
    #[serde(default = "default_false")]
    pub request_log_details_enabled: bool,
    /// 旧版请求库的独立容量上限（MiB）。新版优先读取 logging.requestCleanup。
    pub request_log_max_mb: u32,
}

fn default_false() -> bool {
    false
}

impl Default for AiGatewayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_provider: String::new(),
            prompt_cache_retention: None,
            providers: Vec::new(),
            codex_visible_models: Vec::new(),
            codex_model_profiles: Vec::new(),
            filter_image_generation_tool: false,
            codex_image_model: None,
            codex_predictions: Default::default(),
            codex_auto_compact_large_requests: true,
            request_logging_enabled: false,
            request_log_details_enabled: false,
            request_log_max_mb: 1024,
        }
    }
}

/// Optional overrides applied only when the user selects this model.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct CodexModelProfile {
    pub id: String,
    pub display_name: String,
    pub capability_profile: Option<String>,
    pub context_window: Option<u64>,
    pub max_context_window: Option<u64>,
    pub supports_images: Option<bool>,
    pub supports_reasoning: Option<bool>,
}

impl Default for CodexModelProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            display_name: String::new(),
            capability_profile: None,
            context_window: None,
            max_context_window: None,
            supports_images: None,
            supports_reasoning: None,
        }
    }
}

impl AiGatewayConfig {
    /// 按 model 名选择已启用的 provider：匹配显式 model 或 model alias。
    pub fn select_provider(&self, model: &str) -> Option<&ProviderConfig> {
        self.select_provider_for_session(model, None)
    }

    /// 按 model 名和 session_id 选择已启用的 provider（无路由状态版本）。
    ///
    /// 权重语义是**优先级**：权重最高的 provider 优先命中；权重相同的一组内用
    /// Rendezvous/HRW Hash 按 session 稳定分流（无 session 时用 route_id 稳定排序）。
    /// 该版本不感知熔断/粘性，仅用于不需要状态的调用点。
    pub fn select_provider_for_session(
        &self,
        model: &str,
        session_id: Option<&str>,
    ) -> Option<&ProviderConfig> {
        let candidates: Vec<&ProviderConfig> = self
            .providers
            .iter()
            .filter(|provider| {
                provider.enabled && !provider.is_client_reserved() && provider.matches_model(model)
            })
            .collect();
        select_by_priority(&candidates, session_id)
    }
}

/// 在候选 provider 中按「优先级（权重降序）+ 同权重组内 HRW 分流」选择一个。
///
/// 这是路由的核心排序：先比 `effective_weight`（高者胜），权重相同再比 HRW 分数
/// （有 session 时按 session 稳定散列，无 session 时退化为 route_id 字典序）。
pub(crate) fn select_by_priority<'a>(
    candidates: &[&'a ProviderConfig],
    session_id: Option<&str>,
) -> Option<&'a ProviderConfig> {
    let session_id = session_id.map(str::trim).filter(|value| !value.is_empty());
    candidates.iter().copied().max_by(|left, right| {
        left.effective_weight()
            .cmp(&right.effective_weight())
            .then_with(|| match session_id {
                Some(sid) => hrw_score(sid, left).total_cmp(&hrw_score(sid, right)),
                None => Ordering::Equal,
            })
            .then_with(|| provider_route_id(left).cmp(&provider_route_id(right)))
    })
}

/// 同权重组内的稳定分流分数（越大越优先）。仅用于打散权重相同的候选，不再跨权重
/// 做按比例分流。
fn hrw_score(session_id: &str, provider: &ProviderConfig) -> f64 {
    let hash = hrw_hash_u64(session_id, provider);
    ((hash as f64) + 1.0) / ((u64::MAX as f64) + 1.0)
}

fn hrw_hash_u64(session_id: &str, provider: &ProviderConfig) -> u64 {
    let mut hasher = Sha256::new();
    hasher.update(b"codexhub-ai-gateway-hrw-v2\0");
    hasher.update(session_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(provider_route_id(provider).as_bytes());
    let digest = hasher.finalize();
    u64::from_be_bytes(digest[..8].try_into().expect("sha256 digest has 32 bytes"))
}

pub(crate) fn provider_route_id(provider: &ProviderConfig) -> String {
    let name = provider.name.trim();
    let base_url = provider.identity_base_url();
    format!(
        "{}\0{}\0{}",
        name,
        provider.provider_type.route_key(),
        base_url
    )
}

impl ProviderType {
    pub fn is_openai(&self) -> bool {
        matches!(self, Self::OpenAiResponses | Self::ChatGptResponses)
    }

    fn route_key(&self) -> &'static str {
        match self {
            Self::OpenAiResponses => "openai_responses",
            Self::ChatGptResponses => "chatgpt_responses",
            Self::DeepSeekResponses => "deepseek_responses",
            Self::KimiResponses => "kimi_responses",
            Self::GrokResponses => "grok_responses",
            Self::ChatCompletions => "chat_completions",
            Self::AnthropicMessages => "anthropic_messages",
        }
    }
}

/// 将 provider Base URL 规范成 API 根地址。
///
/// 仅供需要根地址的兼容逻辑使用；普通出站由 `provider_endpoint` 保留配置路径。
pub fn provider_api_root(base_url: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if base.to_ascii_lowercase().ends_with("/v1") {
        base[..base.len() - 3].trim_end_matches('/').to_string()
    } else {
        base.to_string()
    }
}

/// 将 provider Base URL 规范成 UI/配置展示用地址。
///
/// 保留用户选择的 API 根路径；只有实际请求确认后才补 `/v1`。
pub fn provider_display_base_url(base_url: &str) -> String {
    base_url.trim().trim_end_matches('/').to_string()
}

/// 在配置的 Base URL 后追加操作路径，不猜测 API 版本。
pub fn provider_endpoint(base_url: &str, api_path: &str) -> String {
    let base = provider_display_base_url(base_url);
    let suffix = api_path
        .strip_prefix("/v1/")
        .unwrap_or(api_path)
        .trim_start_matches('/');
    if let Ok(mut url) = url::Url::parse(&base) {
        url.set_path(&format!("{}/{suffix}", url.path().trim_end_matches('/')));
        return url.to_string();
    }
    format!("{base}/{suffix}")
}

/// 仅为没有显式 API 版本的普通地址生成一个同源候选。
pub fn provider_base_url_with_v1(base_url: &str) -> Option<String> {
    let base = provider_display_base_url(base_url);
    let url = url::Url::parse(&base).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path().split('/').any(|segment| {
            let segment = segment.to_ascii_lowercase();
            segment
                .strip_prefix('v')
                .is_some_and(|tail| tail.as_bytes().first().is_some_and(u8::is_ascii_digit))
        })
        || [
            "responses",
            "messages",
            "completions",
            "models",
            "generations",
            "edits",
        ]
        .contains(
            &url.path()
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or(""),
        )
    {
        return None;
    }
    Some(format!("{base}/v1"))
}

/// 智谱 Anthropic 渠道使用的服务类型。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ZaiAccessMode {
    /// 智谱普通 API。
    Api,
    /// GLM Coding Plan。
    CodingPlan,
}

impl Default for ZaiAccessMode {
    fn default() -> Self {
        Self::Api
    }
}

impl ZaiAccessMode {
    fn is_api(&self) -> bool {
        matches!(self, Self::Api)
    }
}

/// 单个 provider 配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProviderConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop_binding: Option<crate::desktop::models::Binding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_source: Option<crate::external_import::ImportSource>,
    /// provider 名称标识（如 "openai"、"deepseek"）。
    pub name: String,
    /// 是否启用该 provider。
    pub enabled: bool,
    /// provider 类型：OpenAI/DeepSeek/Kimi/Grok Responses、Chat Completions 或 Anthropic Messages。
    pub provider_type: ProviderType,
    /// provider 兼容 profile。Anthropic Messages 兼容厂商优先使用该字段表达差异。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<String>,
    /// Force reasoning_effort=none for this Chat Completions channel only.
    pub chat_disable_reasoning: bool,
    /// Hub-side request options for the reserved GMClaw channel only.
    /// Omit absent options to preserve pre-existing provider backup fingerprints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gmclaw_parameters: Option<crate::ai_gateway::gmclaw::GmClawParameters>,
    /// 智谱 Anthropic 渠道的服务类型；其它 provider 忽略该字段。
    #[serde(default, skip_serializing_if = "ZaiAccessMode::is_api")]
    pub zai_access_mode: ZaiAccessMode,
    /// 上游 API base URL。
    pub base_url: String,
    /// 已验证的 `/v1` 自动修正来源，仅用于保持路由与会话身份。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url_repair_origin: Option<String>,
    /// 可选的模型列表 API URL。为空时 GUI 按 base_url 推导 `/models`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models_url: Option<String>,
    /// API key。
    pub api_key: String,
    /// Reference to credentials stored separately by CodexHub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chatgpt_auth_id: Option<String>,
    /// TianGong built-in identity and OS-protected user authorization reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiangong_builtin: Option<crate::desktop::tiangong_models::BuiltinBinding>,
    /// Non-secret identity of a model shared by a live WorkBuddy host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workbuddy_builtin: Option<crate::desktop::workbuddy_builtin::BuiltinBinding>,
    /// 该 provider 支持的 model 列表（精确匹配用）。
    pub models: Vec<String>,
    /// Codex 侧 model 到上游 provider model 的映射。
    ///
    /// 例如 `glm-5.3 = "GLM-5.3"`。路由使用 key 匹配 Codex 请求，出站使用 value。
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub model_aliases: BTreeMap<String, String>,
    /// Upstream IDs explicitly switched to text only in this provider's model list.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub text_only_models: BTreeSet<String>,
    /// 可选的 prompt_cache_retention 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache_retention: Option<String>,
    /// 同一 model 命中多个 provider 时的路由权重。实际路由中最小按 1 处理。
    pub weight: u32,
    /// 上游请求超时（秒）。
    pub timeout_secs: u64,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            import_source: None,
            desktop_binding: None,
            name: String::new(),
            enabled: true,
            provider_type: ProviderType::OpenAiResponses,
            compatibility: None,
            chat_disable_reasoning: false,
            gmclaw_parameters: None,
            zai_access_mode: ZaiAccessMode::default(),
            base_url: String::new(),
            base_url_repair_origin: None,
            models_url: None,
            api_key: String::new(),
            chatgpt_auth_id: None,
            tiangong_builtin: None,
            workbuddy_builtin: None,
            models: Vec::new(),
            model_aliases: BTreeMap::new(),
            text_only_models: BTreeSet::new(),
            prompt_cache_retention: None,
            weight: DEFAULT_PROVIDER_WEIGHT,
            timeout_secs: DEFAULT_PROVIDER_TIMEOUT_SECS,
        }
    }
}

impl ProviderConfig {
    pub(crate) fn identity_base_url(&self) -> &str {
        if let Some(origin) = &self.base_url_repair_origin
            && provider_base_url_with_v1(origin).as_deref() == Some(self.base_url.trim())
        {
            return origin.trim();
        }
        self.base_url.trim()
    }

    /// Apply only the candidate that has actually succeeded. Keep the old
    /// identity so an automatic path repair does not invalidate tool history.
    pub(crate) fn confirm_base_url(&mut self, corrected: &str) -> bool {
        if provider_base_url_with_v1(&self.base_url).as_deref() != Some(corrected) {
            return false;
        }
        self.base_url_repair_origin = Some(self.identity_base_url().to_string());
        self.base_url = corrected.to_string();
        true
    }

    pub fn is_workbuddy(&self) -> bool {
        is_workbuddy_provider_name(&self.name)
    }

    pub fn is_gmclaw(&self) -> bool {
        is_gmclaw_provider_name(&self.name)
    }

    pub fn is_client_reserved(&self) -> bool {
        self.is_workbuddy()
            || self.is_gmclaw()
            || self.name.starts_with(crate::desktop::models::PREFIX)
    }

    /// Old copies still serve their published alias. Recognize the generated
    /// name and matching alias together, since channel names are user-editable.
    pub(crate) fn is_codex_model_copy(&self) -> bool {
        let Some((model, tag)) = self
            .name
            .strip_prefix("Codex · ")
            .and_then(|s| s.rsplit_once(" · "))
        else {
            return false;
        };
        tag.len() == 6
            && tag.bytes().all(|b| b.is_ascii_hexdigit())
            && self.model_aliases.contains_key(&format!("{model}-{tag}"))
    }

    pub(crate) fn is_client_model_source(&self) -> bool {
        !self.is_client_reserved()
            && self.desktop_binding.is_none()
            && self.tiangong_builtin.is_none()
            && self.workbuddy_builtin.is_none()
            && !self.is_codex_model_copy()
    }

    pub fn effective_weight(&self) -> u32 {
        self.weight.max(1)
    }

    pub fn matches_model(&self, model: &str) -> bool {
        self.resolve_upstream_model(model).is_some()
    }

    /// Account and built-in catalogs own their input capabilities.
    pub(crate) fn has_model_input_switch(&self) -> bool {
        self.is_client_model_source() && self.provider_type != ProviderType::ChatGptResponses
    }

    pub(crate) fn allows_multimodal(&self, upstream: &str) -> bool {
        !self.text_only_models.contains(upstream)
    }

    pub fn resolve_upstream_model<'a>(&'a self, model: &'a str) -> Option<&'a str> {
        if let Some(mapped) = self.model_aliases.get(model).map(String::as_str) {
            return Some(mapped);
        }
        if let Some((_, mapped)) = self
            .model_aliases
            .iter()
            .find(|(codex_model, _)| codex_model.eq_ignore_ascii_case(model))
        {
            return Some(mapped.as_str());
        }
        if let Some(configured) = self
            .models
            .iter()
            .find(|configured| configured.as_str() == model)
        {
            return Some(configured.as_str());
        }
        self.models
            .iter()
            .find(|configured| configured.eq_ignore_ascii_case(model))
            .map(String::as_str)
    }
}

/// Provider 类型枚举。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderType {
    /// OpenAI Responses API 透传。
    OpenAiResponses,
    /// ChatGPT subscription login, using the official Codex backend.
    #[serde(rename = "chatgpt_responses")]
    ChatGptResponses,
    /// DeepSeek Responses API 原生透传。
    #[serde(rename = "deepseek_responses")]
    DeepSeekResponses,
    /// Kimi native Responses API, with a user-configured endpoint.
    KimiResponses,
    /// Grok/xAI Responses API 透传，带 Grok 专用兼容处理。
    GrokResponses,
    /// Chat Completions API（DeepSeek 等）。
    ChatCompletions,
    /// Anthropic Messages API（Claude）。
    AnthropicMessages,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gmclaw_names_reserve_namespace_and_entry_ids_are_path_safe() {
        for name in [
            "gmclaw",
            "GMCLAW",
            "gmclaw:entry-a",
            "GMCLAW:entry-b",
            "gmclaw:",
            "gmclaw:../unsafe",
        ] {
            assert!(is_gmclaw_provider_name(name));
            assert!(
                ProviderConfig {
                    name: name.into(),
                    ..Default::default()
                }
                .is_client_reserved()
            );
        }
        for name in ["gmclaw-user", "my-gmclaw", "gmclawish"] {
            assert!(!is_gmclaw_provider_name(name));
        }
        assert_eq!(gmclaw_provider_name("legacy").as_deref(), Some("gmclaw"));
        assert_eq!(
            gmclaw_provider_name("entry-a").as_deref(),
            Some("gmclaw:entry-a")
        );
        for entry_id in ["", "../unsafe", "a/b", "UPPER", "a:b"] {
            assert!(gmclaw_provider_name(entry_id).is_none());
        }
    }

    fn make_provider(name: &str, ptype: ProviderType, models: Vec<&str>) -> ProviderConfig {
        ProviderConfig {
            name: name.into(),
            provider_type: ptype,
            models: models.into_iter().map(|s| s.into()).collect(),
            ..Default::default()
        }
    }

    fn make_config(providers: Vec<ProviderConfig>) -> AiGatewayConfig {
        AiGatewayConfig {
            enabled: true,
            providers,
            ..Default::default()
        }
    }

    #[test]
    fn deepseek_responses_provider_type_uses_stable_wire_name() {
        let encoded = serde_json::to_string(&ProviderType::DeepSeekResponses).unwrap();
        assert_eq!(encoded, r#""deepseek_responses""#);
        let decoded: ProviderType = serde_json::from_str(r#""deepseek_responses""#).unwrap();
        assert_eq!(decoded, ProviderType::DeepSeekResponses);
    }

    #[test]
    fn kimi_responses_provider_preserves_custom_endpoint_and_model_mapping() {
        let provider = ProviderConfig {
            name: "kimi".into(),
            provider_type: ProviderType::KimiResponses,
            base_url: "https://example.com/coding/v1".into(),
            models: vec!["k3".into()],
            model_aliases: BTreeMap::from([("kimi-k3".into(), "k3".into())]),
            ..Default::default()
        };
        let encoded = serde_json::to_value(&provider).unwrap();
        assert_eq!(encoded["providerType"], "kimi_responses");
        let decoded: ProviderConfig = serde_json::from_value(encoded).unwrap();
        assert_eq!(decoded.provider_type, ProviderType::KimiResponses);
        assert_eq!(decoded.base_url, provider.base_url);
        assert_eq!(decoded.resolve_upstream_model("kimi-k3"), Some("k3"));
    }

    #[test]
    fn zai_access_mode_uses_stable_wire_names() {
        assert_eq!(
            serde_json::to_string(&ZaiAccessMode::Api).unwrap(),
            r#""api""#
        );
        assert_eq!(
            serde_json::to_string(&ZaiAccessMode::CodingPlan).unwrap(),
            r#""coding_plan""#
        );
        assert_eq!(
            ProviderConfig::default().zai_access_mode,
            ZaiAccessMode::Api
        );
    }

    #[test]
    fn test_exact_match() {
        let config = make_config(vec![
            make_provider(
                "openai",
                ProviderType::OpenAiResponses,
                vec!["gpt-4o", "gpt-4.1"],
            ),
            make_provider(
                "deepseek",
                ProviderType::ChatCompletions,
                vec!["deepseek-v4-flash", "deepseek-v4-pro"],
            ),
        ]);
        let p = config.select_provider("deepseek-v4-flash").unwrap();
        assert_eq!(p.name, "deepseek");

        let p = config.select_provider("gpt-4o").unwrap();
        assert_eq!(p.name, "openai");
    }

    #[test]
    fn test_empty_model_list_does_not_match_provider_name_prefix() {
        let config = make_config(vec![
            make_provider("openai", ProviderType::OpenAiResponses, vec![]),
            make_provider("deepseek", ProviderType::ChatCompletions, vec![]),
        ]);
        assert!(config.select_provider("deepseek-v3").is_none());
        assert!(config.select_provider("deepseek-v4-flash").is_none());
    }

    #[test]
    fn test_no_fallback_even_with_legacy_default_provider() {
        let config = make_config(vec![
            make_provider("openai", ProviderType::OpenAiResponses, vec!["gpt-4o"]),
            make_provider(
                "deepseek",
                ProviderType::ChatCompletions,
                vec!["deepseek-v4-flash"],
            ),
        ]);
        let config = AiGatewayConfig {
            default_provider: "openai".into(),
            ..config
        };
        assert!(config.select_provider("claude-sonnet-4").is_none());
    }

    #[test]
    fn test_no_match_no_default() {
        let config = make_config(vec![make_provider(
            "openai",
            ProviderType::OpenAiResponses,
            vec!["gpt-4o"],
        )]);
        assert!(config.select_provider("unknown-model").is_none());
    }

    #[test]
    fn test_exact_match_uses_configured_model_not_provider_name() {
        let config = make_config(vec![
            make_provider("deepseek", ProviderType::ChatCompletions, vec![]),
            make_provider(
                "other",
                ProviderType::OpenAiResponses,
                vec!["deepseek-v4-flash"],
            ),
        ]);
        let p = config.select_provider("deepseek-v4-flash").unwrap();
        assert_eq!(p.name, "other");
    }

    #[test]
    fn test_model_match_is_case_insensitive() {
        let config = make_config(vec![make_provider(
            "glm",
            ProviderType::AnthropicMessages,
            vec!["GLM-5.3"],
        )]);

        let provider = config.select_provider("glm-5.3").unwrap();
        assert_eq!(provider.name, "glm");
        assert_eq!(provider.resolve_upstream_model("glm-5.3"), Some("GLM-5.3"));
    }

    #[test]
    fn test_model_alias_routes_to_provider_model() {
        let mut provider =
            make_provider("glm", ProviderType::AnthropicMessages, vec!["xx-GLM-5-3"]);
        provider
            .model_aliases
            .insert("glm-5.3".to_string(), "xx-GLM-5-3".to_string());
        let config = make_config(vec![provider]);

        let provider = config.select_provider("glm-5.3").unwrap();
        assert_eq!(provider.name, "glm");
        assert_eq!(
            provider.resolve_upstream_model("glm-5.3"),
            Some("xx-GLM-5-3")
        );
    }

    #[test]
    fn test_disabled_provider_is_not_selected() {
        let mut provider = make_provider(
            "deepseek",
            ProviderType::ChatCompletions,
            vec!["deepseek-v4-flash"],
        );
        provider.enabled = false;
        let config = make_config(vec![provider]);

        assert!(config.select_provider("deepseek-v4-flash").is_none());
        assert!(config.select_provider("deepseek-v3").is_none());
    }

    #[test]
    fn test_session_provider_selection_is_stable() {
        let config = make_config(vec![
            make_provider("openai-a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-c", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
        ]);

        let first = config
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();
        let second = config
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();

        assert_eq!(first, second);
    }

    #[test]
    fn test_session_provider_selection_honors_weight() {
        let mut low = make_provider("low", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        low.weight = 1;
        let mut high = make_provider("high", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        high.weight = 100;
        let config = make_config(vec![low, high]);

        let high_count = (0..200)
            .filter(|idx| {
                config
                    .select_provider_for_session("gpt-5.5", Some(&format!("session-{idx}")))
                    .is_some_and(|provider| provider.name == "high")
            })
            .count();

        assert!(high_count > 180, "high provider selected {high_count}/200");
    }

    #[test]
    fn weight_is_priority_not_proportional() {
        // 复现用户报的 bug：100 vs 99 应始终选权重高的（优先级语义），
        // 而不是按比例 ~50/50 分流。
        let mut openai = make_provider(
            "openai",
            ProviderType::OpenAiResponses,
            vec!["gpt-5.4-mini"],
        );
        openai.weight = 100;
        let mut deepseek = make_provider(
            "deepseek",
            ProviderType::ChatCompletions,
            vec!["deepseek-v4-flash"],
        );
        deepseek.weight = 99;
        deepseek
            .model_aliases
            .insert("gpt-5.4-mini".into(), "deepseek-v4-flash".into());
        let config = make_config(vec![openai, deepseek]);

        for idx in 0..200 {
            let picked = config
                .select_provider_for_session("gpt-5.4-mini", Some(&format!("s-{idx}")))
                .unwrap();
            assert_eq!(picked.name, "openai", "session s-{idx} should hit openai");
        }
    }

    #[test]
    fn equal_weight_distributes_by_session() {
        // 权重相同的一组内按 session 稳定分流，两个都应拿到一部分流量。
        let mut a = make_provider("a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        a.weight = 50;
        let mut b = make_provider("b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        b.weight = 50;
        let config = make_config(vec![a, b]);

        let a_count = (0..200)
            .filter(|idx| {
                config
                    .select_provider_for_session("gpt-5.5", Some(&format!("s-{idx}")))
                    .is_some_and(|p| p.name == "a")
            })
            .count();
        assert!(
            (40..=160).contains(&a_count),
            "equal weights should split, a got {a_count}/200"
        );

        // 同一 session 始终稳定映射到同一个 provider（确定性）。
        let first = config
            .select_provider_for_session("gpt-5.5", Some("stable"))
            .unwrap()
            .name
            .clone();
        for _ in 0..10 {
            let again = config
                .select_provider_for_session("gpt-5.5", Some("stable"))
                .unwrap();
            assert_eq!(again.name, first);
        }
    }

    #[test]
    fn test_zero_weight_is_treated_as_one() {
        let mut provider = make_provider(
            "deepseek",
            ProviderType::ChatCompletions,
            vec!["deepseek-v4-flash"],
        );
        provider.weight = 0;
        let config = make_config(vec![provider]);

        assert_eq!(
            config.select_provider("deepseek-v4-flash").unwrap().name,
            "deepseek"
        );
        assert_eq!(config.providers[0].effective_weight(), 1);
    }

    #[test]
    fn test_session_provider_selection_is_independent_of_config_order() {
        let providers = vec![
            make_provider("openai-a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-c", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-d", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
        ];
        let config = make_config(providers.clone());
        let reversed = make_config(providers.into_iter().rev().collect());

        let selected = config
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();
        let selected_reversed = reversed
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();

        assert_eq!(selected, selected_reversed);
    }

    #[test]
    fn test_session_provider_selection_ignores_unmatched_models() {
        let config = make_config(vec![
            make_provider("openai-a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("other", ProviderType::OpenAiResponses, vec!["gpt-4o"]),
        ]);

        let selected = config
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap();

        assert_ne!(selected.name, "other");
    }

    #[test]
    fn test_session_provider_selection_stays_when_non_selected_provider_removed() {
        let providers = vec![
            make_provider("openai-a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-c", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
            make_provider("openai-d", ProviderType::OpenAiResponses, vec!["gpt-5.5"]),
        ];
        let config = make_config(providers.clone());
        let selected = config
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();
        let removed_name = providers
            .iter()
            .find(|provider| provider.name != selected)
            .unwrap()
            .name
            .clone();
        let pruned = make_config(
            providers
                .into_iter()
                .filter(|provider| provider.name != removed_name)
                .collect(),
        );

        let selected_after_removal = pruned
            .select_provider_for_session("gpt-5.5", Some("session-abc"))
            .unwrap()
            .name
            .clone();

        assert_eq!(selected, selected_after_removal);
    }

    #[test]
    fn test_missing_session_id_uses_highest_weight() {
        let mut low = make_provider("openai-a", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        low.weight = 10;
        let mut high = make_provider("openai-b", ProviderType::OpenAiResponses, vec!["gpt-5.5"]);
        high.weight = 100;
        let config = make_config(vec![low, high]);

        assert_eq!(
            config
                .select_provider_for_session("gpt-5.5", None)
                .unwrap()
                .name,
            "openai-b"
        );
        assert_eq!(
            config
                .select_provider_for_session("gpt-5.5", Some("   "))
                .unwrap()
                .name,
            "openai-b"
        );
    }

    #[test]
    fn test_toml_deserialization() {
        let toml_str = r#"
            enabled = true
            defaultProvider = "openai"
            [[providers]]
            name = "openai"
            providerType = "open_ai_responses"
            baseUrl = "https://api.openai.com"
            apiKey = "sk-xxx"
            models = ["gpt-4o"]
            timeoutSecs = 120

            [[providers]]
            name = "deepseek"
            providerType = "chat_completions"
            baseUrl = "https://api.deepseek.com"
            apiKey = "sk-yyy"
            models = ["deepseek-v4-flash"]

            [[providers]]
            name = "anthropic"
            providerType = "anthropic_messages"
            compatibility = "anthropic"
            baseUrl = "https://api.anthropic.com"
            apiKey = "sk-ant"
            models = ["claude-sonnet-4-6"]

            [[providers]]
            name = "glm"
            providerType = "anthropic_messages"
            compatibility = "glm_anthropic"
            zaiAccessMode = "coding_plan"
            baseUrl = "https://open.bigmodel.cn/api/anthropic"
            modelsUrl = "https://open.bigmodel.cn/api/paas/v4/models"
            apiKey = "sk-glm"
            models = ["glm-4.6"]
            modelAliases = { "glm-5.3" = "GLM-5.3" }

            [[providers]]
            name = "grok"
            providerType = "grok_responses"
            baseUrl = "https://api.x.ai/v1"
            apiKey = "xai-xxx"
            models = ["grok-4.6"]
        "#;
        let config: AiGatewayConfig = toml::from_str(toml_str).unwrap();
        assert!(config.enabled);
        assert_eq!(config.providers.len(), 5);
        assert_eq!(
            config.providers[0].provider_type,
            ProviderType::OpenAiResponses
        );
        assert_eq!(
            config.providers[1].provider_type,
            ProviderType::ChatCompletions
        );
        assert_eq!(
            config.providers[2].provider_type,
            ProviderType::AnthropicMessages
        );
        assert_eq!(
            config.providers[3].provider_type,
            ProviderType::AnthropicMessages
        );
        assert_eq!(
            config.providers[4].provider_type,
            ProviderType::GrokResponses
        );
        assert_eq!(config.providers[0].timeout_secs, 120);
        assert_eq!(
            config.providers[1].timeout_secs,
            DEFAULT_PROVIDER_TIMEOUT_SECS
        );
        assert_eq!(config.providers[0].weight, DEFAULT_PROVIDER_WEIGHT);
        assert_eq!(config.providers[1].weight, DEFAULT_PROVIDER_WEIGHT);
        assert_eq!(config.providers[0].compatibility, None);
        assert!(!config.request_log_details_enabled);
        assert_eq!(
            config.providers[2].compatibility.as_deref(),
            Some("anthropic")
        );
        assert_eq!(
            config.providers[3].compatibility.as_deref(),
            Some("glm_anthropic")
        );
        assert_eq!(
            config.providers[3].zai_access_mode,
            ZaiAccessMode::CodingPlan
        );
        assert_eq!(
            config.providers[3].models_url.as_deref(),
            Some("https://open.bigmodel.cn/api/paas/v4/models")
        );
        assert_eq!(
            config.providers[3]
                .model_aliases
                .get("glm-5.3")
                .map(String::as_str),
            Some("GLM-5.3")
        );
    }

    #[test]
    fn codex_large_request_compaction_preserves_opt_out_across_config_upgrade() {
        use crate::config::AppConfig;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "[aiGateway]\ncodexVisibleModels = ['selected']\nrequestLoggingEnabled = false\n",
        )
        .unwrap();
        let mut config = AppConfig::load_or_default(&path).unwrap();
        assert!(config.ai_gateway.codex_auto_compact_large_requests);

        config.ai_gateway.codex_auto_compact_large_requests = false;
        let payload = serde_json::to_value(config).unwrap();
        assert_eq!(payload["aiGateway"]["codexAutoCompactLargeRequests"], false);
        let mut submitted: AppConfig = serde_json::from_value(payload).unwrap();
        submitted.save(&path).unwrap();

        let reloaded = AppConfig::load_or_default(&path).unwrap().ai_gateway;
        assert!(!reloaded.codex_auto_compact_large_requests);
        assert!(!reloaded.request_logging_enabled);
        assert_eq!(reloaded.codex_visible_models, ["selected"]);
    }

    #[test]
    fn request_log_details_default_to_disabled() {
        let config = AiGatewayConfig::default();
        assert!(!config.request_logging_enabled);
        assert!(!config.request_log_details_enabled);
    }

    #[test]
    fn request_log_max_mb_defaults_on_upgrade_and_preserves_explicit_limits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[aiGateway]\nrequestLoggingEnabled = true\n").unwrap();
        let mut config = crate::config::AppConfig::load_or_default(&path).unwrap();
        assert_eq!(config.ai_gateway.request_log_max_mb, 1024);
        for mb in [512, 0] {
            config.ai_gateway.request_log_max_mb = mb;
            let api = serde_json::to_value(&config).unwrap();
            assert_eq!(api["aiGateway"]["requestLogMaxMb"], mb);
            config = serde_json::from_value(api).unwrap();
            config.save(&path).unwrap();
            config = crate::config::AppConfig::load_or_default(&path).unwrap();
            assert_eq!(config.ai_gateway.request_log_max_mb, mb);
            assert!(config.ai_gateway.request_logging_enabled);
        }
    }

    #[test]
    fn test_provider_api_root_accepts_versioned_or_root_base_url() {
        assert_eq!(
            provider_api_root("https://api.deepseek.com"),
            "https://api.deepseek.com"
        );
        assert_eq!(
            provider_api_root("https://api.deepseek.com/v1"),
            "https://api.deepseek.com"
        );
        assert_eq!(
            provider_api_root("https://proxy.example.com/openai/v1/"),
            "https://proxy.example.com/openai"
        );
    }

    #[test]
    fn test_provider_display_base_url_preserves_unverified_path() {
        assert_eq!(
            provider_display_base_url("https://api.deepseek.com"),
            "https://api.deepseek.com"
        );
        assert_eq!(
            provider_display_base_url("https://api.deepseek.com/v1"),
            "https://api.deepseek.com/v1"
        );
        assert_eq!(provider_display_base_url(""), "");
    }
}
