use crate::config::LocalConnectionMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GuiLocale {
    ZhCn,
    EnUs,
}

impl GuiLocale {
    pub(super) fn from_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "zh-cn" | "zh_cn" | "zh" | "cn" => Some(Self::ZhCn),
            "en-us" | "en_us" | "en" => Some(Self::EnUs),
            _ => None,
        }
    }

    pub(super) fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

impl Default for GuiLocale {
    fn default() -> Self {
        Self::ZhCn
    }
}

#[derive(Clone, Copy)]
pub(super) struct GuiText {
    pub(super) locale: GuiLocale,
}

impl GuiText {
    pub(super) fn chatgpt_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "ChatGPT（账号登录）",
            GuiLocale::EnUs => "ChatGPT (Sign in)",
        }
    }

    pub(super) fn new(locale: GuiLocale) -> Self {
        Self { locale }
    }

    pub(super) fn version(self) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("版本 {}", env!("CARGO_PKG_VERSION")),
            GuiLocale::EnUs => format!("Version {}", env!("CARGO_PKG_VERSION")),
        }
    }

    pub(super) fn file_menu(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "文件",
            GuiLocale::EnUs => "&File",
        }
    }

    pub(super) fn close_window(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "关闭窗口\tCtrl+W",
            GuiLocale::EnUs => "&Close Window\tCtrl+W",
        }
    }

    pub(super) fn close_window_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "隐藏窗口，TianCaiSpaceHub 会继续在托盘运行",
            GuiLocale::EnUs => "Hide this window and keep TianCaiSpaceHub running in the tray",
        }
    }

    pub(super) fn minimize(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "最小化\tCtrl+M",
            GuiLocale::EnUs => "Mi&nimize\tCtrl+M",
        }
    }

    pub(super) fn minimize_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "最小化窗口",
            GuiLocale::EnUs => "Minimize this window",
        }
    }

    pub(super) fn quit(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "退出 TianCaiSpaceHub\tCtrl+Q",
            GuiLocale::EnUs => "&Quit TianCaiSpaceHub\tCtrl+Q",
        }
    }

    pub(super) fn quit_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "退出 TianCaiSpaceHub 并停止本地服务",
            GuiLocale::EnUs => "Quit TianCaiSpaceHub and stop the local service",
        }
    }

    pub(super) fn tray_open(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "打开 TianCaiSpaceHub",
            GuiLocale::EnUs => "Open TianCaiSpaceHub",
        }
    }

    pub(super) fn tray_open_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "显示主窗口",
            GuiLocale::EnUs => "Show the main window",
        }
    }

    pub(super) fn language_menu(self) -> &'static str {
        "&Language / 语言"
    }

    pub(super) fn language_zh_cn(self) -> &'static str {
        "中文（简体）"
    }

    pub(super) fn language_en_us(self) -> &'static str {
        "English"
    }

    pub(super) fn language_restart_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "语言设置已保存，重启 TianCaiSpaceHub 后生效。",
            GuiLocale::EnUs => "Language saved. Restart TianCaiSpaceHub to apply it.",
        }
    }

    pub(super) fn language_save_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "语言设置保存失败",
            GuiLocale::EnUs => "Failed to save language setting",
        }
    }

    pub(super) fn theme_menu(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "主题",
            GuiLocale::EnUs => "&Theme",
        }
    }

    pub(super) fn theme_system(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "跟随系统",
            GuiLocale::EnUs => "Follow System",
        }
    }

    pub(super) fn theme_light(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "浅色",
            GuiLocale::EnUs => "Light",
        }
    }

    pub(super) fn theme_dark(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "深色",
            GuiLocale::EnUs => "Dark",
        }
    }

    pub(super) fn theme_restart_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "主题设置已保存，重启 TianCaiSpaceHub 后生效。",
            GuiLocale::EnUs => "Theme saved. Restart TianCaiSpaceHub to apply it.",
        }
    }

    pub(super) fn theme_save_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "主题设置保存失败",
            GuiLocale::EnUs => "Failed to save theme setting",
        }
    }

    pub(super) fn network_menu(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "网络",
            GuiLocale::EnUs => "&Network",
        }
    }

    pub(super) fn outbound_proxy_system(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "跟随系统代理",
            GuiLocale::EnUs => "Use System Proxy",
        }
    }

    pub(super) fn outbound_proxy_system_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "TianCaiSpaceHub 访问外部 API 时跟随系统代理设置",
            GuiLocale::EnUs => "Use the system proxy for TianCaiSpaceHub external API requests",
        }
    }

    pub(super) fn outbound_proxy_direct(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "强制直连",
            GuiLocale::EnUs => "Direct Connection",
        }
    }

    pub(super) fn outbound_proxy_direct_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "TianCaiSpaceHub 访问外部 API 时不使用任何代理",
            GuiLocale::EnUs => "Do not use a proxy for TianCaiSpaceHub external API requests",
        }
    }

    pub(super) fn outbound_proxy_custom(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "自定义 HTTP/SOCKS5 代理...",
            GuiLocale::EnUs => "Custom HTTP/SOCKS5 Proxy...",
        }
    }

    pub(super) fn outbound_proxy_custom_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "指定 TianCaiSpaceHub 自身使用的出站代理",
            GuiLocale::EnUs => "Set an explicit outbound proxy for TianCaiSpaceHub",
        }
    }

    pub(super) fn outbound_proxy_prompt(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "输入代理 URL，例如 http://127.0.0.1:7890 或 socks5://127.0.0.1:1080"
            }
            GuiLocale::EnUs => {
                "Enter a proxy URL, such as http://127.0.0.1:7890 or socks5://127.0.0.1:1080"
            }
        }
    }

    pub(super) fn outbound_proxy_restart_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "出站代理设置已保存，重启 TianCaiSpaceHub 后生效。",
            GuiLocale::EnUs => "Outbound proxy saved. Restart TianCaiSpaceHub to apply it.",
        }
    }

    pub(super) fn outbound_proxy_applied_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "出站代理设置已保存并立即生效。",
            GuiLocale::EnUs => "Outbound proxy saved and applied.",
        }
    }

    pub(super) fn outbound_proxy_save_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "出站代理设置保存失败",
            GuiLocale::EnUs => "Failed to save outbound proxy setting",
        }
    }

    pub(super) fn help_menu(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "帮助",
            GuiLocale::EnUs => "&Help",
        }
    }

    pub(super) fn check_updates(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "检查更新",
            GuiLocale::EnUs => "Check for Updates",
        }
    }

    pub(super) fn check_updates_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "检查 GitHub Releases 是否有新版本",
            GuiLocale::EnUs => "Check GitHub Releases for a newer TianCaiSpaceHub version",
        }
    }

    pub(super) fn export_connection_diagnostics(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "导出连接诊断包",
            GuiLocale::EnUs => "Export Connection Diagnostics",
        }
    }

    pub(super) fn export_connection_diagnostics_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "导出 Codex / VSCode / CLI 连接状态和最近日志，不包含 AI Gateway 请求日志"
            }
            GuiLocale::EnUs => {
                "Export Codex / VS Code / CLI connection state and recent logs without AI Gateway request logs"
            }
        }
    }

    pub(super) fn about(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "关于 TianCaiSpaceHub",
            GuiLocale::EnUs => "&About TianCaiSpaceHub",
        }
    }

    pub(super) fn status_overview(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "状态概览",
            GuiLocale::EnUs => "Status",
        }
    }

    pub(super) fn overview_model_count(self, count: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("已配置 {count} 个模型"),
            GuiLocale::EnUs => format!("{count} models configured"),
        }
    }

    pub(super) fn overview_unsupported(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "暂不支持",
            GuiLocale::EnUs => "Not supported yet",
        }
    }

    pub(super) fn codex_control_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex App 控制通道",
            GuiLocale::EnUs => "Codex App Control",
        }
    }

    pub(super) fn vscode_extension(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "VS Code 插件",
            GuiLocale::EnUs => "VS Code Extension",
        }
    }

    pub(super) fn codex_cli(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex CLI",
            GuiLocale::EnUs => "Codex CLI",
        }
    }

    pub(super) fn local_service(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地服务",
            GuiLocale::EnUs => "Local Service",
        }
    }

    pub(super) fn local_connection_standard(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "标准连接",
            GuiLocale::EnUs => "Standard connection",
        }
    }

    pub(super) fn local_connection_vpn_compatible(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "VPN 兼容连接",
            GuiLocale::EnUs => "VPN-compatible connection",
        }
    }

    pub(super) fn local_connection_label(self, mode: LocalConnectionMode) -> &'static str {
        match mode {
            LocalConnectionMode::Standard => self.local_connection_standard(),
            LocalConnectionMode::VpnCompatible => self.local_connection_vpn_compatible(),
        }
    }

    pub(super) fn local_connection_settings(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "连接设置",
            GuiLocale::EnUs => "Connection settings",
        }
    }

    pub(super) fn local_connection_settings_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "切换本地服务连接方式",
            GuiLocale::EnUs => "Switch how the local service is reached",
        }
    }

    pub(super) fn switch_to_vpn_compatible_connection(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "切换到 VPN 兼容连接",
            GuiLocale::EnUs => "Switch to VPN-compatible connection",
        }
    }

    pub(super) fn switch_to_standard_connection(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "切回标准连接",
            GuiLocale::EnUs => "Switch to standard connection",
        }
    }

    pub(super) fn local_connection_switch_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "切换后需要重启 TianCaiSpaceHub，之后再重新初始化 Codex 配置。",
            GuiLocale::EnUs => {
                "Restart TianCaiSpaceHub after switching, then initialize Codex config again."
            }
        }
    }

    pub(super) fn local_connection_restart_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "连接模式已更新。请重启 TianCaiSpaceHub，之后再重新初始化 Codex 配置。"
            }
            GuiLocale::EnUs => {
                "Connection mode updated. Restart TianCaiSpaceHub, then initialize Codex config again."
            }
        }
    }

    pub(super) fn local_connection_save_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "连接模式保存失败",
            GuiLocale::EnUs => "Failed to save connection mode",
        }
    }

    pub(super) fn local_connection_detected_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地连接异常",
            GuiLocale::EnUs => "Local Connection Issue",
        }
    }

    pub(super) fn local_connection_detected_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "检测到当前网络环境可能影响本地连接，建议切换到 VPN 兼容连接。切换后需要重启 TianCaiSpaceHub。"
            }
            GuiLocale::EnUs => {
                "The current network environment may affect local connections. Switch to VPN-compatible connection, then restart TianCaiSpaceHub."
            }
        }
    }

    pub(super) fn detecting(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "检测中",
            GuiLocale::EnUs => "Checking",
        }
    }

    pub(super) fn unavailable(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "暂不可用",
            GuiLocale::EnUs => "Unavailable",
        }
    }

    pub(super) fn app_gui_unsupported(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "当前平台暂不支持 App GUI",
            GuiLocale::EnUs => "App GUI is not supported on this platform.",
        }
    }

    pub(super) fn provider_management(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Provider 管理",
            GuiLocale::EnUs => "Provider Management",
        }
    }

    pub(super) fn add(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "新增",
            GuiLocale::EnUs => "Add",
        }
    }

    pub(super) fn save(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存",
            GuiLocale::EnUs => "Save",
        }
    }

    pub(super) fn delete(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除",
            GuiLocale::EnUs => "Delete",
        }
    }

    pub(super) fn enable(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启用",
            GuiLocale::EnUs => "Enable",
        }
    }

    pub(super) fn new_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清空表单，新增一个 provider",
            GuiLocale::EnUs => "Clear the form and add a provider",
        }
    }

    pub(super) fn save_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存或更新当前表单里的 provider",
            GuiLocale::EnUs => "Save or update the provider in the form",
        }
    }

    pub(super) fn delete_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除当前选中的 provider",
            GuiLocale::EnUs => "Delete the selected provider",
        }
    }

    pub(super) fn configure_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存并使用这个模型服务",
            GuiLocale::EnUs => "Save and use this model provider",
        }
    }

    pub(super) fn provider_catalog_loading(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在匹配 ~/.codex/config.toml 里的 provider",
            GuiLocale::EnUs => "Reading providers from ~/.codex/config.toml",
        }
    }

    pub(super) fn provider_name(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Provider 名称",
            GuiLocale::EnUs => "Provider Name",
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "名称",
            GuiLocale::EnUs => "Name",
        }
    }

    pub(super) fn current(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "当前",
            GuiLocale::EnUs => "Current",
        }
    }

    pub(super) fn api_key_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "API Key 已保存时会用星号显示；需要更换时直接输入新 key。",
            GuiLocale::EnUs => "Saved API keys are masked. Enter a new key to replace it.",
        }
    }

    pub(super) fn image_generation_feature(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "过滤生图工具",
            GuiLocale::EnUs => "Filter image generation tool",
        }
    }

    pub(super) fn image_generation_feature_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "勾选后，AI Gateway 会从 Codex 请求中移除 image_generation 和 image_gen 生图工具。"
            }
            GuiLocale::EnUs => {
                "When checked, AI Gateway removes image_generation and image_gen tools from Codex requests."
            }
        }
    }

    pub(super) fn image_generation_feature_note(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "实时生效",
            GuiLocale::EnUs => "Applies immediately",
        }
    }

    pub(super) fn ai_gw_behavior(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "网关行为",
            GuiLocale::EnUs => "Gateway Behavior",
        }
    }

    pub(super) fn codex_local_config(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 初始化",
            GuiLocale::EnUs => "Codex Setup",
        }
    }

    pub(super) fn codex_local_config_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "初始化 TianCaiSpaceHub 接入。可恢复受管配置，包括原 ChatGPT 登录状态。"
            }
            GuiLocale::EnUs => {
                "Set up TianCaiSpaceHub integration. Managed settings and the original ChatGPT sign-in can be restored."
            }
        }
    }

    pub(super) fn codex_visible_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 可见模型",
            GuiLocale::EnUs => "Codex visible models",
        }
    }

    pub(super) fn codex_visible_models_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "选择要在 Codex 显示的模型。使用时，Hub 按模型 ID 或别名自动匹配已启用的渠道。"
            }
            GuiLocale::EnUs => {
                "Choose which models appear in Codex. When you use a model, Hub matches its ID or alias to an enabled channel."
            }
        }
    }

    pub(super) fn codex_visible_models_scope_warning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "重要：普通方式启动 Codex App 时，模型列表仍只影响 CLI；请使用上方“增强模式启动 Codex”同步前端模型列表。"
            }
            GuiLocale::EnUs => {
                "Important: With a normally launched Codex App, this list still only affects the CLI. Use Launch Codex in Enhanced Mode above to sync the App model picker."
            }
        }
    }

    pub(super) fn codex_visible_models_warning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "如果找不到可用渠道，请在「模型与渠道」中检查渠道是否启用，以及模型 ID 或别名是否匹配。"
            }
            GuiLocale::EnUs => {
                "If no channel matches, open Models & Channels and check that a channel is enabled and its model ID or alias matches."
            }
        }
    }

    pub(super) fn codex_model_choose_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先选择一个已启用的大模型渠道。",
            GuiLocale::EnUs => "Select an enabled model provider first.",
        }
    }

    pub(super) fn codex_session_history(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "会话历史管理",
            GuiLocale::EnUs => "Session History",
        }
    }

    pub(super) fn codex_session_history_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "把以前的 Codex 会话归到当前入口，之后可以在 Codex App、VS Code 插件或 CLI 里继续打开。"
            }
            GuiLocale::EnUs => {
                "Move existing Codex sessions into the current entry so they can be opened from Codex App, VS Code, or CLI."
            }
        }
    }

    pub(super) fn open_codex_session_history(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "会话历史修复管理",
            GuiLocale::EnUs => "Manage Session History",
        }
    }

    pub(super) fn session_history_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 会话管理",
            GuiLocale::EnUs => "Codex Session History",
        }
    }

    pub(super) fn other_provider_sessions(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "其它会话",
            GuiLocale::EnUs => "Other Sessions",
        }
    }

    pub(super) fn ai_gateway_sessions(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "AI Gateway 会话",
            GuiLocale::EnUs => "AI Gateway Sessions",
        }
    }

    pub(super) fn refresh(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "刷新",
            GuiLocale::EnUs => "Refresh",
        }
    }

    pub(super) fn move_to_ai_gateway(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "归到 AI Gateway",
            GuiLocale::EnUs => "Move to AI Gateway",
        }
    }

    pub(super) fn move_to_ai_gateway_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "把选中的会话移动到 AI Gateway",
            GuiLocale::EnUs => "Move selected sessions to AI Gateway",
        }
    }

    pub(super) fn move_back_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "移动到 Provider...",
            GuiLocale::EnUs => "Move to Provider...",
        }
    }

    pub(super) fn move_back_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "把选中的会话移动到其它 Provider",
            GuiLocale::EnUs => "Move selected sessions to another provider",
        }
    }

    pub(super) fn session_history_selection_hint(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "可按 Ctrl 多选、Shift 连续选择，也可以右键操作。移动后如果 Codex 侧边栏仍看不到，请在 Codex 里重新添加对应 workspace。"
            }
            GuiLocale::EnUs => {
                "Use Ctrl for multiple selection, Shift for ranges, or right-click. If moved sessions still do not appear in Codex, add the workspace again in Codex."
            }
        }
    }

    pub(super) fn session_col_provider(self) -> &'static str {
        "Provider"
    }

    pub(super) fn session_col_preview(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "会话",
            GuiLocale::EnUs => "Session",
        }
    }

    pub(super) fn session_col_workspace(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Workspace",
            GuiLocale::EnUs => "Workspace",
        }
    }

    pub(super) fn session_select_left_first(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先在左侧选择一个会话。",
            GuiLocale::EnUs => "Select a session on the left first.",
        }
    }

    pub(super) fn session_select_right_first(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先在右侧选择一个会话。",
            GuiLocale::EnUs => "Select a session on the right first.",
        }
    }

    pub(super) fn session_select_provider_first(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请选择目标 Provider。",
            GuiLocale::EnUs => "Choose a target provider.",
        }
    }

    pub(super) fn session_target_provider_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "移动会话",
            GuiLocale::EnUs => "Move sessions",
        }
    }

    pub(super) fn session_target_provider_prompt(self, count: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("将选中的 {count} 条会话移动到"),
            GuiLocale::EnUs => {
                if count <= 1 {
                    "Move 1 selected session to".to_string()
                } else {
                    format!("Move {count} selected sessions to")
                }
            }
        }
    }

    pub(super) fn move_sessions_confirm(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "确认移动",
            GuiLocale::EnUs => "Confirm move",
        }
    }

    pub(super) fn session_no_target_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "没有可选的 Provider。请先在 Codex 配置里添加其它 Provider。",
            GuiLocale::EnUs => {
                "No provider is available. Add another provider in Codex settings first."
            }
        }
    }

    pub(super) fn session_move_done(self, count: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                if count <= 1 {
                    "会话归属已更新。".to_string()
                } else {
                    format!("{count} 个会话归属已更新。")
                }
            }
            GuiLocale::EnUs => {
                if count <= 1 {
                    "Session updated.".to_string()
                } else {
                    format!("{count} sessions updated.")
                }
            }
        }
    }

    pub(super) fn save_codex_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存模型列表",
            GuiLocale::EnUs => "Save model list",
        }
    }

    pub(super) fn saving_codex_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存中...",
            GuiLocale::EnUs => "Saving...",
        }
    }

    pub(super) fn codex_models_saved(
        self,
        refresh: &super::api::ModelListRefresh,
        unmatched: &[String],
    ) -> String {
        use super::api::ModelListRefresh::*;
        let mut message = match (self.locale, refresh) {
            (GuiLocale::ZhCn, CcSwitchCatalog) if cfg!(target_os = "linux") =>
                "模型已保存。请在「接入设置」更新配置，再重新打开 Codex CLI 或编辑器。".to_owned(),
            (GuiLocale::EnUs, CcSwitchCatalog) if cfg!(target_os = "linux") =>
                "Saved. Update the connection settings and restart Codex CLI or your editor.".to_owned(),
            (GuiLocale::ZhCn, Disconnected | MissingFromRuntime(_)) if cfg!(target_os = "linux") =>
                "模型已保存。请重新打开 Codex CLI 或编辑器，在模型列表中查看。".to_owned(),
            (GuiLocale::EnUs, Disconnected | MissingFromRuntime(_)) if cfg!(target_os = "linux") =>
                "Saved. Restart Codex CLI or your editor to check the model list.".to_owned(),
            (GuiLocale::ZhCn, NeedsSetup) => "模型已保存到 Hub。请在「接入设置」初始化或更新 ChatGPT / Codex 配置，再打开客户端模型菜单。".to_owned(),
            (GuiLocale::EnUs, NeedsSetup) => "Saved in Hub. Initialize or update ChatGPT / Codex in Connection Settings, then open the client model picker.".to_owned(),
            (GuiLocale::ZhCn, CustomCatalog) => "模型已保存到 Hub。Codex 当前使用自定义模型目录，请在客户端配置中核对目录来源。".to_owned(),
            (GuiLocale::EnUs, CustomCatalog) => "Saved in Hub. Codex uses a custom model catalog. Check the catalog source in the client configuration.".to_owned(),
            (GuiLocale::ZhCn, Incomplete) => "模型已保存到 Hub。Codex 返回的清单不完整，暂时无法确认所选模型，请在客户端模型菜单核对。".to_owned(),
            (GuiLocale::EnUs, Incomplete) => "Saved in Hub. Codex returned an incomplete list. Check the client model picker to confirm your selection.".to_owned(),
            (GuiLocale::ZhCn, CcSwitchCatalog) => "Hub 已保存；Codex 仍使用 CC Switch 模型目录。请在「接入设置」更新配置，再增强启动。".to_owned(),
            (GuiLocale::EnUs, CcSwitchCatalog) => "Saved in Hub. Codex still uses the CC Switch catalog. Update the configuration in Connection Settings, then launch in enhanced mode.".to_owned(),
            (GuiLocale::ZhCn, Disconnected) => "Hub 已保存；Codex 尚未连接。请增强启动后查看模型列表。".to_owned(),
            (GuiLocale::EnUs, Disconnected) => "Saved in Hub. Codex is not connected. Launch in enhanced mode to check the model list.".to_owned(),
            (GuiLocale::ZhCn, MissingFromRuntime(id)) => format!("Hub 已保存；当前 Codex 还未列出 {id}。请完全退出客户端，重新增强启动后查看。"),
            (GuiLocale::EnUs, MissingFromRuntime(id)) => format!("Saved in Hub. The Codex runtime does not list {id} yet. Fully quit the client, then launch in enhanced mode."),
            (GuiLocale::ZhCn, Queried) => "Hub 已保存，Codex 已返回模型清单。请在客户端重新打开模型菜单核对。".to_owned(),
            (GuiLocale::EnUs, Queried) => "Saved in Hub. The Codex runtime returned its model list. Reopen the model picker to check it.".to_owned(),
            (GuiLocale::ZhCn, Failed(_)) => "Hub 已保存，未能刷新 Codex 模型列表。可再次点「保存模型列表」重试。".to_owned(),
            (GuiLocale::EnUs, Failed(_)) => "Saved in Hub. Could not refresh the Codex model list. Select Save model list to retry.".to_owned(),
        };
        if let Failed(detail) = refresh
            && !detail.trim().is_empty()
        {
            message.push('\n');
            message.push_str(detail.trim());
        }
        if let Some(first) = unmatched.first() {
            let count = unmatched.len();
            let hint = match (self.locale, count) {
                (GuiLocale::ZhCn, 1) => {
                    format!("{first} 暂无可用渠道，请到「模型与渠道」配置。")
                }
                (GuiLocale::ZhCn, _) => {
                    format!("{first} 等 {count} 个模型暂无可用渠道，请到「模型与渠道」配置。")
                }
                (GuiLocale::EnUs, 1) => {
                    format!("No enabled channel matches {first}. Check Models & Channels.")
                }
                (GuiLocale::EnUs, _) => format!(
                    "{count} models, including {first}, have no matching channel. Check Models & Channels."
                ),
            };
            message.push('\n');
            message.push_str(&hint);
        }
        message
    }

    pub(super) fn codex_enhanced_launch(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "增强模式启动 Codex",
            GuiLocale::EnUs => "Enhanced Launch",
        }
    }

    pub(super) fn codex_startup_repair(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "检查与修复",
            GuiLocale::EnUs => "Check and repair",
        }
    }

    pub(super) fn codex_startup_repair_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "检查启动、模型与速度选项、插件、浏览器及电脑操控问题，按需修复并提供备份恢复。Hub 保持运行，检查不会自动修复。"
            }
            GuiLocale::EnUs => {
                "Inspect startup, model controls, plugins, browser and computer use. Apply a selected repair with backups and restore. Hub stays open; checks do not apply changes."
            }
        }
    }

    pub(super) fn codex_enhanced_launching(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在增强模式启动 Codex...",
            GuiLocale::EnUs => "Launching Codex in enhanced mode...",
        }
    }

    pub(super) fn codex_enhanced_launch_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "使用 TianCaiSpaceHub 当前模型列表启动 Codex，并同步 Codex 前端模型选项。Codex App 正在运行时，需要先完全退出。"
            }
            GuiLocale::EnUs => {
                "Launch Codex with the current TianCaiSpaceHub model list and sync the model picker. Exit Codex App first if it is already running."
            }
        }
    }

    pub(super) fn codex_enhanced_launch_ready(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 已使用增强模式启动，前端模型列表已同步。",
            GuiLocale::EnUs => {
                "Codex is running in enhanced mode with the custom model list synchronized."
            }
        }
    }

    pub(super) fn codex_enhanced_launch_timeout(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "增强启动等待超时，尚未确认配置同步完成。请保留此提示并导出连接诊断包。"
            }
            GuiLocale::EnUs => {
                "Enhanced startup timed out before configuration sync could be confirmed. Keep this message and export connection diagnostics."
            }
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quit_timeout_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "ChatGPT 增强启动超时",
            GuiLocale::EnUs => "ChatGPT enhanced launch timed out",
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quit_action(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "完全退出 ChatGPT",
            GuiLocale::EnUs => "Quit ChatGPT completely",
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quit_warning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "完全退出可能中断正在进行的任务。若 ChatGPT 未正常退出，Hub 将结束剩余的 ChatGPT 进程。",
            GuiLocale::EnUs => "Quitting may interrupt active tasks. If ChatGPT does not close normally, Hub will end the remaining ChatGPT processes.",
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quitting(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在退出 ChatGPT…",
            GuiLocale::EnUs => "Quitting ChatGPT…",
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quit_finished(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "ChatGPT 已完全退出。",
            GuiLocale::EnUs => "ChatGPT has quit completely.",
        }
    }

    #[cfg(windows)]
    pub(super) fn codex_quit_diagnostics(self, number: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("诊断编号 {number}。可从「帮助 → 导出连接诊断」导出本次记录。"),
            GuiLocale::EnUs => format!("Diagnostic ID {number}. Use Help → 导出连接诊断 (Export connection diagnostics) to export this attempt."),
        }
    }

    pub(super) fn codex_enhanced_launch_close_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先关闭 Codex App",
            GuiLocale::EnUs => "Exit Codex App First",
        }
    }

    pub(super) fn codex_enhanced_launch_waiting_for_close(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在等待 Codex App 退出...",
            GuiLocale::EnUs => "Waiting for Codex App to exit...",
        }
    }

    pub(super) fn codex_enhanced_launch_confirm(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "增强模式启动",
            GuiLocale::EnUs => "Launch in Enhanced Mode",
        }
    }

    pub(super) fn codex_enhanced_launch_close_running(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "检测到 Codex App 正在运行。请完全退出 Codex App，退出后即可使用增强模式启动。"
            }
            GuiLocale::EnUs => {
                "Codex App is running. Exit it completely before launching in enhanced mode."
            }
        }
    }

    pub(super) fn codex_enhanced_launch_ready_to_start(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未检测到 Codex App 进程，可以使用增强模式启动 Codex。",
            GuiLocale::EnUs => "Codex App is not running. Enhanced mode is ready.",
        }
    }

    pub(super) fn codex_enhanced_launch_check_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "暂时无法检测 Codex App 状态，请稍后重试。",
            GuiLocale::EnUs => "Could not check Codex App status. Please try again.",
        }
    }

    pub(super) fn codex_enhanced_launch_check_failed_detail(self, detail: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "暂时无法检测 Codex App 状态。请稍后重试；如果反复出现，请完全退出并重新打开 TianCaiSpaceHub。\n检测详情：{detail}"
            ),
            GuiLocale::EnUs => format!(
                "Could not check Codex App status. Please try again. If it keeps happening, fully exit and reopen TianCaiSpaceHub.\nDetails: {detail}"
            ),
        }
    }

    pub(super) fn provider_websocket(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "优先使用 WebSocket",
            GuiLocale::EnUs => "Prefer WebSocket",
        }
    }

    pub(super) fn provider_websocket_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "适用于 OpenAI 和 ChatGPT 登录渠道。不支持时，Codex 会尝试重连并回退至普通连接。保存后请重新打开 Codex 客户端。"
            }
            GuiLocale::EnUs => {
                "For OpenAI and ChatGPT account channels. Codex may retry before falling back to a standard connection. Reopen your Codex client after saving."
            }
        }
    }

    pub(super) fn provider_websocket_saved(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "连接设置已保存，重新打开 Codex 客户端后生效。",
            GuiLocale::EnUs => "Connection setting saved. Reopen your Codex client to apply it.",
        }
    }

    pub(super) fn clear_codex_access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "恢复 Codex 原有配置",
            GuiLocale::EnUs => "Restore Codex Config",
        }
    }

    pub(super) fn clear_codex_access_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "恢复写入前的 Codex 连接",
            GuiLocale::EnUs => "Restore the Codex connection from before setup",
        }
    }

    pub(super) fn inject_codex_access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "初始化 Codex 配置",
            GuiLocale::EnUs => "Set Up Codex Config",
        }
    }

    pub(super) fn inject_codex_access_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "让 Codex 使用 TianCaiSpaceHub 本地服务。",
            GuiLocale::EnUs => "Connect Codex to the local TianCaiSpaceHub service.",
        }
    }

    pub(super) fn update_codex_access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "更新 Codex 配置",
            GuiLocale::EnUs => "Update Codex Config",
        }
    }

    pub(super) fn injecting_codex_access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "初始化中...",
            GuiLocale::EnUs => "Setting up...",
        }
    }

    pub(super) fn codex_config_up_to_date(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "配置已更新",
            GuiLocale::EnUs => "Config Up to Date",
        }
    }

    pub(super) fn clearing_codex_access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "恢复中...",
            GuiLocale::EnUs => "Restoring...",
        }
    }

    pub(super) fn codex_tab(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "ChatGPT(Codex) 接入",
            GuiLocale::EnUs => "ChatGPT(Codex) Integration",
        }
    }

    pub(super) fn chat_tab(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "聊天工具接入",
            GuiLocale::EnUs => "Chat Integrations",
        }
    }

    pub(super) fn request_logs_tab(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请求日志",
            GuiLocale::EnUs => "Request Logs",
        }
    }

    pub(super) fn enable_request_logging(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启用请求日志",
            GuiLocale::EnUs => "Enable request logging",
        }
    }

    pub(super) fn enable_request_logging_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "开启后记录大模型接入请求摘要指标，便于调试和分析",
            GuiLocale::EnUs => {
                "When enabled, records AI Gateway request summary metrics for debugging and analysis"
            }
        }
    }

    pub(super) fn enable_request_log_details(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "记录详情",
            GuiLocale::EnUs => "Record details",
        }
    }

    pub(super) fn enable_request_log_details_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "开启后额外保存请求、上游请求、上游 SSE 和响应内容；可能占用更多资源"
            }
            GuiLocale::EnUs => {
                "When enabled, also stores request, upstream request, upstream SSE, and response payloads"
            }
        }
    }

    pub(super) fn request_log_limit(self, limit_mb: Option<u32>) -> String {
        let size = |mb: u32| {
            if mb % 1024 == 0 {
                format!("{} GB", mb / 1024)
            } else {
                format!("{mb} MB")
            }
        };
        match (self.locale, limit_mb) {
            (GuiLocale::ZhCn, None) => "自动清理：—".into(),
            (GuiLocale::EnUs, None) => "Auto-clean: —".into(),
            (GuiLocale::ZhCn, Some(0)) => "自动清理：关闭".into(),
            (GuiLocale::EnUs, Some(0)) => "Auto-clean: Off".into(),
            (GuiLocale::ZhCn, Some(mb)) => format!("自动清理：超过 {}", size(mb)),
            (GuiLocale::EnUs, Some(mb)) => format!("Auto-clean: over {}", size(mb)),
        }
    }

    pub(super) fn request_log_limit_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "启动时检查一次，持续运行每 24 小时检查一次。\n超过上限时，从最旧的已结束请求开始删除，清理到上限的约 80%。\n保留进行中的请求和最新一条记录。已删除日志对应的统计也会移除。"
            }
            GuiLocale::EnUs => {
                "Check at startup and every 24 hours while running.\nAbove the limit, remove the oldest finished requests until usage reaches about 80% of the limit.\nKeep ongoing requests and the newest entry. Deleted logs are also removed from statistics."
            }
        }
    }

    pub(super) fn request_log_limit_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("保存日志自动清理设置失败：{err}"),
            GuiLocale::EnUs => format!("Failed to save log auto-clean settings: {err}"),
        }
    }

    pub(super) fn request_logging_disabled_hint(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "当前不记录新请求",
            GuiLocale::EnUs => "Logging is off",
        }
    }

    pub(super) fn request_logs(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请求日志",
            GuiLocale::EnUs => "Request Logs",
        }
    }

    pub(super) fn request_log_open_hint(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "双击查看请求详情",
            GuiLocale::EnUs => "Double-click a request to view details",
        }
    }

    pub(super) fn request_log_clear_old(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理3天之外",
            GuiLocale::EnUs => "Clear Older Than 3 Days",
        }
    }

    pub(super) fn request_log_clear_all(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理所有",
            GuiLocale::EnUs => "Clear All",
        }
    }

    pub(super) fn request_log_clearing(self, frame: usize) -> &'static str {
        match (self.locale, frame % 3) {
            (GuiLocale::ZhCn, 0) => "正在清理.",
            (GuiLocale::ZhCn, 1) => "正在清理..",
            (GuiLocale::ZhCn, _) => "正在清理...",
            (GuiLocale::EnUs, 0) => "Cleaning.",
            (GuiLocale::EnUs, 1) => "Cleaning..",
            (GuiLocale::EnUs, _) => "Cleaning...",
        }
    }

    pub(super) fn request_log_clear_old_confirm_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理请求日志",
            GuiLocale::EnUs => "Clear Request Logs",
        }
    }

    pub(super) fn request_log_clear_old_confirm_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "确定删除3天之前的请求日志吗？此操作不可撤销。",
            GuiLocale::EnUs => {
                "Delete request logs older than 3 days? This action cannot be undone."
            }
        }
    }

    pub(super) fn request_log_clear_all_confirm_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理请求日志",
            GuiLocale::EnUs => "Clear Request Logs",
        }
    }

    pub(super) fn request_log_clear_all_confirm_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "确定删除所有请求日志吗？此操作不可撤销。",
            GuiLocale::EnUs => "Delete all request logs? This action cannot be undone.",
        }
    }

    pub(super) fn request_log_clear_done(self, deleted: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("清理完成，已删除 {deleted} 条请求日志。"),
            GuiLocale::EnUs => format!("Cleanup complete. Deleted {deleted} request logs."),
        }
    }

    pub(super) fn request_log_clear_done_status(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理完成",
            GuiLocale::EnUs => "Cleanup complete",
        }
    }

    pub(super) fn request_log_clear_failed_status(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "清理失败，请重试。",
            GuiLocale::EnUs => "Cleanup failed. Please try again.",
        }
    }

    pub(super) fn request_log_clear_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("清理请求日志失败：{err}"),
            GuiLocale::EnUs => format!("Failed to clear request logs: {err}"),
        }
    }

    pub(super) fn request_log_detail_title(self, id: i64) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("请求日志详情 #{id}"),
            GuiLocale::EnUs => format!("Request Log #{id}"),
        }
    }

    pub(super) fn request_log_detail_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("读取详情失败：{err}"),
            GuiLocale::EnUs => format!("Failed to load detail: {err}"),
        }
    }

    pub(super) fn request_log_detail_codex_request(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 请求",
            GuiLocale::EnUs => "Codex Request",
        }
    }

    pub(super) fn request_log_detail_upstream_request(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游请求",
            GuiLocale::EnUs => "Upstream Request",
        }
    }

    pub(super) fn request_log_detail_upstream_response_headers(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游响应头",
            GuiLocale::EnUs => "Upstream Response Headers",
        }
    }

    pub(super) fn request_log_detail_upstream_sse(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游 SSE",
            GuiLocale::EnUs => "Upstream SSE",
        }
    }

    pub(super) fn request_log_detail_response(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "响应",
            GuiLocale::EnUs => "Response",
        }
    }

    pub(super) fn request_log_detail_error(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "错误",
            GuiLocale::EnUs => "Error",
        }
    }

    pub(super) fn request_log_detail_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "没有记录",
            GuiLocale::EnUs => "No data",
        }
    }

    pub(super) fn request_log_col_id(self) -> &'static str {
        "ID"
    }

    pub(super) fn request_log_col_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "MODEL ID",
            GuiLocale::EnUs => "MODEL ID",
        }
    }

    pub(super) fn request_log_col_stream(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "STREAM",
            GuiLocale::EnUs => "STREAM",
        }
    }

    pub(super) fn request_log_col_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "CHANNEL",
            GuiLocale::EnUs => "CHANNEL",
        }
    }

    pub(super) fn request_log_col_status(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "STATUS",
            GuiLocale::EnUs => "STATUS",
        }
    }

    pub(super) fn request_log_col_tokens(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "TOKENS",
            GuiLocale::EnUs => "TOKENS",
        }
    }

    pub(super) fn request_log_col_request_size(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "REQ SIZE",
            GuiLocale::EnUs => "REQ SIZE",
        }
    }

    pub(super) fn request_log_col_read_cache(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "READ CACHE",
            GuiLocale::EnUs => "READ CACHE",
        }
    }

    pub(super) fn request_log_col_write_cache(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WRITE CACHE",
            GuiLocale::EnUs => "WRITE CACHE",
        }
    }

    pub(super) fn request_log_col_cost(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "COST",
            GuiLocale::EnUs => "COST",
        }
    }

    pub(super) fn request_log_col_latency(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "LATENCY",
            GuiLocale::EnUs => "LATENCY",
        }
    }

    pub(super) fn request_log_col_ttft(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "TTFT",
            GuiLocale::EnUs => "TTFT",
        }
    }

    pub(super) fn request_log_col_created_at(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "CREATED AT",
            GuiLocale::EnUs => "CREATED AT",
        }
    }

    pub(super) fn im_access_hint(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "多个机器人/agent 可以分别管理多个 Codex 会话；暂不支持多个机器人管理同一个会话。例如飞书 1 管理会话 1、飞书 2 管理会话 2、Telegram 1 管理会话 3；并行数量取决于本机能同时承载多少 Codex 任务。"
            }
            GuiLocale::EnUs => {
                "Multiple bots/agents can manage separate Codex sessions. Multiple bots managing the same session is not supported yet. Parallel capacity depends on how many Codex tasks this machine can run."
            }
        }
    }

    pub(super) fn bot_pool(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "聊天工具机器人池",
            GuiLocale::EnUs => "Bot Pool",
        }
    }

    pub(super) fn bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "机器人",
            GuiLocale::EnUs => "Bot",
        }
    }

    pub(super) fn platform(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "平台",
            GuiLocale::EnUs => "Platform",
        }
    }

    pub(super) fn state(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "状态",
            GuiLocale::EnUs => "State",
        }
    }

    pub(super) fn account(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "账号",
            GuiLocale::EnUs => "Account",
        }
    }

    pub(super) fn access(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "接入",
            GuiLocale::EnUs => "Access",
        }
    }

    pub(super) fn delete_selected(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除选中",
            GuiLocale::EnUs => "Delete Selected",
        }
    }

    pub(super) fn delete_im_account_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除当前选中的机器人接入配置",
            GuiLocale::EnUs => "Delete the selected bot integration",
        }
    }

    pub(super) fn add_bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "新增机器人",
            GuiLocale::EnUs => "Add Bot",
        }
    }

    pub(super) fn add_feishu_bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加飞书机器人",
            GuiLocale::EnUs => "Add Feishu Bot",
        }
    }

    pub(super) fn add_feishu_bot_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码接入一个新的飞书机器人",
            GuiLocale::EnUs => "Scan to connect a new Feishu bot",
        }
    }

    pub(super) fn add_telegram_bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加 Telegram 机器人",
            GuiLocale::EnUs => "Add Telegram Bot",
        }
    }

    pub(super) fn add_telegram_bot_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "填写 Telegram Bot Token 并接入",
            GuiLocale::EnUs => "Enter a Telegram Bot Token and connect it",
        }
    }

    pub(super) fn add_wechat_bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加微信机器人",
            GuiLocale::EnUs => "Add WeChat Bot",
        }
    }

    pub(super) fn add_wechat_bot_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "使用微信扫码接入机器人",
            GuiLocale::EnUs => "Scan with WeChat to connect the bot",
        }
    }

    pub(super) fn add_wecom_bot(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加企业微信机器人",
            GuiLocale::EnUs => "Add WeCom Bot",
        }
    }

    pub(super) fn add_wecom_bot_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "使用企业微信扫码快速接入机器人",
            GuiLocale::EnUs => "Scan with WeCom to connect a bot",
        }
    }

    pub(super) fn wechat_context_token_warning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "微信官方链路不成熟，长任务客户端可能主动断开；需要在手机端发送 ! 或者 ? 激活。长任务推荐使用飞书。"
            }
            GuiLocale::EnUs => {
                "WeChat's official link is unstable for long tasks; send ! or ? from the phone to reactivate it. Feishu is recommended for long tasks."
            }
        }
    }

    pub(super) fn new_provider_prompt(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "填写新 provider 名称、Base URL 和 API Key，然后点击启用。",
            GuiLocale::EnUs => "Enter a provider name, Base URL, and API key, then click Enable.",
        }
    }

    pub(super) fn saving_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在保存 provider，请稍候...",
            GuiLocale::EnUs => "Saving provider...",
        }
    }

    pub(super) fn deleting_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在删除 provider，请稍候...",
            GuiLocale::EnUs => "Deleting provider...",
        }
    }

    pub(super) fn enabling_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在启用，请稍候...",
            GuiLocale::EnUs => "Enabling provider...",
        }
    }

    pub(super) fn save_in_progress(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存中...",
            GuiLocale::EnUs => "Saving...",
        }
    }

    pub(super) fn delete_in_progress(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除中...",
            GuiLocale::EnUs => "Deleting...",
        }
    }

    pub(super) fn enable_in_progress(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启用中...",
            GuiLocale::EnUs => "Enabling...",
        }
    }

    pub(super) fn add_in_progress(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加中...",
            GuiLocale::EnUs => "Adding...",
        }
    }

    pub(super) fn starting(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启动中",
            GuiLocale::EnUs => "Starting",
        }
    }

    pub(super) fn waiting_service(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待服务",
            GuiLocale::EnUs => "Waiting",
        }
    }

    pub(super) fn service_reads_status(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "服务启动后读取状态",
            GuiLocale::EnUs => "Status loads after service startup.",
        }
    }

    pub(super) fn startup_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启动失败",
            GuiLocale::EnUs => "Startup Failed",
        }
    }

    pub(super) fn not_running(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未运行",
            GuiLocale::EnUs => "Not Running",
        }
    }

    pub(super) fn local_service_offline_detail(self, mode: LocalConnectionMode) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "{} · GUI 会自动启动本地服务；如果一直未运行，请重启 TianCaiSpaceHub。",
                self.local_connection_label(mode)
            ),
            GuiLocale::EnUs => format!(
                "{} · The GUI starts the local service automatically. Restart TianCaiSpaceHub if it stays offline.",
                self.local_connection_label(mode)
            ),
        }
    }

    pub(super) fn local_service_not_running(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地服务未运行",
            GuiLocale::EnUs => "Local service is not running.",
        }
    }

    pub(super) fn running(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "运行中",
            GuiLocale::EnUs => "Running",
        }
    }

    pub(super) fn local_service_detail(self, bind: &str, mode: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{mode} · 监听 {bind}"),
            GuiLocale::EnUs => format!("{mode} · {bind}"),
        }
    }

    pub(super) fn connected(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已连接",
            GuiLocale::EnUs => "Connected",
        }
    }

    pub(super) fn uninitialized_config(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未初始化配置",
            GuiLocale::EnUs => "Not Initialized",
        }
    }

    pub(super) fn provider_waiting_service(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待本地服务",
            GuiLocale::EnUs => "Waiting for local service",
        }
    }

    pub(super) fn provider_read_after_start(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "启动后读取 ~/.codex/config.toml",
            GuiLocale::EnUs => "Reads ~/.codex/config.toml after startup",
        }
    }

    pub(super) fn not_configured(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未配置",
            GuiLocale::EnUs => "Not configured",
        }
    }

    pub(super) fn provider_create_on_write(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未配置，写入时新建",
            GuiLocale::EnUs => "Not configured; created when written",
        }
    }

    pub(super) fn in_use(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "使用中",
            GuiLocale::EnUs => "Active",
        }
    }

    pub(super) fn key_configured(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已配置",
            GuiLocale::EnUs => "Configured",
        }
    }

    pub(super) fn provider_catalog_after_service(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地服务运行后会读取 ~/.codex/config.toml 里的 provider。",
            GuiLocale::EnUs => {
                "Providers are read from ~/.codex/config.toml after the local service starts."
            }
        }
    }

    pub(super) fn no_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "还没有 provider，填写后点击启用。",
            GuiLocale::EnUs => "No providers yet. Fill the form and click Enable.",
        }
    }

    pub(super) fn current_provider(self, name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("当前 provider: {name}"),
            GuiLocale::EnUs => format!("Current provider: {name}"),
        }
    }

    pub(super) fn saved_providers(self, count: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("已保存 {count} 个 provider，请选择一个使用。"),
            GuiLocale::EnUs => format!("{count} providers saved. Select one to use."),
        }
    }

    pub(super) fn im_waiting_service_row(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地服务启动后读取",
            GuiLocale::EnUs => "Loads after local service starts",
        }
    }

    pub(super) fn reading(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "读取中",
            GuiLocale::EnUs => "Loading",
        }
    }

    pub(super) fn reading_bot_list(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在读取机器人列表",
            GuiLocale::EnUs => "Loading bot list",
        }
    }

    pub(super) fn not_connected(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "未连接",
            GuiLocale::EnUs => "Not Connected",
        }
    }

    pub(super) fn scan_or_token(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请扫码或填写 Bot Token",
            GuiLocale::EnUs => "Scan or enter a Bot Token",
        }
    }

    pub(super) fn paused(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已暂停",
            GuiLocale::EnUs => "Paused",
        }
    }

    pub(super) fn im_connected(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已接入",
            GuiLocale::EnUs => "Connected",
        }
    }

    pub(super) fn error(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "异常",
            GuiLocale::EnUs => "Error",
        }
    }

    pub(super) fn connecting(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "连接中",
            GuiLocale::EnUs => "Connecting",
        }
    }

    pub(super) fn waiting_connection(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待连接",
            GuiLocale::EnUs => "Waiting",
        }
    }

    pub(super) fn bot_saved(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "机器人已保存",
            GuiLocale::EnUs => "Bot saved",
        }
    }

    pub(super) fn name_saved(self, name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{name} 已保存"),
            GuiLocale::EnUs => format!("{name} saved"),
        }
    }

    pub(super) fn waiting_bot_connection(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待机器人连接",
            GuiLocale::EnUs => "Waiting for bot connection",
        }
    }

    pub(super) fn im_empty_detail(self, platform: &str) -> String {
        match (self.locale, platform) {
            (GuiLocale::ZhCn, "feishu") => "扫码添加飞书机器人".to_string(),
            (GuiLocale::ZhCn, "telegram") => "添加 Telegram Bot Token".to_string(),
            (GuiLocale::ZhCn, "wechat") => "扫码添加微信机器人".to_string(),
            (GuiLocale::ZhCn, _) => "添加机器人".to_string(),
            (GuiLocale::EnUs, "feishu") => "Scan to add a Feishu bot".to_string(),
            (GuiLocale::EnUs, "telegram") => "Add a Telegram Bot Token".to_string(),
            (GuiLocale::EnUs, "wechat") => "Scan to add a WeChat bot".to_string(),
            (GuiLocale::EnUs, _) => "Add a bot".to_string(),
        }
    }

    pub(super) fn bot_fallback(self, platform: &str) -> &'static str {
        match (self.locale, platform) {
            (GuiLocale::ZhCn, "feishu") => "飞书机器人",
            (GuiLocale::ZhCn, "telegram") => "Telegram 机器人",
            (GuiLocale::ZhCn, "wechat") => "微信机器人",
            (GuiLocale::ZhCn, _) => "机器人",
            (GuiLocale::EnUs, "feishu") => "Feishu bot",
            (GuiLocale::EnUs, "telegram") => "Telegram bot",
            (GuiLocale::EnUs, "wechat") => "WeChat bot",
            (GuiLocale::EnUs, _) => "Bot",
        }
    }

    pub(super) fn bot_connecting(self, name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{name} 正在连接"),
            GuiLocale::EnUs => format!("{name} connecting"),
        }
    }

    pub(super) fn bot_waiting(self, name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{name} 等待连接"),
            GuiLocale::EnUs => format!("{name} waiting"),
        }
    }

    pub(super) fn bot_error(self, name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{name} 异常"),
            GuiLocale::EnUs => format!("{name} error"),
        }
    }

    pub(super) fn feishu_label(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "飞书",
            GuiLocale::EnUs => "Feishu",
        }
    }

    pub(super) fn wechat_label(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "微信",
            GuiLocale::EnUs => "WeChat",
        }
    }

    pub(super) fn wecom_label(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "企业微信",
            GuiLocale::EnUs => "WeCom",
        }
    }

    pub(super) fn close(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "关闭",
            GuiLocale::EnUs => "Close",
        }
    }

    pub(super) fn cancel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "取消",
            GuiLocale::EnUs => "Cancel",
        }
    }

    pub(super) fn save_and_connect(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存并接入",
            GuiLocale::EnUs => "Save and Connect",
        }
    }

    pub(super) fn select_provider_to_delete(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先选择或填写要删除的 provider。",
            GuiLocale::EnUs => "Select or enter a provider to delete first.",
        }
    }

    pub(super) fn codex_app_config_uninstalled(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn if cfg!(target_os = "linux") => {
                "Codex 原有配置已恢复。请重新打开 Codex CLI 或使用此配置的编辑器。"
            }
            GuiLocale::EnUs if cfg!(target_os = "linux") => {
                "Codex configuration was restored. Restart Codex CLI or your editor to apply it."
            }
            GuiLocale::ZhCn => "Codex 原有配置已恢复。请重启 Codex App 生效。",
            GuiLocale::EnUs => "Codex configuration was restored. Restart Codex App to apply it.",
        }
    }

    pub(super) fn codex_app_config_injected(self) -> &'static str {
        if cfg!(target_os = "linux") {
            return match self.locale {
                GuiLocale::ZhCn => "本地模型配置已更新。请重新打开 Codex CLI 或使用此配置的编辑器。",
                GuiLocale::EnUs => "Local settings updated. Restart Codex CLI or the editor using this configuration.",
            };
        }
        match self.locale {
            GuiLocale::ZhCn => "Codex 本地配置已更新。请完全退出 Codex App 后，从 Hub 增强启动。",
            GuiLocale::EnUs => {
                "Local Codex settings have been updated. Fully quit Codex App, then launch it in enhanced mode from Hub."
            }
        }
    }

    pub(super) fn select_bot_first(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先选择一个机器人。",
            GuiLocale::EnUs => "Select a bot first.",
        }
    }

    pub(super) fn service_starting_wait(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地服务正在启动，请稍后再试。",
            GuiLocale::EnUs => "The local service is starting. Try again shortly.",
        }
    }

    pub(super) fn service_not_ready_retry(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "本地服务还没有启动完成，请稍后再试。如果一直未运行，请重启 TianCaiSpaceHub。"
            }
            GuiLocale::EnUs => {
                "The local service is not ready yet. Try again shortly. Restart TianCaiSpaceHub if it stays offline."
            }
        }
    }

    pub(super) fn about_description(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本地 remote-control backend + 聊天工具桥接。",
            GuiLocale::EnUs => "Local remote-control backend with chat integration bridges.",
        }
    }

    pub(super) fn diagnostics_export_save_dialog_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存连接诊断包",
            GuiLocale::EnUs => "Save Connection Diagnostics",
        }
    }

    pub(super) fn diagnostics_export_zip_wildcard(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "ZIP 压缩包 (*.zip)|*.zip",
            GuiLocale::EnUs => "ZIP archives (*.zip)|*.zip",
        }
    }

    pub(super) fn diagnostics_export_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("导出连接诊断包失败：{err}"),
            GuiLocale::EnUs => format!("Failed to export connection diagnostics: {err}"),
        }
    }

    pub(super) fn update_dialog_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "TianCaiSpaceHub 更新",
            GuiLocale::EnUs => "TianCaiSpaceHub Update",
        }
    }

    pub(super) fn checking_updates_busy(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在检查更新，请稍候。",
            GuiLocale::EnUs => "Checking for updates. Please wait.",
        }
    }

    pub(super) fn update_client_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("创建更新检查客户端失败：{err}"),
            GuiLocale::EnUs => format!("Failed to create the update check client: {err}"),
        }
    }

    pub(super) fn update_sources_failed(
        self,
        platform_manifest_err: &str,
        legacy_manifest_err: &str,
    ) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "暂时无法获取更新信息。请检查网络和 TianCaiSpaceHub 的代理设置，稍后重试或打开发布页面。\n\n详细信息：\n{platform_manifest_err}\n{legacy_manifest_err}"
            ),
            GuiLocale::EnUs => format!(
                "Unable to retrieve update information. Check your network and TianCaiSpaceHub proxy settings, then try again or open the Releases page.\n\nDetails:\n{platform_manifest_err}\n{legacy_manifest_err}"
            ),
        }
    }

    pub(super) fn update_manifest_parse_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法读取正式版更新清单：{err}"),
            GuiLocale::EnUs => format!("Could not read the stable update manifest: {err}"),
        }
    }

    pub(super) fn url_request_timeout(self, url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{url} 请求超时：{err}"),
            GuiLocale::EnUs => format!("{url} timed out: {err}"),
        }
    }

    pub(super) fn url_request_failed(self, url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{url} 请求失败：{err}"),
            GuiLocale::EnUs => format!("{url} request failed: {err}"),
        }
    }

    pub(super) fn url_http_failed(self, url: &str, status: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{url} 返回 HTTP {status}"),
            GuiLocale::EnUs => format!("{url} returned HTTP {status}"),
        }
    }

    pub(super) fn release_missing_version(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "GitHub Release 没有版本号。",
            GuiLocale::EnUs => "The GitHub Release has no version.",
        }
    }

    pub(super) fn already_latest_version(self, current: &str, latest: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!("没有可用更新。\n当前版本：{current}\nGitHub 最新正式版：{latest}")
            }
            GuiLocale::EnUs => format!(
                "No update available.\nCurrent version: {current}\nLatest stable release: {latest}"
            ),
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub(super) fn new_deb_message(self, current: &str, latest: &str, package: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "Hub 有新版本：{current} → {latest}。\n\n适合本机的试用包：\n{package}\n\n请在发布页下载，使用系统安装器升级。"
            ),
            GuiLocale::EnUs => format!(
                "Hub update available: {current} → {latest}.\n\nPreview package for this desktop:\n{package}\n\nDownload it from the release page and use the system installer to upgrade."
            ),
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub(super) fn open_release_page(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "查看发布页",
            GuiLocale::EnUs => "View Release",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub(super) fn missing_deb(self, version: &str, package: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!("发布页 {version} 暂无可核实的本机安装包，请稍后再试。\n{package}")
            }
            GuiLocale::EnUs => format!(
                "No matching package could be verified for release {version}. Try again later.\n{package}"
            ),
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn deb_arch_mismatch(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "无法确认系统、软件包与 Hub 的架构一致。",
            GuiLocale::EnUs => {
                "Could not confirm that the system, package and Hub architectures match."
            }
        }
    }

    pub(super) fn new_version_message(
        self,
        current: &str,
        latest: &str,
        notes: &str,
        windows: bool,
    ) -> String {
        let action = match (self.locale, windows) {
            (GuiLocale::ZhCn, true) => "Hub 会在后台下载并校验更新。你可以继续使用，随时取消。准备好后，点窗口底部的「退出并安装」才会断开远程连接并退出 Hub。",
            (GuiLocale::EnUs, true) => "Keep using Hub while the update downloads and verifies in the background. You can cancel at any time. Choose Quit and Install at the bottom of the window when ready to disconnect remote sessions and exit.",
            (GuiLocale::ZhCn, false) => "Hub 会在后台下载并校验更新。你可以继续使用，随时取消。准备好后，点窗口底部的「打开 DMG」，退出 Hub 再把新版拖到「应用程序」覆盖。",
            (GuiLocale::EnUs, false) => "Keep using Hub while the update downloads and verifies in the background. You can cancel at any time. When ready, choose Open DMG at the bottom of the window, quit Hub and drag the new version into Applications.",
        };
        match self.locale {
            GuiLocale::ZhCn => {
                format!(
                    "发现新版本。\n当前版本：{current}\n最新版本：{latest}\n\n{notes}\n\n{action}"
                )
            }
            GuiLocale::EnUs => {
                format!(
                    "A new version is available.\nCurrent version: {current}\nLatest version: {latest}\n\n{notes}\n\n{action}"
                )
            }
        }
    }

    pub(super) fn update_accept(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "后台下载",
            GuiLocale::EnUs => "Download in Background",
        }
    }

    pub(super) fn update_install(self, windows: bool) -> &'static str {
        match (self.locale, windows) {
            (GuiLocale::ZhCn, true) => "退出并安装",
            (GuiLocale::EnUs, true) => "Quit and Install",
            (GuiLocale::ZhCn, false) => "打开 DMG",
            (GuiLocale::EnUs, false) => "Open DMG",
        }
    }

    pub(super) fn update_later(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "稍后",
            GuiLocale::EnUs => "Later",
        }
    }

    pub(super) fn update_incomplete_package(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "当前平台的正式更新包不完整或信息无法核对。请稍后重试。",
            GuiLocale::EnUs => "The stable installer for this platform is missing or could not be verified. Try again later.",
        }
    }

    pub(super) fn update_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("检查更新失败：{err}"),
            GuiLocale::EnUs => format!("Update check failed: {err}"),
        }
    }

    pub(super) fn release_notes_default(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "本次更新包含体验优化和问题修复。",
            GuiLocale::EnUs => "This update includes usability improvements and bug fixes.",
        }
    }

    pub(super) fn release_notes(self, notes: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("更新说明：\n{notes}"),
            GuiLocale::EnUs => format!("Release notes:\n{notes}"),
        }
    }

    pub(super) fn version_not_comparable(self, version: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("版本号 {version} 无法比较。"),
            GuiLocale::EnUs => format!("Version {version} cannot be compared."),
        }
    }

    pub(super) fn empty_download_url(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "下载地址为空。",
            GuiLocale::EnUs => "The download URL is empty.",
        }
    }

    pub(super) fn update_ready(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "更新已就绪，安装包已通过校验。",
            GuiLocale::EnUs => "Update ready. The installer has been verified.",
        }
    }

    pub(super) fn update_download_preparing(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在后台下载更新，连接服务器中…",
            GuiLocale::EnUs => "Downloading update in background: connecting...",
        }
    }

    pub(super) fn update_download_progress(self, downloaded: &str, total: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("正在后台下载更新  {downloaded} / {total}"),
            GuiLocale::EnUs => format!("Downloading update in background: {downloaded} / {total}"),
        }
    }

    pub(super) fn update_download_progress_unknown(self, downloaded: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("正在下载更新包… 已下载 {downloaded}"),
            GuiLocale::EnUs => format!("Downloading the update... {downloaded} downloaded"),
        }
    }

    pub(super) fn update_download_verifying(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "下载完成，正在校验更新包…",
            GuiLocale::EnUs => "Download complete. Verifying the update...",
        }
    }

    pub(super) fn update_download_cancelled(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已取消更新下载。",
            GuiLocale::EnUs => "The update download was cancelled.",
        }
    }

    pub(super) fn update_download_failed(self, url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("下载更新包失败：{err}\n地址：{url}"),
            GuiLocale::EnUs => format!("Failed to download the update: {err}\nURL: {url}"),
        }
    }

    pub(super) fn update_download_http_failed(self, url: &str, status: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("下载更新包失败：HTTP {status}\n地址：{url}"),
            GuiLocale::EnUs => format!("Failed to download the update: HTTP {status}\nURL: {url}"),
        }
    }

    pub(super) fn update_checksum_mismatch(self, expected: &str, actual: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!("更新包校验失败。\n期望 SHA256：{expected}\n实际 SHA256：{actual}")
            }
            GuiLocale::EnUs => format!(
                "Update checksum verification failed.\nExpected SHA256: {expected}\nActual SHA256: {actual}"
            ),
        }
    }

    pub(super) fn update_size_mismatch(self, expected: u64, actual: u64) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("更新包大小不符：预期 {expected} 字节，已收到 {actual} 字节。"),
            GuiLocale::EnUs => format!("Installer size mismatch: expected {expected} bytes, received {actual}."),
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn update_installer_started(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "更新包已下载。TianCaiSpaceHub 将退出以继续安装。",
            GuiLocale::EnUs => {
                "The update was downloaded. TianCaiSpaceHub will exit to continue installation."
            }
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn update_installer_started(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "更新包已下载并打开。请将 TianCaiSpaceHub 拖到 Applications 覆盖安装，然后重新打开。"
            }
            GuiLocale::EnUs => {
                "The update was downloaded and opened. Drag TianCaiSpaceHub to Applications to replace the old app, then reopen it."
            }
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    pub(super) fn update_installer_started(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "更新包已下载并打开，请按系统提示完成安装。",
            GuiLocale::EnUs => {
                "The update was downloaded and opened. Follow the system prompts to finish installation."
            }
        }
    }

    pub(super) fn update_installer_launch_failed(self, url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("启动更新安装器失败：{err}\n下载地址：{url}"),
            GuiLocale::EnUs => {
                format!("Failed to start the update installer: {err}\nDownload URL: {url}")
            }
        }
    }

    pub(super) fn open_browser_failed(self, err: &str, url: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法打开浏览器：{err}\n下载地址：{url}"),
            GuiLocale::EnUs => format!("Failed to open the browser: {err}\nDownload URL: {url}"),
        }
    }

    pub(super) fn confirm_uninstall_codex_app_message(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "移除后，Codex 会恢复默认连接。本工具会保留 Codex 后续产生的其它设置，并尽量恢复原来的登录状态。确认继续？"
            }
            GuiLocale::EnUs => {
                "After removal, Codex will use its default connection again. Other settings added later are kept, and the previous sign-in state is restored when available. Continue?"
            }
        }
    }

    pub(super) fn confirm_uninstall_codex_app_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "恢复 Codex 原有配置",
            GuiLocale::EnUs => "Restore Codex Config",
        }
    }

    pub(super) fn confirm_delete_provider_message(self, provider_name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!(
                    "删除 provider `{provider_name}`？如果它正在使用中，也会取消当前 provider 设置。"
                )
            }
            GuiLocale::EnUs => {
                format!(
                    "Delete provider `{provider_name}`? If it is active, the current provider setting will also be cleared."
                )
            }
        }
    }

    pub(super) fn confirm_delete_provider_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除 Provider",
            GuiLocale::EnUs => "Delete Provider",
        }
    }

    pub(super) fn confirm_delete_im_account_message(self, account_name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("删除机器人 `{account_name}`？相关会话绑定也会一起清理。"),
            GuiLocale::EnUs => {
                format!(
                    "Delete bot `{account_name}`? Related conversation bindings will also be cleared."
                )
            }
        }
    }

    pub(super) fn confirm_delete_im_account_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除机器人接入",
            GuiLocale::EnUs => "Delete Bot Integration",
        }
    }

    pub(super) fn telegram_saved(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Telegram 已保存并接入。",
            GuiLocale::EnUs => "Telegram has been saved and connected.",
        }
    }

    pub(super) fn im_account_deleted(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "机器人接入已删除。",
            GuiLocale::EnUs => "Bot integration deleted.",
        }
    }

    pub(super) fn provider_verify_selected_failed(self, active: &str, expected: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "配置接口已返回成功，但当前 provider 仍是 {active}，期望是 {expected}。请刷新后再试一次。"
            ),
            GuiLocale::EnUs => format!(
                "The configure API returned success, but the current provider is still {active}; expected {expected}. Refresh and try again."
            ),
        }
    }

    pub(super) fn provider_name_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Provider 名称不能为空。",
            GuiLocale::EnUs => "Provider name cannot be empty.",
        }
    }

    pub(super) fn provider_verify_saved_failed(self, provider_name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "保存接口已返回成功，但 provider {provider_name} 没有出现在配置列表里。请刷新后再试一次。"
            ),
            GuiLocale::EnUs => format!(
                "The save API returned success, but provider {provider_name} is not in the configured provider list. Refresh and try again."
            ),
        }
    }

    pub(super) fn provider_verify_websocket_failed(
        self,
        provider_name: &str,
        actual: &str,
        expected: bool,
    ) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "WebSocket 写入接口已返回成功，但 provider {provider_name} 的 supports_websockets 仍是 {actual}，期望是 {expected}。请刷新后再试一次。"
            ),
            GuiLocale::EnUs => format!(
                "The WebSocket API returned success, but provider {provider_name} still has supports_websockets={actual}; expected {expected}. Refresh and try again."
            ),
        }
    }

    pub(super) fn not_found(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "<未找到>",
            GuiLocale::EnUs => "<not found>",
        }
    }

    pub(super) fn unset(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "<未设置>",
            GuiLocale::EnUs => "<unset>",
        }
    }

    pub(super) fn provider_verify_deleted_failed(self, provider_name: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!(
                "删除接口已返回成功，但 provider {provider_name} 仍在配置列表里。请刷新后再试一次。"
            ),
            GuiLocale::EnUs => format!(
                "The delete API returned success, but provider {provider_name} is still in the configured provider list. Refresh and try again."
            ),
        }
    }

    pub(super) fn provider_saved_info(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Provider 已保存。需要使用它时再点击启用。",
            GuiLocale::EnUs => "Provider saved. Click Enable when you want to use it.",
        }
    }

    pub(super) fn provider_deleted_info(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Provider 已删除。",
            GuiLocale::EnUs => "Provider deleted.",
        }
    }

    pub(super) fn provider_enabled_info(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "已启用。请重启 Codex App，然后在 App 里打开 remote-control；VS Code 插件也可以接入。"
            }
            GuiLocale::EnUs => {
                "Enabled. Restart Codex App, then open remote-control in the App. The VS Code extension can also connect."
            }
        }
    }

    pub(super) fn telegram_dialog_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "添加 Telegram 机器人",
            GuiLocale::EnUs => "Add Telegram Bot",
        }
    }

    pub(super) fn telegram_token_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "填写 BotFather 提供的 Bot Token",
            GuiLocale::EnUs => "Enter the Bot Token from BotFather",
        }
    }

    pub(super) fn telegram_private_hint(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "仅支持与机器人私聊；群聊暂不接入。",
            GuiLocale::EnUs => {
                "Only private bot chats are supported. Group chats are not connected yet."
            }
        }
    }

    pub(super) fn telegram_token_required(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请输入 Telegram Bot Token。",
            GuiLocale::EnUs => "Enter a Telegram Bot Token.",
        }
    }

    pub(super) fn feishu_onboard_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码使用新机器人",
            GuiLocale::EnUs => "Scan to Use a New Bot",
        }
    }

    pub(super) fn scan_feishu(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请使用飞书扫码",
            GuiLocale::EnUs => "Scan with Feishu",
        }
    }

    pub(super) fn qr_open_browser_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "二维码生成失败，请使用浏览器打开链接。",
            GuiLocale::EnUs => "QR code generation failed. Open the link in a browser.",
        }
    }

    pub(super) fn feishu_fallback_link(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码失败？打开飞书确认链接",
            GuiLocale::EnUs => "Scan failed? Open the Feishu confirmation link",
        }
    }

    pub(super) fn scan_done_auto_close(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码完成后会自动关闭。",
            GuiLocale::EnUs => "This will close automatically after scanning.",
        }
    }

    pub(super) fn onboard_failed_retry(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "接入失败，请关闭后重试。",
            GuiLocale::EnUs => "Connection failed. Close this dialog and try again.",
        }
    }

    pub(super) fn wechat_onboard_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码连接微信",
            GuiLocale::EnUs => "Scan to Connect WeChat",
        }
    }

    pub(super) fn wecom_onboard_title(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "扫码连接企业微信",
            GuiLocale::EnUs => "Scan to Connect WeCom",
        }
    }

    pub(super) fn scan_wecom(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请使用企业微信扫码并确认",
            GuiLocale::EnUs => "Scan and confirm with WeCom",
        }
    }

    pub(super) fn wecom_expire_notice(self, seconds: u64) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("扫码确认后会自动关闭。二维码约 {seconds} 秒后过期。"),
            GuiLocale::EnUs => format!(
                "This will close automatically after confirmation. The QR code expires in about {seconds} seconds."
            ),
        }
    }

    pub(super) fn wecom_wait(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待企业微信扫码。",
            GuiLocale::EnUs => "Waiting for WeCom scan.",
        }
    }

    pub(super) fn wecom_scanned(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已扫码，请在企业微信中确认。",
            GuiLocale::EnUs => "Scanned. Confirm in WeCom.",
        }
    }

    pub(super) fn scan_wechat(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请使用微信扫码",
            GuiLocale::EnUs => "Scan with WeChat",
        }
    }

    pub(super) fn qr_retry_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "二维码生成失败，请关闭后重试。",
            GuiLocale::EnUs => "QR code generation failed. Close this dialog and try again.",
        }
    }

    pub(super) fn verify_code(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "验证码",
            GuiLocale::EnUs => "Verification Code",
        }
    }

    pub(super) fn wechat_expire_notice(self, seconds: u64) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("扫码完成后会自动关闭。二维码约 {seconds} 秒后过期。"),
            GuiLocale::EnUs => {
                format!(
                    "This will close automatically after scanning. The QR code expires in about {seconds} seconds."
                )
            }
        }
    }

    pub(super) fn wechat_need_verify(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "微信需要验证码，请输入后等待自动确认。",
            GuiLocale::EnUs => {
                "WeChat requires a verification code. Enter it and wait for confirmation."
            }
        }
    }

    pub(super) fn wechat_qr_expired(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "二维码已过期，请关闭后重新扫码。",
            GuiLocale::EnUs => "The QR code expired. Close this dialog and scan again.",
        }
    }

    pub(super) fn wechat_verify_blocked(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "验证码被限制，请稍后重试。",
            GuiLocale::EnUs => "Verification codes are temporarily restricted. Try again later.",
        }
    }

    pub(super) fn onboard_pending_error(self, error: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("接入暂未完成：{error}"),
            GuiLocale::EnUs => format!("Connection is not complete yet: {error}"),
        }
    }

    pub(super) fn wechat_wait(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "等待微信扫码。",
            GuiLocale::EnUs => "Waiting for WeChat scan.",
        }
    }

    pub(super) fn wechat_scanned(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已扫码，请在微信里确认。",
            GuiLocale::EnUs => "Scanned. Confirm in WeChat.",
        }
    }

    pub(super) fn wechat_redirect(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已扫码，正在切换微信登录入口。",
            GuiLocale::EnUs => "Scanned. Switching WeChat login entry.",
        }
    }

    pub(super) fn wechat_confirmed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "已确认，正在保存配置。",
            GuiLocale::EnUs => "Confirmed. Saving settings.",
        }
    }

    pub(super) fn wechat_bound(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "该微信已完成绑定。",
            GuiLocale::EnUs => "This WeChat account is already connected.",
        }
    }

    pub(super) fn current_status(self, status: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("当前状态：{status}"),
            GuiLocale::EnUs => format!("Current status: {status}"),
        }
    }

    pub(super) fn api_response_parse_failed(self, path: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("{path} 返回数据无法解析：{err}"),
            GuiLocale::EnUs => format!("Failed to parse the response from {path}: {err}"),
        }
    }

    pub(super) fn api_timeout(self, base_url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("本地服务 {base_url} 响应超时：{err}"),
            GuiLocale::EnUs => format!("Local service {base_url} timed out: {err}"),
        }
    }

    pub(super) fn api_connect_failed(self, base_url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法连接本地服务 {base_url}：{err}"),
            GuiLocale::EnUs => format!("Failed to connect to local service {base_url}: {err}"),
        }
    }

    pub(super) fn api_request_failed(self, base_url: &str, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("本地服务 {base_url} 请求失败：{err}"),
            GuiLocale::EnUs => format!("Local service {base_url} request failed: {err}"),
        }
    }

    pub(super) fn daemon_exited(self, status: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("本地服务启动后退出：{status}"),
            GuiLocale::EnUs => format!("The local service exited after startup: {status}"),
        }
    }

    pub(super) fn daemon_start_timeout(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "本地服务已启动，但 10 秒内没有响应。请检查 logs/codexhub-chain.log。"
            }
            GuiLocale::EnUs => {
                "The local service started, but did not respond within 10 seconds. Check logs/codexhub-chain.log."
            }
        }
    }

    pub(super) fn daemon_watchdog_timeout(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "本地服务启动超过 30 秒仍未完成。请检查旧进程占用或 logs/codexhub-chain.log。"
            }
            GuiLocale::EnUs => {
                "The local service has not finished starting after 30 seconds. Check for an old process or logs/codexhub-chain.log."
            }
        }
    }

    pub(super) fn daemon_spawn_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法启动本地服务：{err}"),
            GuiLocale::EnUs => format!("Failed to start the local service: {err}"),
        }
    }

    pub(super) fn daemon_port_unknown(self, base_url: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法识别本地服务地址的端口：{base_url}"),
            GuiLocale::EnUs => format!("Could not determine the local service port: {base_url}"),
        }
    }

    pub(super) fn daemon_port_conflict(self, port: u16, owner: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!(
                    "端口 {port} 被非 TianCaiSpaceHub 进程占用，已停止自动启动以避免误杀：{owner}"
                )
            }
            GuiLocale::EnUs => format!(
                "Port {port} is owned by a non-TianCaiSpaceHub process. Automatic startup was stopped to avoid terminating it: {owner}"
            ),
        }
    }

    pub(super) fn daemon_stop_failed(self, port: u16, pids: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!("无法停止占用端口 {port} 的旧 TianCaiSpaceHub 进程（PID：{pids}）")
            }
            GuiLocale::EnUs => {
                format!(
                    "Failed to stop the old TianCaiSpaceHub process on port {port} (PID: {pids})"
                )
            }
        }
    }

    pub(super) fn daemon_current_exe_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("无法定位当前程序：{err}"),
            GuiLocale::EnUs => format!("Failed to locate the current executable: {err}"),
        }
    }

    // --- AI Gateway Tab ---

    pub(super) fn workbuddy_tab(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 接入",
            GuiLocale::EnUs => "WorkBuddy",
        }
    }

    pub(super) fn workbuddy_connection(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 连接",
            GuiLocale::EnUs => "WorkBuddy Connection",
        }
    }

    pub(super) fn workbuddy_connection_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "保存后会写入 WorkBuddy 的单模型配置，并同步更新 TianCaiSpaceHub 上游路由。本机地址、WorkBuddy Key、上游连接信息、模型和缓存键会自动管理；WorkBuddy 通过本机地址调用 Chat Completions。"
            }
            GuiLocale::EnUs => {
                "Save writes one WorkBuddy model and updates the dedicated route. The local URL, WorkBuddy key, upstream connection, model, and cache key are managed automatically; WorkBuddy calls the local Chat Completions endpoint without replacing Codex providers."
            }
        }
    }

    pub(super) fn workbuddy_provider(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "\u{4e0a}\u{6e38}\u{63d0}\u{4f9b}\u{5546}\u{ff08}\u{6765}\u{81ea} AI Gateway\u{ff09}"
            }
            GuiLocale::EnUs => "Upstream Provider (from AI Gateway)",
        }
    }

    pub(super) fn workbuddy_provider_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "\u{4ece}\u{201c}\u{5927}\u{6a21}\u{578b}\u{63a5}\u{5165}\u{201d}\u{4e2d}\u{9009}\u{62e9}\u{5df2}\u{4fdd}\u{5b58}\u{7684} provider\u{ff1b}\u{9009}\u{62e9}\u{540e}\u{4f1a}\u{81ea}\u{52a8}\u{5e26}\u{51fa} URL\u{3001}Key\u{3001}\u{534f}\u{8bae}\u{548c}\u{6a21}\u{578b}\u{3002}"
            }
            GuiLocale::EnUs => {
                "Select a saved AI Gateway provider to fill its URL, key, protocol, and model list automatically."
            }
        }
    }

    pub(super) fn workbuddy_local_url(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 地址",
            GuiLocale::EnUs => "WorkBuddy URL",
        }
    }

    pub(super) fn workbuddy_local_url_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "WorkBuddy 调用 TianCaiSpaceHub 的本机地址，由 Hub 默认监听配置自动生成，不需要手工修改。"
            }
            GuiLocale::EnUs => {
                "The local TianCaiSpaceHub endpoint used by WorkBuddy. It is generated from the Hub defaults and is not editable."
            }
        }
    }

    pub(super) fn workbuddy_local_api_key(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy Key",
            GuiLocale::EnUs => "WorkBuddy Key",
        }
    }

    pub(super) fn workbuddy_local_api_key_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "WorkBuddy 发送给本机 Hub 的客户端字段，使用默认值即可；它不是上游 API Key。当前本机端点不校验此字段。"
            }
            GuiLocale::EnUs => {
                "The client field WorkBuddy sends to the local Hub. The default is sufficient; it is not the upstream API key. The local endpoint does not currently validate it."
            }
        }
    }

    pub(super) fn workbuddy_upstream_url(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游 Base URL",
            GuiLocale::EnUs => "Upstream Base URL",
        }
    }

    pub(super) fn workbuddy_upstream_url_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "来自所选 AI Gateway provider 的 Base URL，随 provider 自动同步。",
            GuiLocale::EnUs => {
                "The Base URL from the selected AI Gateway provider. It follows the provider automatically."
            }
        }
    }

    pub(super) fn workbuddy_upstream_api_key(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游 API Key",
            GuiLocale::EnUs => "Upstream API Key",
        }
    }

    pub(super) fn workbuddy_upstream_api_key_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "来自所选 AI Gateway provider 的 API Key，仅由 Hub 转发给上游，不需要在此手工填写。"
            }
            GuiLocale::EnUs => {
                "The API key from the selected AI Gateway provider. The Hub forwards it upstream; do not enter it manually here."
            }
        }
    }

    pub(super) fn workbuddy_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "模型",
            GuiLocale::EnUs => "Model",
        }
    }

    pub(super) fn workbuddy_model_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "只能选择当前 provider 已配置的模型或模型别名。",
            GuiLocale::EnUs => "Choose a model or alias configured by the selected provider.",
        }
    }

    pub(super) fn workbuddy_protocol(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游协议",
            GuiLocale::EnUs => "Upstream Protocol",
        }
    }

    pub(super) fn workbuddy_reasoning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "思考强度与缓存",
            GuiLocale::EnUs => "Reasoning and Cache",
        }
    }

    pub(super) fn workbuddy_default_effort(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "默认思考强度",
            GuiLocale::EnUs => "Default Effort",
        }
    }

    pub(super) fn workbuddy_supported_efforts(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "支持的思考强度",
            GuiLocale::EnUs => "Supported Efforts",
        }
    }

    pub(super) fn workbuddy_cache_key(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "固定缓存键（按供应商）",
            GuiLocale::EnUs => "Stable Cache Key (per provider)",
        }
    }

    pub(super) fn workbuddy_efforts_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "随模型和协议自动更新。Claude 统一提供 low、medium、high、xhigh、max 五档；默认强度不适用于新模型时回退为 high。"
            }
            GuiLocale::EnUs => {
                "Follows the model and protocol. Claude offers low, medium, high, xhigh, max. An unsupported default falls back to high."
            }
        }
    }

    pub(super) fn workbuddy_cache_key_not_needed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "不需要（使用原生缓存）",
            GuiLocale::EnUs => "Not required (native caching)",
        }
    }

    pub(super) fn workbuddy_anthropic_cache_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "Anthropic 协议无需固定缓存键，Hub 自动添加 cache_control 缓存标记。请求有无缓存键均可；实际命中由上游和重复前缀决定。"
            }
            GuiLocale::EnUs => {
                "Anthropic needs no cache key. Hub adds native cache_control markers with or without a request key. Cache hits depend on the upstream and repeated prefix."
            }
        }
    }

    pub(super) fn workbuddy_cache_key_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "由所选 provider 自动生成 workbuddy:<provider>。请求未携带有效缓存键时自动补充；键不保证缓存命中，实际命中由上游和重复前缀决定。"
            }
            GuiLocale::EnUs => {
                "Generated as workbuddy:<provider> when the request has no valid key. A key does not guarantee a cache hit; hits depend on the upstream and repeated prefix."
            }
        }
    }

    pub(super) fn workbuddy_reload(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "重新读取",
            GuiLocale::EnUs => "Refresh providers and WorkBuddy config",
        }
    }

    pub(super) fn workbuddy_save(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存 WorkBuddy 配置",
            GuiLocale::EnUs => "Save WorkBuddy Config",
        }
    }

    pub(super) fn workbuddy_restore(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "还原备份",
            GuiLocale::EnUs => "Restore Backup",
        }
    }

    pub(super) fn workbuddy_restoring(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在还原 WorkBuddy 备份...",
            GuiLocale::EnUs => "Restoring WorkBuddy backup...",
        }
    }

    pub(super) fn workbuddy_restored(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 备份已还原",
            GuiLocale::EnUs => "WorkBuddy backup restored",
        }
    }

    pub(super) fn workbuddy_restore_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 备份还原失败",
            GuiLocale::EnUs => "Failed to restore WorkBuddy backup",
        }
    }

    pub(super) fn workbuddy_saving(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "正在保存...",
            GuiLocale::EnUs => "Saving...",
        }
    }

    pub(super) fn workbuddy_saved(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 配置已保存",
            GuiLocale::EnUs => "WorkBuddy configuration saved",
        }
    }

    pub(super) fn workbuddy_save_failed(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 配置保存失败",
            GuiLocale::EnUs => "Failed to save WorkBuddy configuration",
        }
    }

    pub(super) fn workbuddy_config_path(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "配置文件",
            GuiLocale::EnUs => "Config file",
        }
    }

    pub(super) fn ai_gateway_tab(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型接入",
            GuiLocale::EnUs => "AI Gateway",
        }
    }

    pub(super) fn ai_gateway_management(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商管理",
            GuiLocale::EnUs => "AI Gateway Management",
        }
    }

    pub(super) fn ai_gw_channel_list(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商列表",
            GuiLocale::EnUs => "Channels",
        }
    }

    pub(super) fn ai_gw_channel_editor(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "新增 / 编辑大模型厂商",
            GuiLocale::EnUs => "Add / Edit Channel",
        }
    }

    pub(super) fn ai_gw_channel_editor_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "选择 OpenAI、Grok、DeepSeek Responses、MiniMax、智谱 Anthropic、Anthropic 或其它兼容厂商，并填写大模型厂商接入信息。"
            }
            GuiLocale::EnUs => {
                "Choose OpenAI, Grok, DeepSeek Responses, MiniMax, Z.AI Anthropic, Anthropic, or another compatible provider and fill in the channel connection details."
            }
        }
    }

    pub(super) fn ai_gw_channel_settings(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商配置",
            GuiLocale::EnUs => "Channel Settings",
        }
    }

    pub(super) fn ai_gw_add_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "新增大模型厂商",
            GuiLocale::EnUs => "Add Channel",
        }
    }

    pub(super) fn ai_gw_edit_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "修改大模型厂商",
            GuiLocale::EnUs => "Edit Channel",
        }
    }

    pub(super) fn ai_gw_delete_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除大模型厂商",
            GuiLocale::EnUs => "Delete Channel",
        }
    }

    pub(super) fn ai_gw_save_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "保存大模型厂商",
            GuiLocale::EnUs => "Save Channel",
        }
    }

    pub(super) fn ai_gw_create_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "创建大模型厂商",
            GuiLocale::EnUs => "Create Channel",
        }
    }

    pub(super) fn ai_gw_col_name(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "名称",
            GuiLocale::EnUs => "Name",
        }
    }

    pub(super) fn ai_gw_col_type(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "类型",
            GuiLocale::EnUs => "Type",
        }
    }

    pub(super) fn ai_gw_col_scope(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "适用接入点",
            GuiLocale::EnUs => "Client scope",
        }
    }

    pub(super) fn ai_gw_scope_workbuddy(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "WorkBuddy 专用",
            GuiLocale::EnUs => "WorkBuddy only",
        }
    }

    pub(super) fn ai_gw_scope_gmclaw(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "天工 Work 专用",
            GuiLocale::EnUs => "TianGong Work only",
        }
    }

    pub(super) fn ai_gw_scope_codex(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex / 可选为来源渠道",
            GuiLocale::EnUs => "Codex / available as a source",
        }
    }

    pub(super) fn ai_gw_scope_workbuddy_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "适用接入点：WorkBuddy 专用。仅对应的 WorkBuddy 模型条目使用此渠道，Codex 和天工 Work 不会路由到这里。专用名称已锁定；条目身份请在 WorkBuddy 接入页管理。"
            }
            GuiLocale::EnUs => {
                "Client scope: WorkBuddy only. Used by its matching WorkBuddy model entry; Codex and TianGong Work do not route here. The dedicated name is locked; manage entry identities on the WorkBuddy tab."
            }
        }
    }

    pub(super) fn ai_gw_scope_gmclaw_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "适用接入点：天工 Work 专用。仅对应的天工 Work 模型条目使用此渠道，Codex 和 WorkBuddy 不会路由到这里。专用名称已锁定；条目身份请在天工 Work 接入页管理。"
            }
            GuiLocale::EnUs => {
                "Client scope: TianGong Work only. Used by its matching TianGong Work model entry; Codex and WorkBuddy do not route here. The dedicated name is locked; manage entry identities on the TianGong Work tab."
            }
        }
    }

    pub(super) fn ai_gw_scope_codex_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "适用接入点：Codex。也可在 WorkBuddy / 天工 Work 接入页选为来源渠道，生成对应的专用渠道后使用。"
            }
            GuiLocale::EnUs => {
                "Client scope: Codex. You may also select it as a source on the WorkBuddy or TianGong Work tab to create a dedicated channel for that client."
            }
        }
    }

    pub(super) fn ai_gw_reserved_provider_name(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "workbuddy、workbuddy:、gmclaw 和 gmclaw: 是专用渠道保留名称或前缀，请在对应接入页创建模型条目。"
            }
            GuiLocale::EnUs => {
                "workbuddy, workbuddy:, gmclaw and gmclaw: are reserved names or prefixes. Create model entries on the corresponding client tab."
            }
        }
    }

    pub(super) fn ai_gw_provider_service(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "服务商",
            GuiLocale::EnUs => "Provider",
        }
    }

    pub(super) fn ai_gw_service_openai(self) -> &'static str {
        "OpenAI Responses"
    }

    pub(super) fn ai_gw_service_grok(self) -> &'static str {
        "Grok"
    }

    pub(super) fn ai_gw_service_deepseek(self) -> &'static str {
        "OpenAI Chat Completions"
    }

    pub(super) fn ai_gw_service_minimax(self) -> &'static str {
        "MiniMax"
    }

    pub(super) fn ai_gw_minimax_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "官方 OpenAI 兼容接口：国内 https://api.minimax.cn/v1，国际 https://api.minimax.io/v1。普通 API 用按量 Key；Coding Plan / M Plan 用订阅 Key，使用同一协议地址，由所填 Key 决定计费。两类 Key 不能混用。已预填 MiniMax-M3.1-Flash 与 MiniMax-M3，可获取模型或编辑；套餐可用模型以官方实际返回为准。M3.1-Flash 不支持关闭推理。"
            }
            GuiLocale::EnUs => {
                "Official OpenAI-compatible API: China https://api.minimax.cn/v1; international https://api.minimax.io/v1. Standard API usage needs a pay-as-you-go key; Coding Plan / M Plan needs a subscription key. Both use the same protocol endpoint; the key determines billing and the keys are not interchangeable. MiniMax-M3.1-Flash and MiniMax-M3 are prefilled and editable; plan availability follows the official service. M3.1-Flash requires reasoning."
            }
        }
    }

    pub(super) fn ai_gw_chat_disable_reasoning(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Chat Completions：关闭推理",
            GuiLocale::EnUs => "Chat Completions: disable reasoning",
        }
    }

    pub(super) fn ai_gw_chat_disable_reasoning_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "仅对当前 Chat Completions 渠道生效：强制 reasoning_effort=none，保留工具调用。默认不勾选。"
            }
            GuiLocale::EnUs => {
                "Only affects this Chat Completions channel: force reasoning_effort=none while keeping tools. Off by default."
            }
        }
    }

    pub(super) fn ai_gw_service_zai_anthropic(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "智谱 Anthropic",
            GuiLocale::EnUs => "Z.AI Anthropic",
        }
    }

    pub(super) fn ai_gw_zai_access_mode(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "服务类型",
            GuiLocale::EnUs => "Service type",
        }
    }

    pub(super) fn ai_gw_zai_api(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "智谱 API",
            GuiLocale::EnUs => "Z.AI API",
        }
    }

    pub(super) fn ai_gw_zai_coding_plan(self) -> &'static str {
        "GLM Coding Plan"
    }

    pub(super) fn ai_gw_zai_access_mode_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "两种模式都使用 Anthropic 接口；这里决定额度类型和模型目录。",
            GuiLocale::EnUs => {
                "Both modes use the Anthropic endpoint; this selects the quota type and model catalog."
            }
        }
    }

    pub(super) fn ai_gw_service_deepseek_responses(self) -> &'static str {
        "DeepSeek Responses"
    }

    pub(super) fn ai_gw_service_kimi(self) -> &'static str {
        "Kimi"
    }

    pub(super) fn ai_gw_service_anthropic(self) -> &'static str {
        "Anthropic"
    }

    pub(super) fn ai_gw_col_base_url(self) -> &'static str {
        "Base URL"
    }

    pub(super) fn ai_gw_models_url(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "模型列表接口（可选）",
            GuiLocale::EnUs => "Models URL (optional)",
        }
    }

    pub(super) fn ai_gw_models_url_help(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => {
                "留空会根据上面选择的服务类型获取对应模型目录，并自动携带 API Key。智谱对话仍使用 Anthropic 接口。"
            }
            GuiLocale::EnUs => {
                "Leave blank to use the catalog for the selected service type with the API key. Z.AI conversations still use the Anthropic endpoint."
            }
        }
    }

    pub(super) fn ai_gw_col_api_key(self) -> &'static str {
        "API Key"
    }

    pub(super) fn ai_gw_api_key_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请先填写 API Key，再获取模型列表。",
            GuiLocale::EnUs => "Enter the API key before fetching the model list.",
        }
    }

    pub(super) fn ai_gw_weight(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "权重",
            GuiLocale::EnUs => "Weight",
        }
    }

    pub(super) fn ai_gw_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "模型列表",
            GuiLocale::EnUs => "Models",
        }
    }

    pub(super) fn ai_gw_upstream_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "上游模型",
            GuiLocale::EnUs => "Upstream Model",
        }
    }

    pub(super) fn ai_gw_codex_model_aliases(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "Codex 映射模型",
            GuiLocale::EnUs => "Codex Model Aliases",
        }
    }

    pub(super) fn ai_gw_fetch_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "获取远端模型列表",
            GuiLocale::EnUs => "Fetch Remote List",
        }
    }

    pub(super) fn ai_gw_fetching_models(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "获取中...",
            GuiLocale::EnUs => "Fetching...",
        }
    }

    pub(super) fn ai_gw_add_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "手工添加",
            GuiLocale::EnUs => "Add Manually",
        }
    }

    pub(super) fn ai_gw_delete_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除选中",
            GuiLocale::EnUs => "Delete Selected",
        }
    }

    pub(super) fn ai_gw_edit_model_aliases(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "编辑模型映射",
            GuiLocale::EnUs => "Edit Model Aliases",
        }
    }

    pub(super) fn ai_gw_model_id_prompt(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请输入模型 ID。多个模型可以用逗号或换行分隔。",
            GuiLocale::EnUs => "Enter model ID. Use commas or new lines for multiple models.",
        }
    }

    pub(super) fn ai_gw_model_id_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请输入模型 ID。",
            GuiLocale::EnUs => "Please enter a model ID.",
        }
    }

    pub(super) fn ai_gw_model_alias_prompt(self, upstream_model: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!(
                    "上游模型：{upstream_model}\n请输入 Codex 侧模型 ID，多个用逗号或换行分隔。留空会清除映射。"
                )
            }
            GuiLocale::EnUs => {
                format!(
                    "Upstream model: {upstream_model}\nEnter Codex-side model IDs. Use commas or new lines for multiple aliases. Leave empty to clear aliases."
                )
            }
        }
    }

    pub(super) fn ai_gw_select_model(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请选择一个模型。",
            GuiLocale::EnUs => "Please select a model.",
        }
    }

    pub(super) fn ai_gw_base_url_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请输入 Base URL。",
            GuiLocale::EnUs => "Please enter Base URL.",
        }
    }

    pub(super) fn ai_gw_models_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "远端没有返回可用模型。",
            GuiLocale::EnUs => "The remote endpoint returned no models.",
        }
    }

    pub(super) fn ai_gw_models_fetched(self, count: usize) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("已获取 {count} 个模型。"),
            GuiLocale::EnUs => format!("Fetched {count} models."),
        }
    }

    pub(super) fn ai_gw_models_fetch_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => {
                format!(
                    "获取模型列表失败：{err}\n如果自动查找失败，请手动填写完整的模型列表接口，例如 https://api.example.com/v1/models。"
                )
            }
            GuiLocale::EnUs => {
                format!(
                    "Failed to fetch model list: {err}\nIf automatic discovery fails, enter the full models URL, for example https://api.example.com/v1/models."
                )
            }
        }
    }

    pub(super) fn ai_gw_api_format(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "API 格式",
            GuiLocale::EnUs => "API Format",
        }
    }

    pub(super) fn ai_gw_api_protocol(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "API 协议",
            GuiLocale::EnUs => "API Protocol",
        }
    }

    pub(super) fn ai_gw_provider_type(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "类型",
            GuiLocale::EnUs => "Type",
        }
    }

    pub(super) fn provider_type_openai_responses(self) -> &'static str {
        "OpenAI Responses"
    }

    pub(super) fn provider_type_deepseek_responses(self) -> &'static str {
        "DeepSeek Responses"
    }

    pub(super) fn provider_type_kimi_responses(self) -> &'static str {
        "Kimi Responses"
    }

    pub(super) fn provider_type_grok_responses(self) -> &'static str {
        "Grok Responses"
    }

    pub(super) fn provider_type_chat_completions(self) -> &'static str {
        "Chat Completions"
    }

    pub(super) fn provider_type_anthropic_messages(self) -> &'static str {
        "Anthropic Messages"
    }

    pub(super) fn provider_type_glm_anthropic_messages(self) -> &'static str {
        "Z.AI Anthropic Messages"
    }

    pub(super) fn ai_gw_saved(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商已保存。",
            GuiLocale::EnUs => "AI Gateway channel saved.",
        }
    }

    pub(super) fn ai_gw_deleted(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商已删除。",
            GuiLocale::EnUs => "AI Gateway channel deleted.",
        }
    }

    pub(super) fn ai_gw_save_failed(self, err: &str) -> String {
        match self.locale {
            GuiLocale::ZhCn => format!("保存大模型厂商配置失败：{err}"),
            GuiLocale::EnUs => format!("Failed to save AI Gateway config: {err}"),
        }
    }

    pub(super) fn ai_gw_provider_name_empty(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请输入大模型厂商名称。",
            GuiLocale::EnUs => "Please enter a channel name.",
        }
    }

    pub(super) fn ai_gw_select_channel(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "请选择一个大模型厂商。",
            GuiLocale::EnUs => "Please select a channel.",
        }
    }

    pub(super) fn ai_gw_provider_name(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "大模型厂商名称",
            GuiLocale::EnUs => "Channel Name",
        }
    }

    pub(super) fn ai_gw_deleting(self) -> &'static str {
        match self.locale {
            GuiLocale::ZhCn => "删除中...",
            GuiLocale::EnUs => "Deleting...",
        }
    }
}
