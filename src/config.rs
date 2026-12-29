use std::{net::SocketAddr, path::PathBuf};

use anyhow::Context;
use serde::{Deserialize, Serialize};

const DEFAULT_BIND: &str = "127.0.0.1:3847";
const LEGACY_DEFAULT_BIND: &str = "127.0.0.1:8000";

fn config_revision(raw: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(raw.as_bytes()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    /// Optimistic concurrency token for GUI edits. Never persisted in TOML.
    #[serde(rename = "_revision", skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub bind: String,
    pub local_connection_mode: LocalConnectionMode,
    pub outbound_proxy: OutboundProxyConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Only controls the optional GUI page; it does not revoke MCP connections.
    #[serde(default)]
    pub show_dumpling_mcp: bool,
    #[serde(default)]
    pub state_path: PathBuf,
    pub logging: LoggingConfig,
    pub feishu: FeishuConfig,
    pub telegram: TelegramConfig,
    pub wechat: WechatConfig,
    pub wecom: WecomConfig,
    pub feishu_accounts: Vec<FeishuConfig>,
    pub telegram_accounts: Vec<TelegramConfig>,
    pub wechat_accounts: Vec<WechatConfig>,
    pub wecom_accounts: Vec<WecomConfig>,
    pub bridge: BridgeConfig,
    pub gmclaw_bridge: crate::gmclaw_im::GmClawBridgeConfig,
    pub ai_gateway: crate::ai_gateway::config::AiGatewayConfig,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LocalConnectionMode {
    #[default]
    Standard,
    VpnCompatible,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutboundProxyMode {
    #[default]
    System,
    Direct,
    Custom,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OutboundProxyConfig {
    pub mode: OutboundProxyMode,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FeishuConfig {
    pub enabled: bool,
    pub account_id: String,
    pub app_id: String,
    pub app_secret: String,
    pub display_name: String,
    pub mention_only: bool,
    pub allowed_open_ids: Vec<String>,
    pub allowed_chat_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TelegramConfig {
    pub enabled: bool,
    pub account_id: String,
    #[serde(alias = "bot_token")]
    pub bot_token: String,
    pub display_name: String,
    #[serde(alias = "mention_only")]
    pub mention_only: bool,
    #[serde(alias = "allowed_chat_ids")]
    pub allowed_chat_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WechatConfig {
    pub enabled: bool,
    pub account_id: String,
    pub bot_token: String,
    pub display_name: String,
    pub base_url: String,
    pub user_id: String,
    pub bot_type: String,
    pub allowed_user_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WecomConfig {
    pub enabled: bool,
    pub account_id: String,
    pub bot_id: String,
    pub secret: String,
    pub display_name: String,
    pub websocket_url: String,
    pub allowed_user_ids: Vec<String>,
    pub allowed_chat_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BridgeConfig {
    pub enabled: bool,
    pub account_id: String,
    pub send_streaming: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LoggingConfig {
    pub diagnostic: bool,
    pub max_mb: u64,
    pub retention_days: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_cleanup: Option<LogPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime_cleanup: Option<LogPolicy>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct LogPolicies {
    pub requests: LogPolicy,
    pub runtime: LogPolicy,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "mode", content = "value")]
pub enum LogPolicy {
    Days(u32),
    Size(u32),
    Off,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            revision: None,
            bind: DEFAULT_BIND.to_string(),
            local_connection_mode: LocalConnectionMode::default(),
            outbound_proxy: OutboundProxyConfig::default(),
            language: None,
            theme: None,
            show_dumpling_mcp: false,
            state_path: PathBuf::from("codexhub-state.json"),
            logging: LoggingConfig::default(),
            feishu: FeishuConfig::default(),
            telegram: TelegramConfig::default(),
            wechat: WechatConfig::default(),
            wecom: WecomConfig::default(),
            feishu_accounts: Vec::new(),
            telegram_accounts: Vec::new(),
            wechat_accounts: Vec::new(),
            wecom_accounts: Vec::new(),
            bridge: BridgeConfig::default(),
            gmclaw_bridge: crate::gmclaw_im::GmClawBridgeConfig::default(),
            ai_gateway: crate::ai_gateway::config::AiGatewayConfig::default(),
        }
    }
}

impl Default for FeishuConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_id: String::new(),
            app_id: String::new(),
            app_secret: String::new(),
            display_name: String::new(),
            mention_only: true,
            allowed_open_ids: Vec::new(),
            allowed_chat_ids: Vec::new(),
        }
    }
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_id: String::new(),
            bot_token: String::new(),
            display_name: String::new(),
            mention_only: false,
            allowed_chat_ids: Vec::new(),
        }
    }
}

impl Default for WechatConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_id: "wechat".to_string(),
            bot_token: String::new(),
            display_name: String::new(),
            base_url: String::new(),
            user_id: String::new(),
            bot_type: "3".to_string(),
            allowed_user_ids: Vec::new(),
        }
    }
}

