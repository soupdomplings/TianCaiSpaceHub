//! Project a single launch report into fixed, copyable UI text. Never keep the
//! response, model IDs, endpoint strings, client messages or exception details.
use serde_json::Value;
use std::fmt::Write;

pub(super) const GROUPS: [&str; 3] = ["启动与配置", "模型与会话", "工具与入口"];
pub(super) const PER_GROUP: usize = 6;
pub(super) const TOTAL: usize = GROUPS.len() * PER_GROUP;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum State {
    Confirmed,
    Identified,
    Loading,
    Attention,
    Pending,
    Skipped,
    Failed,
    Unchecked,
}
use State::*;

impl State {
    pub(super) fn label(self) -> &'static str {
        match self {
            Confirmed => "已确认",
            Identified => "仅识别",
            Loading => "等待加载",
            Attention => "异常",
            Pending => "待确认",
            Skipped => "未启用",
            Failed => "失败",
            Unchecked => "未检查",
        }
    }
}

pub(super) struct Row {
    pub name: &'static str,
    pub state: State,
    pub value: String,
    pub detail: String,
}

impl Row {
    fn new(
        name: &'static str,
        state: State,
        value: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            name,
            state,
            value: value.into(),
            detail: detail.into(),
        }
    }
    fn pending(name: &'static str, detail: impl Into<String>) -> Self {
        let detail = detail.into();
        let detail = if detail.trim().is_empty() {
            "本次记录没有这项结果。".to_owned()
        } else {
            detail
        };
        Self::new(name, Pending, "待确认", detail)
    }
    fn unchecked(name: &'static str) -> Self {
        Self::new(name, Unchecked, "未检查", "启动提前结束，未执行此项检查。")
    }
}

pub(super) struct Snapshot {
    pub success: bool,
    pub timing: String,
    pub updated: Option<String>,
    pub rows: [Row; TOTAL],
    pub counts: Vec<(State, String)>,
}

impl Snapshot {
    pub(super) fn new(success: bool, report: Option<&Value>, completed: String) -> Self {
        let report = report.unwrap_or(&Value::Null);
        let mut timing = completed;
        if let Some(ms) = report["startupElapsedMs"].as_u64() {
            let _ = write!(timing, "  ·  用时 {:.1} 秒", ms as f64 / 1000.);
        }
        Self::build(success, report, timing, None)
    }

    pub(super) fn refreshed(&self, report: &Value, checked_at: String) -> Self {
        Self::build(self.success, report, self.timing.clone(), Some(checked_at))
    }

    fn build(success: bool, report: &Value, timing: String, updated: Option<String>) -> Self {
        let stage = if success {
            None
        } else {
            report["failureStage"].as_str()
        };
        let rows = Report {
            r: report,
            success,
            stage,
        }
        .rows();
        let counts = [
            Confirmed, Identified, Loading, Skipped, Attention, Pending, Failed, Unchecked,
        ]
        .into_iter()
        .filter_map(|state| {
            let n = rows.iter().filter(|row| row.state == state).count();
            (n > 0).then(|| (state, format!("{} {n} 项", state.label())))
        })
        .collect();
        Self {
            success,
            timing,
            updated,
            rows,
            counts,
        }
    }

    pub(super) fn outcome(&self) -> &'static str {
        if self.success {
            "已完成"
        } else {
            "未完成"
        }
    }

    pub(super) fn details(&self) -> String {
        let mut text = format!("增强启动 · {}　{}\n", self.outcome(), self.timing);
        if let Some(at) = &self.updated {
            let _ = writeln!(text, "已更新 {at}");
        }
        for (_, label) in &self.counts {
            let _ = write!(text, "　{label}");
        }
        text.push_str(
            "\n\n“已确认”以每行写明的配置、客户端判断或实际操作为准。“仅识别”只说明找到了入口或处理逻辑。",
        );
        for (group, rows) in GROUPS.iter().zip(self.rows.chunks_exact(PER_GROUP)) {
            let _ = write!(text, "\n\n【{group}】");
            for row in rows {
                let _ = write!(text, "\n\n{}：{}\n{}", row.name, row.value, row.detail);
            }
        }
        text
    }
}