impl Default for WecomConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_id: "wecom".to_string(),
            bot_id: String::new(),
            secret: String::new(),
            display_name: "企业微信机器人".to_string(),
            websocket_url: "wss://openws.work.weixin.qq.com".to_string(),
            allowed_user_ids: Vec::new(),
            allowed_chat_ids: Vec::new(),
        }
    }
}

impl Default for BridgeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_id: "default".to_string(),
            send_streaming: true,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            diagnostic: cfg!(debug_assertions),
            max_mb: 20,
            retention_days: 3,
            request_cleanup: None,
            runtime_cleanup: None,
        }
    }
}

impl AppConfig {
    pub fn log_policy(&self) -> LogPolicies {
        // Older installations stored a 1 GiB request limit and seven days for
        // text files even if neither preference had ever been edited.
        let requests = self.logging.request_cleanup.unwrap_or_else(|| {
            match self.ai_gateway.request_log_max_mb {
                0 => LogPolicy::Off,
                1024 => LogPolicy::Days(3),
                mb => LogPolicy::Size(mb),
            }
        });
        let runtime = self.logging.runtime_cleanup.unwrap_or_else(|| {
            match self.logging.retention_days {
                0 => LogPolicy::Off,
                7 => LogPolicy::Days(3),
                days => LogPolicy::Days(u32::try_from(days).unwrap_or(u32::MAX)),
            }
        });
        LogPolicies { requests, runtime }
    }

    pub fn set_log_policy(&mut self, policy: LogPolicies) {
        self.logging.request_cleanup = Some(policy.requests);
        self.logging.runtime_cleanup = Some(policy.runtime);
        // A rollback can enforce only the old, category-specific limits.
        self.ai_gateway.request_log_max_mb = match policy.requests {
            LogPolicy::Size(mb) => mb,
            _ => 0,
        };
        self.logging.retention_days = match policy.runtime {
            LogPolicy::Days(days) => u64::from(days),
            _ => 0,
        };
    }

    pub fn apply_platform_defaults(&mut self) -> bool {
        let mut changed = false;
        if self.bind == LEGACY_DEFAULT_BIND {
            self.bind = DEFAULT_BIND.to_string();
            changed = true;
        }

        if self.migrate_legacy_im_accounts() {
            changed = true;
        }

        changed
    }

    pub fn remote_control_base_url(&self) -> String {
        self.remote_control_base_url_for_mode(self.local_connection_mode)
    }

    pub fn local_listen_port(&self) -> Option<u16> {
        self.bind
            .parse::<SocketAddr>()
            .ok()
            .map(|address| address.port())
    }

    pub fn remote_control_base_url_for_mode(&self, mode: LocalConnectionMode) -> String {
        let host_port = self
            .bind
            .parse::<SocketAddr>()
            .ok()
            .map(|addr| {
                let host = if addr.ip().is_loopback() || addr.ip().is_unspecified() {
                    match mode {
                        LocalConnectionMode::Standard => "127.0.0.1".to_string(),
                        LocalConnectionMode::VpnCompatible => "localhost".to_string(),
                    }
                } else {
                    let host = addr.ip().to_string();
                    if host.contains(':') {
                        format!("[{host}]")
                    } else {
                        host
                    }
                };
                format!("{host}:{}", addr.port())
            })
            .unwrap_or_else(|| self.bind.clone());
        format!("http://{host_port}/backend-api")
    }