fn flag(value: &Value, yes: &'static str, no: &'static str) -> Option<&'static str> {
    value.as_bool().map(|on| if on { yes } else { no })
}

fn facts(items: &[(&str, Option<&str>)]) -> String {
    items
        .iter()
        .filter_map(|(name, result)| result.map(|s| format!("{name}：{s}")))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Source {
    Native,
    Adapted,
    Waiting,
    Disabled,
    Unknown,
}

impl Source {
    fn observe(matched: &Value, observed: &Value) -> Self {
        match (matched.as_bool(), observed.as_bool()) {
            (Some(true), _) => Self::Adapted,
            (_, Some(false)) => Self::Waiting,
            _ => Self::Unknown,
        }
    }

    fn label(self) -> Option<&'static str> {
        match self {
            Self::Native => Some("已识别原生逻辑"),
            Self::Adapted => Some("已识别适配逻辑"),
            Self::Waiting | Self::Disabled | Self::Unknown => None,
        }
    }
}

fn source_row(name: &'static str, checks: &[(&str, Source)], note: &str, action: &str) -> Row {
    let mut detail = String::new();
    for (label, source) in checks {
        if let Some(result) = source.label() {
            let _ = writeln!(detail, "{label}：{result}");
        }
    }
    if checks.len() > 1 {
        let missing = checks
            .iter()
            .filter_map(|(label, source)| source.label().is_none().then_some(*label))
            .collect::<Vec<_>>();
        if !missing.is_empty() && missing.len() < checks.len() {
            let _ = writeln!(detail, "尚未确认：{}。", missing.join("、"));
        }
    }
    detail.push_str(note);
    let any = |s| checks.iter().any(|(_, source)| *source == s);
    let (state, value) = if any(Source::Native) || any(Source::Adapted) {
        let value = if any(Source::Unknown) || any(Source::Waiting) || any(Source::Disabled) {
            "部分识别"
        } else if any(Source::Native) && !any(Source::Adapted) {
            "原生入口"
        } else {
            "仅识别"
        };
        (Identified, value)
    } else if any(Source::Disabled) {
        detail.push_str("\n本次增强启动未启用此项适配，重新检测不会改动设置。");
        (Skipped, "未启用")
    } else if any(Source::Waiting) {
        (Loading, "等待加载")
    } else {
        (Pending, "待确认")
    };
    if state != Skipped {
        let _ = write!(detail, "\n实测：{action}。");
    }
    Row::new(name, state, value, detail)
}

struct Report<'a> {
    r: &'a Value,
    success: bool,
    stage: Option<&'a str>,
}