    pub fn load_or_default(path: &PathBuf) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self {
                revision: Some("missing".into()),
                ..Self::default()
            });
        }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config {}", path.display()))?;
        let mut document: toml::Value = toml::from_str(&raw)
            .with_context(|| format!("failed to parse config {}", path.display()))?;
        let skipped = take_unsupported_providers(&mut document);
        if !skipped.is_empty() {
            tracing::warn!(
                count = skipped.len(),
                "unsupported gateway channels skipped; original configuration retained on disk"
            );
        }
        let mut config: Self = document
            .try_into()
            .with_context(|| format!("failed to parse config {}", path.display()))?;
        config.revision = Some(config_revision(&raw));
        Ok(config)
    }

    pub fn save(&mut self, path: &PathBuf) -> anyhow::Result<()> {
        self.gmclaw_bridge.validate()?;
        for provider in &self.ai_gateway.providers {
            if provider.import_source.is_some() && provider.enabled {
                anyhow::ensure!(
                    !provider.models.is_empty(),
                    "导入渠道需补全模型后启用 / Imported channels require models before enabling"
                );
                anyhow::ensure!(
                    provider
                        .model_aliases
                        .values()
                        .all(|m| provider.models.contains(m)),
                    "导入渠道的模型映射需要核对 / Imported channel aliases require review"
                );
            }
        }
        use std::io::Write;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        std::fs::create_dir_all(parent)?;
        // All processes using this version serialize their writes. The revision
        // check also rejects a stale whole-config save after an import commits.
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path.with_extension("toml.lock"))?;
        fs2::FileExt::lock_exclusive(&lock)?;
        let existing_raw = match std::fs::read_to_string(path) {
            Ok(raw) => Some(raw),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let actual = existing_raw
            .as_deref()
            .map(config_revision)
            .unwrap_or_else(|| "missing".into());
        if self
            .revision
            .as_deref()
            .is_some_and(|expected| expected != actual)
        {
            anyhow::bail!(
                "配置已被其他操作修改，请刷新后重试 / Configuration changed; reload and retry"
            );
        }
        let mut document = toml::Value::try_from(&*self)?;
        document
            .as_table_mut()
            .expect("config table")
            .remove("_revision");
        // The GUI only edits supported providers. Preserve unknown entries from
        // disk when it saves, including fields introduced by a newer version.
        if let Some(existing) = existing_raw {
            let mut existing: toml::Value = toml::from_str(&existing)
                .with_context(|| format!("failed to parse config {}", path.display()))?;
            let unsupported = take_unsupported_providers(&mut existing);
            if !unsupported.is_empty() {
                document["aiGateway"]["providers"]
                    .as_array_mut()
                    .expect("serialized providers must be an array")
                    .extend(unsupported);
            }
        }
        let raw = toml::to_string_pretty(&document)?;
        if let Some(parent) = path.parent().filter(|path| !path.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).with_context(|| {
                format!("failed to create config directory {}", parent.display())
            })?;
        }
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(raw.as_bytes())?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(path)
            .map_err(|e| e.error)
            .with_context(|| format!("failed to write config {}", path.display()))?;
        self.revision = Some(config_revision(&raw));
        Ok(())
    }

    pub fn migrate_legacy_im_accounts(&mut self) -> bool {
        let mut changed = false;
        if self.feishu_accounts.is_empty() && self.feishu.is_configured() {
            let mut account = self.feishu.clone();
            if account.account_id.trim().is_empty() {
                account.account_id = non_empty(&self.bridge.account_id)
                    .or_else(|| non_empty(&account.app_id))
                    .unwrap_or_else(|| "default".to_string());
            }
            self.feishu_accounts.push(account);
            changed = true;
        }
        if self.telegram_accounts.is_empty() && self.telegram.is_configured() {
            let mut account = self.telegram.clone();
            if account.account_id.trim().is_empty() {
                account.account_id = "telegram".to_string();
            }
            self.telegram_accounts.push(account);
            changed = true;
        }
        if self.wechat_accounts.is_empty() && self.wechat.is_configured() {
            let mut account = self.wechat.clone();
            if account.account_id.trim().is_empty() {
                account.account_id = "wechat".to_string();
            }
            self.wechat_accounts.push(account);
            changed = true;
        }
        if self.wecom_accounts.is_empty() && self.wecom.is_configured() {
            let mut account = self.wecom.clone();
            if account.account_id.trim().is_empty() {
                account.account_id = "wecom".to_string();
            }
            self.wecom_accounts.push(account);
            changed = true;
        }
        changed
    }

    pub fn effective_feishu_accounts(&self) -> Vec<FeishuConfig> {
        effective_accounts(&self.feishu_accounts, &self.feishu, |account| {
            account.is_configured()
        })
        .into_iter()
        .map(|mut account| {
            if account.account_id.trim().is_empty() {
                account.account_id =
                    non_empty(&account.app_id).unwrap_or_else(|| "default".to_string());
            }
            account
        })
        .collect()
    }

    pub fn feishu_account(&self, account_id: &str) -> Option<FeishuConfig> {
        find_account(&self.effective_feishu_accounts(), account_id, |account| {
            account.account_id.as_str()
        })
    }

    pub fn effective_telegram_accounts(&self) -> Vec<TelegramConfig> {
        effective_accounts(&self.telegram_accounts, &self.telegram, |account| {
            account.is_configured()
        })
        .into_iter()
        .map(|mut account| {
            if account.account_id.trim().is_empty() {
                account.account_id = "telegram".to_string();
            }
            account
        })
        .collect()
    }

    pub fn telegram_account(&self, account_id: &str) -> Option<TelegramConfig> {
        find_account(&self.effective_telegram_accounts(), account_id, |account| {
            account.account_id.as_str()
        })
    }

    pub fn effective_wechat_accounts(&self) -> Vec<WechatConfig> {
        effective_accounts(&self.wechat_accounts, &self.wechat, |account| {
            account.is_configured()
        })
        .into_iter()
        .map(|mut account| {
            if account.account_id.trim().is_empty() {
                account.account_id = "wechat".to_string();
            }
            account
        })
        .collect()
    }

    pub fn wechat_account(&self, account_id: &str) -> Option<WechatConfig> {
        find_account(&self.effective_wechat_accounts(), account_id, |account| {
            account.account_id.as_str()
        })
    }

    pub fn effective_wecom_accounts(&self) -> Vec<WecomConfig> {
        effective_accounts(&self.wecom_accounts, &self.wecom, |account| {
            account.is_configured()
        })
        .into_iter()
        .map(|mut account| {
            if account.account_id.trim().is_empty() {
                account.account_id = "wecom".to_string();
            }
            account
        })
        .collect()
    }

    pub fn wecom_account(&self, account_id: &str) -> Option<WecomConfig> {
        find_account(&self.effective_wecom_accounts(), account_id, |account| {
            account.account_id.as_str()
        })
    }

    pub fn upsert_feishu_account(&mut self, account: FeishuConfig) {
        upsert_account(&mut self.feishu_accounts, account, |account| {
            account.account_id.as_str()
        });
    }

    pub fn upsert_telegram_account(&mut self, account: TelegramConfig) {
        upsert_account(&mut self.telegram_accounts, account, |account| {
            account.account_id.as_str()
        });
    }

    pub fn upsert_wechat_account(&mut self, account: WechatConfig) {
        upsert_account(&mut self.wechat_accounts, account, |account| {
            account.account_id.as_str()
        });
    }

    pub fn upsert_wecom_account(&mut self, account: WecomConfig) {
        upsert_account(&mut self.wecom_accounts, account, |account| {
            account.account_id.as_str()
        });
    }

    pub fn remove_im_account(&mut self, platform: &str, account_id: &str) -> bool {
        let account_id = account_id.trim();
        if account_id.is_empty() {
            return false;
        }
        match platform.trim().to_ascii_lowercase().as_str() {
            "feishu" => remove_account(&mut self.feishu_accounts, account_id, |account| {
                account.account_id.as_str()
            }),
            "telegram" => remove_account(&mut self.telegram_accounts, account_id, |account| {
                account.account_id.as_str()
            }),
            "wechat" => remove_account(&mut self.wechat_accounts, account_id, |account| {
                account.account_id.as_str()
            }),
            "wecom" => remove_account(&mut self.wecom_accounts, account_id, |account| {
                account.account_id.as_str()
            }),
            _ => false,
        }
    }

    pub fn set_im_account_enabled(
        &mut self,
        platform: &str,
        account_id: &str,
        enabled: bool,
    ) -> bool {
        let account_id = account_id.trim();
        if account_id.is_empty() {
            return false;
        }
        match platform.trim().to_ascii_lowercase().as_str() {
            "feishu" => set_account_enabled(
                &mut self.feishu_accounts,
                account_id,
                enabled,
                |account| account.account_id.as_str(),
                |account| &mut account.enabled,
            ),
            "telegram" => set_account_enabled(
                &mut self.telegram_accounts,
                account_id,
                enabled,
                |account| account.account_id.as_str(),
                |account| &mut account.enabled,
            ),
            "wechat" => set_account_enabled(
                &mut self.wechat_accounts,
                account_id,
                enabled,
                |account| account.account_id.as_str(),
                |account| &mut account.enabled,
            ),
            "wecom" => set_account_enabled(
                &mut self.wecom_accounts,
                account_id,
                enabled,
                |account| account.account_id.as_str(),
                |account| &mut account.enabled,
            ),
            _ => false,
        }
    }

    pub fn ensure_telegram_allowed_chat_id(
        &mut self,
        account_id: &str,
        chat_id: &str,
    ) -> TelegramChatAllowResult {
        let account_id = account_id.trim();
        let chat_id = chat_id.trim();
        if account_id.is_empty() || chat_id.is_empty() {
            return TelegramChatAllowResult::AccountNotFound;
        }
        self.migrate_legacy_im_accounts();
        let Some(account) = self.telegram_accounts.iter_mut().find(|account| {
            account.account_id.trim() == account_id
                || (account.account_id.trim().is_empty() && account_id == "telegram")
        }) else {
            if self.telegram.account_id.trim() == account_id
                || (self.telegram.account_id.trim().is_empty() && account_id == "telegram")
            {
                return ensure_telegram_chat_id_on_account(&mut self.telegram, chat_id);
            }
            return TelegramChatAllowResult::AccountNotFound;
        };
        let result = ensure_telegram_chat_id_on_account(account, chat_id);
        if self.telegram.account_id.trim() == account_id
            || (self.telegram.account_id.trim().is_empty() && account_id == "telegram")
        {
            self.telegram.allowed_chat_ids = account.allowed_chat_ids.clone();
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelegramChatAllowResult {
    Allowed,
    Bound,
    Denied,
    AccountNotFound,
}

impl TelegramChatAllowResult {
    pub fn should_save(self) -> bool {
        matches!(self, Self::Bound)
    }
}

fn ensure_telegram_chat_id_on_account(
    account: &mut TelegramConfig,
    chat_id: &str,
) -> TelegramChatAllowResult {
    if account
        .allowed_chat_ids
        .iter()
        .any(|allowed| allowed.trim() == chat_id)
    {
        return TelegramChatAllowResult::Allowed;
    }
    if !account.allowed_chat_ids.is_empty() {
        return TelegramChatAllowResult::Denied;
    }
    account.allowed_chat_ids.push(chat_id.to_string());
    TelegramChatAllowResult::Bound
}

impl FeishuConfig {
    pub fn is_configured(&self) -> bool {
        !self.app_id.trim().is_empty() && !self.app_secret.trim().is_empty()
    }

    pub fn is_active(&self) -> bool {
        self.enabled && self.is_configured()
    }
}

impl TelegramConfig {
    pub fn is_configured(&self) -> bool {
        !self.bot_token.trim().is_empty()
    }

    pub fn is_active(&self) -> bool {
        self.enabled && self.is_configured()
    }
}

impl WechatConfig {
    pub fn is_configured(&self) -> bool {
        !self.bot_token.trim().is_empty()
    }

    pub fn is_active(&self) -> bool {
        self.enabled && self.is_configured()
    }
}

impl WecomConfig {
    pub fn is_configured(&self) -> bool {
        !self.bot_id.trim().is_empty() && !self.secret.trim().is_empty()
    }

    pub fn is_active(&self) -> bool {
        self.enabled && self.is_configured()
    }
}

fn effective_accounts<T: Clone>(
    accounts: &[T],
    legacy: &T,
    configured: impl Fn(&T) -> bool,
) -> Vec<T> {
    if !accounts.is_empty() {
        accounts.to_vec()
    } else if configured(legacy) {
        vec![legacy.clone()]
    } else {
        Vec::new()
    }
}

fn upsert_account<T>(accounts: &mut Vec<T>, account: T, account_id: impl Fn(&T) -> &str) {
    let id = account_id(&account).trim().to_string();
    if let Some(existing) = accounts
        .iter_mut()
        .find(|existing| account_id(existing).trim() == id)
    {
        *existing = account;
    } else {
        accounts.push(account);
    }
}

fn remove_account<T>(
    accounts: &mut Vec<T>,
    account_id: &str,
    get_account_id: impl Fn(&T) -> &str,
) -> bool {
    let before = accounts.len();
    accounts.retain(|account| get_account_id(account).trim() != account_id);
    accounts.len() != before
}

fn set_account_enabled<T>(
    accounts: &mut [T],
    account_id: &str,
    enabled: bool,
    get_account_id: impl Fn(&T) -> &str,
    get_enabled: impl Fn(&mut T) -> &mut bool,
) -> bool {
    let Some(account) = accounts
        .iter_mut()
        .find(|account| get_account_id(account).trim() == account_id)
    else {
        return false;
    };
    *get_enabled(account) = enabled;
    true
}

fn find_account<T: Clone>(
    accounts: &[T],
    account_id: &str,
    get_account_id: impl Fn(&T) -> &str,
) -> Option<T> {
    let account_id = account_id.trim();
    accounts
        .iter()
        .find(|account| get_account_id(account).trim() == account_id)
        .cloned()
}

fn take_unsupported_providers(document: &mut toml::Value) -> Vec<toml::Value> {
    let Some(providers) = document
        .get_mut("aiGateway")
        .and_then(|gateway| gateway.get_mut("providers"))
        .and_then(toml::Value::as_array_mut)
    else {
        return Vec::new();
    };
    let mut unsupported = Vec::new();
    providers.retain(|provider| {
        let unknown = provider
            .get("providerType")
            .and_then(toml::Value::as_str)
            .is_some_and(|kind| {
                serde_json::from_value::<crate::ai_gateway::config::ProviderType>(
                    serde_json::Value::String(kind.to_owned()),
                )
                .is_err()
            });
        if unknown {
            unsupported.push(provider.clone());
        }
        !unknown
    });
    unsupported
}

fn non_empty(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        AppConfig, LogPolicies, LogPolicy, OutboundProxyMode, TelegramChatAllowResult, TelegramConfig,
    };

    #[test]
    fn log_policy_migrates_defaults_and_preserves_independent_choices() {
        use LogPolicy::{Days, Off, Size};
        let both = |requests, runtime| LogPolicies { requests, runtime };
        assert_eq!(AppConfig::default().log_policy(), both(Days(3), Days(3)));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        for (mb, days, expected) in [
            (1024, 7, both(Days(3), Days(3))),
            (0, 7, both(Off, Days(3))),
            (256, 0, both(Size(256), Off)),
            (1024, 14, both(Days(3), Days(14))),
        ] {
            let raw = format!(
                "[logging]\nretentionDays = {days}\n[aiGateway]\nrequestLogMaxMb = {mb}\n"
            );
            std::fs::write(&path, raw).unwrap();
            let mut config = AppConfig::load_or_default(&path).unwrap();
            assert_eq!(config.log_policy(), expected);
            for policy in [
                both(Days(7), Size(512)),
                both(Size(1024), Days(7)),
                both(Off, Off),
                both(Days(4), Days(14)),
            ] {
                config.set_log_policy(policy);
                let wire = serde_json::to_value(&config).unwrap();
                config = serde_json::from_value(wire).unwrap();
                assert_eq!(config.log_policy(), policy);
                config.save(&path).unwrap();
                config = AppConfig::load_or_default(&path).unwrap();
                assert_eq!(config.log_policy(), policy);
            }
        }
    }

    #[test]
    fn unsupported_channels_survive_config_save_without_entering_runtime() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let raw = r#"
[[aiGateway.providers]]
name = "future"
providerType = "gemini_generate_content"
enabled = true
apiKey = "test-key"
models = ["gemini-test"]
[aiGateway.providers.futureOptions]
flag = true
[[aiGateway.providers]]
name = "working"
providerType = "open_ai_responses"
models = ["gpt-test"]
"#;
        std::fs::write(&path, raw).unwrap();
        let original: toml::Value = toml::from_str(raw).unwrap();
        let mut config = AppConfig::load_or_default(&path).unwrap();
        assert_eq!(config.ai_gateway.providers.len(), 1);
        assert_eq!(config.ai_gateway.providers[0].name, "working");
        assert!(config.ai_gateway.select_provider("gemini-test").is_none());
        config.ai_gateway.providers[0].name = "edited".into();
        for _ in 0..2 {
            config.save(&path).unwrap();
            let saved: toml::Value =
                toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let providers = saved["aiGateway"]["providers"].as_array().unwrap();
            assert_eq!(providers.len(), 2);
            assert_eq!(providers[0]["name"].as_str(), Some("edited"));
            assert_eq!(providers[1], original["aiGateway"]["providers"][0]);
            config = AppConfig::load_or_default(&path).unwrap();
            assert_eq!(config.ai_gateway.providers.len(), 1);
        }
    }

    #[test]
    fn unsupported_channels_do_not_hide_invalid_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        for raw in [
            "[[aiGateway.providers]]\nproviderType = 123",
            "[[aiGateway.providers]]\nproviderType = 'open_ai_responses'\nenabled = 'bad'",
            "[[aiGateway.providers]]\nproviderType = 'gemini_generate_content'\ninvalid = [",
        ] {
            std::fs::write(&path, raw).unwrap();
            assert!(AppConfig::load_or_default(&path).is_err());
        }
    }

    #[test]
    fn missing_outbound_proxy_config_defaults_to_system() {
        let config: AppConfig = toml::from_str("bind = '127.0.0.1:3847'").unwrap();
        assert_eq!(config.outbound_proxy.mode, OutboundProxyMode::System);
        assert!(config.outbound_proxy.url.is_empty());
    }

    #[test]
    fn legacy_fast_startup_setting_is_ignored_and_not_written_back() {
        let config: AppConfig =
            toml::from_str("bind = '127.0.0.1:3847'\ncodexAppFastStartup = true\n").unwrap();
        let serialized = toml::to_string(&config).unwrap();
        assert!(!serialized.contains("codexAppFastStartup"));
    }

    #[test]
    fn telegram_empty_allowlist_binds_first_private_chat() {
        let mut config = AppConfig::default();
        config.telegram_accounts.push(TelegramConfig {
            account_id: "tg_1".to_string(),
            bot_token: "token".to_string(),
            ..TelegramConfig::default()
        });

        assert_eq!(
            config.ensure_telegram_allowed_chat_id("tg_1", "123"),
            TelegramChatAllowResult::Bound
        );
        assert_eq!(
            config.telegram_accounts[0].allowed_chat_ids,
            vec!["123".to_string()]
        );
        assert_eq!(
            config.ensure_telegram_allowed_chat_id("tg_1", "123"),
            TelegramChatAllowResult::Allowed
        );
        assert_eq!(
            config.ensure_telegram_allowed_chat_id("tg_1", "456"),
            TelegramChatAllowResult::Denied
        );
    }

    #[test]
    fn telegram_legacy_default_account_can_bind_first_chat() {
        let mut config = AppConfig::default();
        config.telegram.bot_token = "token".to_string();

        assert_eq!(
            config.ensure_telegram_allowed_chat_id("telegram", "123"),
            TelegramChatAllowResult::Bound
        );
        assert_eq!(config.telegram.allowed_chat_ids, vec!["123".to_string()]);
        assert_eq!(
            config.telegram_accounts[0].allowed_chat_ids,
            vec!["123".to_string()]
        );
    }

    #[test]
    fn wecom_legacy_account_migrates_and_is_resolved() {
        let mut config = AppConfig::default();
        config.wecom.bot_id = "bot-1".to_string();
        config.wecom.secret = "secret-1".to_string();
        assert!(config.migrate_legacy_im_accounts());
        let account = config.wecom_account("wecom").expect("wecom account");
        assert_eq!(account.bot_id, "bot-1");
        assert!(account.is_active());
    }
}