impl Report<'_> {
    fn rows(&self) -> [Row; TOTAL] {
        let mut rows = [
            self.connection(),
            self.config(),
            self.mode(),
            self.language(),
            self.gates(),
            self.remote(),
            self.models(),
            self.adaptation(
                "Fast 加速",
                &[
                    ("速度菜单", "fastUi"),
                    ("请求参数", "fastRequest"),
                    ("按模型恢复速度", "fastRestore"),
                ],
                "未验证实际请求的速度档位。",
                "选择 Fast 后发送一条消息，查看请求使用的档位",
            ),
            self.adaptation(
                "Ultra 推理",
                &[("模型筛选", "ultraModels"), ("主机能力查询", "ultraHost")],
                if self.source("ultraPreference") == Source::Adapted {
                    "已识别偏好回退逻辑。实际档位取决于模型支持。"
                } else {
                    "实际档位取决于模型支持。"
                },
                "在模型选择器中查看是否能选择 Ultra 档位",
            ),
            self.power(),
            self.persistent(),
            self.history(),
            self.tool(Tool::InApp),
            self.tool(Tool::External),
            self.tool(Tool::Computer),
            self.catalog(),
            self.plugins(),
            self.goal(),
        ];
        // Only a known interruption before renderer sync proves those checks
        // were not run. An older or missing report is deliberately inconclusive.
        if matches!(
            self.stage,
            Some("models" | "snapshot" | "mode" | "address" | "connection")
        ) {
            for row in &mut rows {
                let unreached = match row.name {
                    "客户端连接" => self.stage != Some("connection"),
                    "本机配置" => self.stage == Some("models"),
                    "对话模式" | "持续模式" => {
                        matches!(self.stage, Some("models" | "snapshot"))
                    }
                    _ => true,
                };
                if unreached && matches!(row.state, Pending | Loading) {
                    *row = Row::unchecked(row.name);
                }
            }
        }
        rows
    }

    fn connection(&self) -> Row {
        let name = "客户端连接";
        let r = self.r;
        if self.stage == Some("connection") {
            return Row::new(
                name,
                Failed,
                "连接失败",
                "未能连接客户端窗口。请确认 ChatGPT 已完全退出，再重新增强启动。",
            );
        }
        let mut detail = facts(&[
            ("启动方式", flag(&r["launched"], "新启动", "接入已有实例")),
            ("窗口连接", flag(&r["desktopConnected"], "已连接", "未连接")),
            (
                "早期挂载",
                flag(&r["earlyAttachApplied"], "已完成", "未应用"),
            ),
        ]);
        if let Some(ms) = r["earlyAttachElapsedMs"].as_u64() {
            let _ = write!(detail, "（{ms} 毫秒）");
        }
        if self.success && r["earlyAttachApplied"] == false && r["localInitializeInstalled"] == true
        {
            detail.push_str("，已后续补装");
        }
        if let Some(page) = flag(&r["routesMounted"], "已就绪", "仍在加载") {
            let _ = write!(detail, "\n客户端页面：{page}");
        }
        if let Some(ms) = r["rendererReadyMs"].as_u64() {
            let _ = write!(detail, "（{ms} 毫秒）");
        }
        match r["desktopConnected"].as_bool() {
            Some(true) => Row::new(name, Confirmed, "已连接", detail),
            Some(false) => Row::new(name, Attention, "未连接", detail),
            None => Row::pending(name, detail),
        }
    }

    fn config(&self) -> Row {
        let name = "本机配置";
        let r = self.r;
        let source = match r["bootstrapSource"]
            .as_str()
            .or_else(|| r["fastInitializeSource"].as_str())
        {
            Some("official-network") => Some("客户端网络配置"),
            Some("local-network") => Some("本机服务"),
            Some("statsig-cache-unsupported") => Some("缓存不适用"),
            Some(s) if s.starts_with("statsig-cache-") => Some("本机缓存"),
            _ => None,
        };
        let mut detail = facts(&[
            (
                "恢复快照",
                flag(&r["recoverySnapshot"], "已准备", "没有旧配置，无需备份"),
            ),
            (
                "本机地址",
                flag(&r["apiBaseConfigured"], "已配置", "未配置"),
            ),
            (
                "本机初始化",
                flag(&r["localInitializeInstalled"], "已安装", "未安装"),
            ),
            ("初始化来源", source),
            (
                "快速初始化",
                flag(&r["fastInitializeApplied"], "已应用", "未应用"),
            ),
            (
                "配置更新",
                flag(
                    &r["localInitializeActive"],
                    "使用本机服务",
                    "未使用本机服务",
                ),
            ),
        ]);
        if let Some(attempts) = r["scriptAttempts"].as_u64() {
            let _ = write!(detail, "\n启动脚本：执行 {attempts} 次");
        }
        let failure = match self.stage {
            Some("snapshot") => Some("未能准备恢复快照，请检查本机配置是否可读写。"),
            Some("address") => Some("未能配置本机地址，请检查客户端设置。"),
            Some("sync") => Some("客户端配置未同步完成，请完全退出 ChatGPT 后重试。"),
            _ => None,
        };
        if let Some(reason) = failure {
            return Row::new(name, Failed, "同步失败", format!("{reason}\n{detail}"));
        }
        if r["apiBaseConfigured"] == false
            || r["localInitializeInstalled"] == false
            || r["localInitializeError"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        {
            return Row::new(
                name,
                Attention,
                "同步异常",
                format!("{detail}\n本机初始化未完成，请检查客户端设置。"),
            );
        }
        if self.success
            && r["apiBaseConfigured"] == true
            && r["localInitializeInstalled"] == true
            && r["recoverySnapshot"].is_boolean()
        {
            Row::new(name, Confirmed, "已同步", detail)
        } else if r["apiBaseConfigured"] == true || r["recoverySnapshot"] == true {
            Row::new(name, Pending, "部分完成", detail)
        } else {
            Row::pending(name, detail)
        }
    }

    fn mode(&self) -> Row {
        let name = "对话模式";
        let r = self.r;
        if self.stage == Some("mode") {
            return Row::new(
                name,
                Failed,
                "配置失败",
                "未能核对客户端对话模式，请检查本机设置。",
            );
        }
        match r["commandsMode"].as_bool() {
            Some(true) => Row::new(
                name,
                Confirmed,
                "命令模式",
                facts(&[
                    ("命令模式", Some("已核对")),
                    ("本次修正", flag(&r["modeChanged"], "已修正", "无需修改")),
                ]),
            ),
            Some(false) => Row::new(
                name,
                Attention,
                "未启用",
                "客户端未使用命令模式。请检查本机对话设置。",
            ),
            None => Row::pending(name, "尚未收到对话模式的检查结果。"),
        }
    }

    fn language(&self) -> Row {
        let name = "界面语言";
        let r = self.r;
        let detail = facts(&[
            ("语言层", flag(&r["i18nLayerSupported"], "已识别", "未识别")),
            ("多语言设置", flag(&r["i18nEnabled"], "已启用", "未启用")),
            ("可选界面适配", self.source("locale").label()),
            ("显示语言", Some("沿用客户端选择")),
        ]);
        match (
            r["i18nLayerSupported"].as_bool(),
            r["i18nEnabled"].as_bool(),
        ) {
            (Some(true), Some(true)) => Row::new(name, Confirmed, "已启用", detail),
            (Some(false), _) | (_, Some(false)) => Row::new(name, Attention, "未启用", detail),
            _ => Row::pending(name, detail),
        }
    }

    fn gates(&self) -> Row {
        let name = "基础开关";
        let (Some(enabled), Some(total)) = (
            self.r["keyGatesEnabled"].as_u64(),
            self.r["keyGatesExpected"].as_u64(),
        ) else {
            return Row::pending(name, "尚未收到完整的基础开关统计。");
        };
        if total == 0 || enabled > total {
            return Row::pending(name, "开关统计与当前支持列表不一致。");
        }
        let value = format!("{enabled} / {total}");
        let mut detail = format!("已确认 {enabled} 项，共 {total} 项。");
        if total == 5 {
            detail.push_str("\n范围：远程入口、远程连接、外部浏览器、锁屏操控、分页历史。");
        }
        detail.push_str("\n开关状态不代表对应工具已完成实际操作。");
        Row::new(
            name,
            if enabled == total {
                Confirmed
            } else {
                Attention
            },
            value,
            detail,
        )
    }

    fn remote(&self) -> Row {
        let name = "远程控制";
        match (
            self.r["remoteControlSupported"].as_bool(),
            self.r["remoteControlConfigured"].as_bool(),
        ) {
            (Some(false), _) => Row::new(
                name,
                Skipped,
                "不适用",
                "当前客户端不支持此项远程控制偏好。",
            ),
            (Some(true), Some(true)) => Row::new(
                name,
                Confirmed,
                "已配置",
                "客户端远程控制偏好已配置。设备配对和连接状态需另行确认。",
            ),
            (Some(true), Some(false)) => Row::new(
                name,
                Loading,
                "等待加载",
                "客户端支持远程控制，本机偏好尚未就绪。请打开 ChatGPT 的远程控制设置，加载完成后点“重新检测”。检测不会修改设置。",
            ),
            _ => Row::pending(name, "尚未收到远程控制偏好的检查结果。"),
        }
    }

    fn models(&self) -> Row {
        let name = "模型列表";
        if self.stage == Some("models") {
            return Row::new(
                name,
                Failed,
                "读取失败",
                "未能准备模型列表，请检查 ChatGPT 中已选择的模型。",
            );
        }
        let r = self.r;
        let mut detail = facts(&[
            (
                "模型配置",
                flag(&r["modelConfigSupported"], "已识别", "未识别"),
            ),
            ("使用隐藏模型", flag(&r["useHiddenModels"], "是", "否")),
            ("设置页适配", self.source("settingsSections").label()),
        ]);
        let prediction = match r["runtimeEvidence"]["predictionStatus"].as_str() {
            Some("loading") => "等待本机对话输入框加载",
            Some("ready") => "已接入本机输入框，尚未收到建议",
            Some("preparing") => "正在核对会话和预测设置",
            Some("waiting") => "正在生成",
            Some("received") => "已收到建议，未自动发送",
            Some("skipped") => "本轮没有合适的建议",
            Some("muted") => "已在客户端关闭",
            Some("unavailable") => "请重新选择预测模型与推理强度",
            Some("managerUnavailable") => "未连接到本机会话管理器",
            Some("metadataUnavailable") => "未读到当前会话信息",
            Some("turnUnavailable") => "未能读取当前回合信息",
            Some("historyPending") => "客户端尚未挂载当前会话历史",
            Some("turnChanged") => "会话回合已变化，已跳过旧建议",
            Some("otherProvider") => "当前会话未使用 Hub 网关",
            Some("native") => "当前会话使用客户端自带的预测服务",
            Some("excluded") => "当前会话类型或模式不参与预测",
            Some("clientUnavailable") => "未连接到客户端的请求通道",
            Some("unsupported") => "客户端未提供原生预测采样接口",
            Some("failed") => "本轮预测未成功，请检查客户端或所选渠道",
            Some("disconnected") => "请退出客户端后重新增强启动",
            Some("off") => "已关闭",
            Some("changed") => "设置已更改，已忽略上轮建议",
            _ => "",
        };
        if !prediction.is_empty() {
            let _ = write!(detail, "\n预测消息：{prediction}");
        }
        let count = r["availableModels"]
            .as_array()
            .map(|models| models.len() as u64)
            .or_else(|| r["modelCount"].as_u64());
        if let Some(count) = count {
            if r["useHiddenModels"] == true || r["modelConfigSupported"] == false {
                return Row::new(name, Attention, "未同步", detail);
            }
            // The backend compares the full model list before reporting success.
            if self.success && r["useHiddenModels"] == false && r["modelConfigSupported"] == true {
                let _ = write!(
                    detail,
                    "\n{count} 个模型与已选列表一致。本次检测未发起模型请求。"
                );
                return Row::new(name, Confirmed, format!("{count} 个模型"), detail);
            }
        }
        Row::pending(name, detail)
    }

    fn source(&self, field: &str) -> Source {
        let r = self.r;
        if matches!(
            field,
            "power" | "goal" | "pluginInstallUi" | "pluginSidebarUi" | "computerUi"
        ) && r["nativeControls"][field] == true
        {
            return Source::Native;
        }
        if field != "externalBrowserUi" && r["modelControlsEnabled"] == false {
            return Source::Disabled;
        }
        Source::observe(
            &r["modelControlsSource"][field],
            &r["sourceObserved"][field],
        )
    }

    fn adaptation(
        &self,
        name: &'static str,
        checks: &[(&str, &str)],
        note: &str,
        action: &str,
    ) -> Row {
        let checks = checks
            .iter()
            .map(|(label, field)| (*label, self.source(field)))
            .collect::<Vec<_>>();
        source_row(name, &checks, note, action)
    }

    fn power(&self) -> Row {
        let name = "Power 滑杆";
        if self.r["runtimeEvidence"]["powerVisible"] == true {
            return Row::new(
                name,
                Confirmed,
                "滑杆可见",
                "检测时客户端已显示 Power 滑杆。未验证切换后的模型或推理档位。",
            );
        }
        self.adaptation(
            name,
            &[("滑杆入口", "power")],
            "是否显示取决于可用的模型组合。",
            "展开模型选择器，保持菜单打开后点“重新检测”",
        )
    }

    fn goal(&self) -> Row {
        let name = "Goal 目标";
        if self.r["runtimeEvidence"]["goalUpdated"] == true {
            return Row::new(
                name,
                Confirmed,
                "目标已更新",
                "本次会话收到目标更新。未验证目标是否已完成。",
            );
        }
        self.adaptation(
            name,
            &[("目标入口", "goal")],
            "是否可用取决于主机和实际配置。",
            "在对话中更新目标后点“重新检测”",
        )
    }

    fn plugins(&self) -> Row {
        let name = "插件安装";
        let e = &self.r["runtimeEvidence"];
        let visible = e["pluginSidebarVisible"] == true;
        let sidebar = "检测时侧栏已显示技能与插件的共用入口。";
        if e["pluginInstallSucceeded"] == true {
            let mut detail =
                String::from("本次会话中插件安装请求已成功返回。未验证插件是否启用或可正常运行。");
            if visible {
                let _ = write!(detail, "\n{sidebar}");
            }
            return Row::new(name, Confirmed, "安装请求成功", detail);
        }
        if visible {
            return Row::new(
                name,
                Confirmed,
                "侧栏可见",
                format!("{sidebar}尚无安装请求成功的记录。"),
            );
        }
        self.adaptation(
            name,
            &[
                ("安装入口", "pluginInstallUi"),
                ("侧栏入口", "pluginSidebarUi"),
            ],
            "尚无插件安装成功的记录。",
            "打开插件侧栏后点“重新检测”",
        )
    }

    fn persistent(&self) -> Row {
        let name = "持续模式";
        let r = self.r;
        match r["persistentConfigured"].as_bool() {
            Some(true) => Row::new(
                name,
                Confirmed,
                "已配置",
                facts(&[
                    ("思考档位", Some("已选 Persistent")),
                    (
                        "旧默认档位",
                        flag(&r["persistentMigrated"], "已迁移", "未迁移"),
                    ),
                    ("实际可用性", Some("取决于所选模型和渠道")),
                ]),
            ),
            Some(false) => Row::new(name, Skipped, "未勾选", "已保留用户的思考档位选择。"),
            None => Row::pending(name, "尚未收到思考档位的检查结果。"),
        }
    }

    fn history(&self) -> Row {
        let r = self.r;
        let name = "历史会话";
        let recovered = r["runtimeEvidence"]["historyConfigRecovered"] == true;
        let returned = r["runtimeEvidence"]["historyRetryReturned"] == true;
        if recovered || returned {
            let mut detail = String::new();
            if recovered {
                detail.push_str("执行配置：等待后已恢复就绪。\n");
            }
            if returned {
                detail.push_str("分页重试：点击重试后，分页加载器已正常返回。\n");
            } else if r["nativeControls"]["historyRetry"] == true {
                detail.push_str("分页重试：已识别原生逻辑。\n");
            } else if r["historyRetryAdapted"] == true {
                detail.push_str("分页重试：已识别适配逻辑。\n");
            } else {
                detail.push_str("尚未确认：分页重试。\n");
            }
            detail.push_str("是否加载出更多消息，请在原会话中查看。");
            return Row::new(
                name,
                Confirmed,
                if returned {
                    "重试已返回"
                } else {
                    "准备已恢复"
                },
                detail,
            );
        }
        let checks = [
            (
                "等待执行配置",
                Source::observe(
                    &r["historyResumeAdapted"],
                    &r["sourceObserved"]["historyResume"],
                ),
            ),
            (
                "分页重试",
                if r["nativeControls"]["historyRetry"] == true {
                    Source::Native
                } else {
                    Source::observe(
                        &r["historyRetryAdapted"],
                        &r["sourceObserved"]["historyRetry"],
                    )
                },
            ),
        ];
        match r["historyRecoveryInstalled"].as_bool() {
            Some(false) => Row::new(
                name,
                Attention,
                "异常",
                "恢复脚本未安装。请完全退出 ChatGPT 后重新增强启动。",
            ),
            installed => {
                let mut row = source_row(
                    name,
                    &checks,
                    if installed == Some(true) {
                        "恢复脚本已安装。未验证旧消息是否已加载。"
                    } else {
                        "未验证旧消息是否已加载。"
                    },
                    "打开长会话，向上滚动查看更早的消息",
                );
                if row.state == Identified && checks[1].1 == Source::Native {
                    row.value = "原生重试".into();
                }
                row
            }
        }
    }

    fn catalog(&self) -> Row {
        let name = "插件目录";
        let r = self.r;
        let bridge = &r["pluginCatalogBridgeInstalled"];
        let dispatch = &r["pluginCatalogDispatchPatched"];
        let cache = match (
            r["pluginCatalogCacheRefreshAttempted"].as_bool(),
            r["pluginCatalogCacheRefreshed"].as_bool(),
        ) {
            (Some(false), _) => Some("未尝试"),
            (Some(true), Some(true)) => Some("已刷新"),
            (Some(true), Some(false)) => Some("刷新未完成"),
            _ => None,
        };
        let mut detail = facts(&[
            ("目录连接", flag(bridge, "已连接", "未连接")),
            ("请求分发", flag(dispatch, "已就绪", "未就绪")),
            ("目录缓存", cache),
        ]);
        if !detail.is_empty() {
            detail.push('\n');
        }
        if let Some(n) = r["pluginCatalogResponsesAdapted"].as_u64() {
            let _ = writeln!(detail, "已适配响应：{n} 次");
        }
        if r["runtimeEvidence"]["catalogReceived"] == true {
            detail.push_str("本次会话已收到插件目录响应。未验证每个插件能否安装。");
            return Row::new(name, Confirmed, "已收到目录", detail);
        }
        if bridge == false || dispatch == false {
            return Row::new(name, Attention, "未就绪", detail);
        }
        if r["pluginCatalogCacheRefreshAttempted"] == true
            && r["pluginCatalogCacheRefreshed"] == false
        {
            detail.push_str("请重新打开插件页查看。");
            return Row::new(name, Attention, "刷新未完成", detail);
        }
        if bridge == true && dispatch == true {
            detail.push_str("连接就绪。打开插件页后点“重新检测”，确认是否收到目录。");
            Row::new(name, Confirmed, "已连接", detail)
        } else {
            detail.push_str("请打开插件页后点“重新检测”，确认是否收到目录。");
            Row::pending(name, detail)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    InApp,
    External,
    Computer,
}

impl Report<'_> {
    fn tool(&self, tool: Tool) -> Row {
        let r = self.r;
        let e = &r["runtimeEvidence"];
        let (name, available, allowed, reason, used, action) = match tool {
            Tool::InApp => (
                "内置浏览器",
                e["inAppBrowserAvailable"].as_bool(),
                e["inAppBrowserAllowed"].as_bool(),
                e["inAppBrowserReason"].as_str(),
                e["inAppBrowserUsed"] == true,
                "请让 Agent 用内置浏览器打开网页，再点“重新检测”",
            ),
            Tool::External => (
                "外部浏览器",
                e["externalBrowserAvailable"].as_bool(),
                e["externalBrowserAllowed"].as_bool(),
                e["externalBrowserReason"].as_str(),
                e["externalBrowserUsed"] == true,
                "请让 Agent 用外部浏览器打开网页，再点“重新检测”",
            ),
            Tool::Computer => (
                "电脑操控",
                e["computerAvailable"].as_bool(),
                None,
                e["computerReason"].as_str(),
                e["computerUsed"] == true,
                "请让 Agent 用电脑操控查看当前窗口，再点“重新检测”",
            ),
        };
        let official = available.is_some() || allowed.is_some();
        let browser = tool == Tool::InApp;
        let hook = if browser {
            &r["inAppBrowser"]
        } else {
            &Value::Null
        };
        let pane = if browser {
            e["browserPane"].as_bool().or_else(|| {
                if official {
                    None
                } else {
                    hook["paneEnabled"].as_bool()
                }
            })
        } else {
            None
        };
        let available = if official {
            available
        } else {
            hook["available"].as_bool()
        };
        // A reason by itself is not a verdict. Never expose raw client text.
        let reason = if official {
            reason
        } else if available.is_some() {
            hook["reason"].as_str()
        } else {
            None
        };
        let loaded = browser && e["agentPageLoaded"] == true;
        let mut detail = String::new();
        if let Some(on) = pane {
            detail.push_str(if on {
                "浏览器面板已开启。\n"
            } else {
                "浏览器面板已关闭。\n"
            });
        }
        if !official && browser {
            if let Some(enabled) = hook["featureEnabled"].as_bool() {
                detail.push_str(if enabled {
                    "浏览器功能已启用。\n"
                } else {
                    "浏览器功能已关闭。\n"
                });
            }
        }
        if browser
            && official
            && available == Some(true)
            && reason == Some("available")
            && allowed != Some(false)
            && pane != Some(false)
            && hook["available"] == true
            && hook["reason"] == "available"
            && hook["paneEnabled"] != false
            && hook["featureEnabled"] != false
            && hook["gateEnabled"] == true
        {
            if hook["nativeGate"] == true && hook["adapted"] == false {
                detail.push_str("Statsig：原生开关已开启。\n");
            } else if hook["nativeGate"] == false && hook["adapted"] == true {
                detail.push_str("Statsig 兼容：已生效。\n");
            }
        }
        if used {
            let _ = writeln!(detail, "本次会话中，{name}工具曾调用成功。");
        }
        if loaded {
            detail.push_str("本次会话中，Agent 发起的内置网页加载已完成。\n");
        }
        let denied = available == Some(false) || allowed == Some(false);
        let hook_blocked =
            !official && (hook["featureEnabled"] == false || hook["gateEnabled"] == false);
        // A negative result during loading is provisional. Conflicting old
        // hook fields cannot establish availability in either direction.
        let conflicting_hook = !official && denied && reason == Some("available");
        if pane == Some(false)
            || (reason != Some("loading") && !conflicting_hook && (denied || hook_blocked))
        {
            let (value, message) = if pane == Some(false) || reason == Some("browser-pane-disabled")
            {
                ("面板关闭", "请在客户端开启浏览器面板。")
            } else {
                (
                    "暂不可用",
                    match reason {
                        Some("statsig-disabled") => {
                            "客户端报告 statsig-disabled。请完全退出 ChatGPT 后重新增强启动。"
                        }
                        Some("config-requirement-disabled") => {
                            "功能配置受限。请检查客户端设置，受组织管理时请联系管理员。"
                        }
                        Some("wsl-disabled") => "当前 WSL 环境不支持此功能。",
                        Some("unsupported-platform") => "当前平台不支持此功能。",
                        Some("window-type-disabled") => "当前窗口不支持此功能，请在主窗口重试。",
                        Some("disabled") => "功能已关闭，请检查客户端设置。",
                        _ => "客户端暂不允许使用此功能，请检查客户端设置。",
                    },
                )
            };
            let _ = write!(detail, "当前限制：{message}");
            return Row::new(name, Attention, value, detail);
        }
        if used || loaded {
            detail.push_str("仅确认上述操作，不能证明任务已完成或后续一直可用。");
            if tool == Tool::External {
                detail.push_str("未检查扩展当前是否连通。");
            }
            return Row::new(
                name,
                Confirmed,
                if used {
                    "调用成功"
                } else {
                    "页面已加载"
                },
                detail,
            );
        }
        if reason == Some("loading") {
            let _ = write!(detail, "客户端仍在加载。{action}。");
            return Row::new(name, Loading, "等待加载", detail);
        }
        if !denied && !hook_blocked && (available == Some(true) || allowed == Some(true)) {
            detail.push_str("客户端允许使用，尚未验证 Agent 实际调用。");
            match tool {
                Tool::External => detail.push_str("未检查浏览器扩展是否安装或连通。"),
                Tool::Computer => detail.push_str("系统授权仍需单独确认。"),
                _ => {}
            }
            let _ = write!(detail, "\n实测：{action}。");
            return Row::new(name, Confirmed, "客户端允许", detail);
        }
        let source = match tool {
            Tool::InApp => Source::observe(
                &r["inAppBrowserAdapted"],
                &r["sourceObserved"]["inAppBrowser"],
            ),
            Tool::External => self.source("externalBrowserUi"),
            Tool::Computer => self.source("computerUi"),
        };
        detail.push_str(match tool {
            Tool::InApp => "尚未收到客户端完整判断或 Agent 操作结果。",
            Tool::External => "未检查浏览器扩展是否安装或连通。",
            Tool::Computer => "尚未验证系统授权或实际操作。",
        });
        source_row(name, &[("客户端入口", source)], &detail, action)
    }
}
