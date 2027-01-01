# 二开功能总表

[V1.2.2](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.2.2) 已正式发布。[发布与校验记录](../releases/v1.2.2.md#正式发布) · TC-001 / 006 / 008 / 015。整合 V1.2.1 厂商目录获取、Claude 新型号与 GPT 分型号配置。[默认生图模型](../ai-gateway-image-generation-5.5-5.6.zh-CN.md#生图匹配与验收v122)保留单行选择，预设缺少渠道时提醒。独立生图报错区分配置、权限、接口与网络问题，旧型号无匹配时按条件建议手动选择 Sunburst。

[V1.2.1 本地测试批次](../releases/v1.2.1.md) · TC-006 / 008 / 015。[普通厂商获取模型](../dynamic-codex-models.zh-CN.md#普通厂商获取模型v121)保留独立地址查询参数、限时重试并脱敏；Claude 新旧型号共存，GPT-6.2 / 6.3 使用分型号协议与指令。[上游选取和兼容边界](../upstream-v0.4.32-integration.md)。未正式发布。

[V1.2.0](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.2.0) 已正式发布，汇总 V1.1.6 至 V1.1.22 的开发批次。包含 TC-031 预测消息、增强启动和历史会话复检、接入与桌面操作、天才小分队加载和下载续传。[发布与校验记录](../releases/v1.2.0.md#正式发布)。以下批次编号保留原测试与验收归属。

V1.1.22 · TC-031。[切回会话恢复预测](codex-predictions.md#切回会话)：受管模型生成，客户端的预测查询组件保存与恢复本轮结果。命中时不重新采样，不另建 Hub 缓存。[用户实测](../releases/v1.1.22.md#用户实测)确认切回后仍显示建议。

V1.1.21 · TC-031。[显示预测消息](codex-predictions.md#引导与草稿)沿用客户端的接受提示与设备记录。输入和中文选字时隐藏，同轮清空草稿可恢复原建议，不因编辑重复采样。

V1.1.20 · TC-031。[显示预测消息](codex-predictions.md)修复普通本机对话误报不支持采样，区分会话读取、回合变化、请求通道和采样接口状态。

V1.1.19 · TC-031。[显示预测消息](codex-predictions.md)改用原生会话采样，沿用设备开关和输入框。默认跟随主对话，也可单独设置模型、渠道或推理强度。所选渠道会收到当前有效上下文，可能额外计费。

V1.1.18 · TC-019。[天才小分队](tiancai-squad-account.md#账户与组织切页v1118)先显示账户余额和密钥列表，再补统计与用量；组织工作台七类分页列表短时复用。手动刷新读取新结果，账务操作仍走实时核对。

V1.1.17 · TC-031。[显示预测消息](codex-predictions.md)默认关闭。在 ChatGPT / Codex 接入设置里单独指定预测模型、渠道和推理强度。增强启动后，本机对话可在空输入框接收建议，按 Tab 填入草稿。开启后会把当轮文字片段发给指定渠道，可能额外计费。

V1.1.16 · [21 项布局调整](../releases/v1.1.16.md)：[四端接入](desktop-client-adapters.md)、[搭档](genius-buddy.md)、[远程](remote-connection.md)、[Dumpling](nvwa-mcp.md)与 [XshellB](xshellb-mcp.md)按任务分组。[增强启动](codex-startup-repair.md#状态概览怎么排)优先显示待处理结果，[厂商编辑](client-channel-scope.md)、[导入](../hub-external-import.md)、[聊天接入](../wechat-integration-plan.zh-CN.md)、[设置与帮助](../development/desktop-visual-system.md)就地呈现条件及操作。[小分队](tiancai-squad-account.md)调整扣费身份、密钥、组织汇总与已有订单。C10 暂缓。无配置迁移，实际安装与客户端验收由用户完成。

V1.1.15 · [接入设置](../dynamic-codex-models.zh-CN.md)的 WebSocket、Hub 请求压缩及设置页的减少界面动效使用[同一自绘开关](../development/desktop-visual-system.md)，移除 V1.1.14 的开关截图特例。设置无需迁移。[Windows 测试记录](../releases/v1.1.15.md)，实机待用户验收。

V1.1.14 · [ChatGPT / Codex 接入设置](../dynamic-codex-models.zh-CN.md)按样稿调整三组卡片、右侧控件、说明入口和上下文编辑区。压缩的 80 MB 阈值及额外额度提醒仍可直接看到。配置、默认值和生效时机不变。[Windows 测试记录](../releases/v1.1.14.md)；实机待用户验收。

V1.1.13 · [Windows x64 测试批次与验证](../releases/v1.1.13.md)。[ChatGPT / Codex](../dynamic-codex-models.zh-CN.md)接入设置分三组，折叠时保留未保存状态。[远程连接](remote-connection.md)、[天才搭档](genius-buddy.md)、[Dumpling-MCP](nvwa-mcp.md)、[XshellB-MCP](xshellb-mcp.md)、[WorkBuddy](workbuddy-builtin-sharing-assessment.md)、[天工 Work](tiangong-builtin-models.md)和[小分队](tiancai-squad-account.md)按有效操作决定主色。[普通按钮](../development/desktop-visual-system.md)增加悬停、按下层次，调整禁用外观。无配置迁移，实机待用户验收。

V1.1.12 · [Windows x64 测试包与验证结果](../releases/v1.1.12.md)。[五端模型列表](desktop-client-adapters.md)统一行尾「×」，[Codex](../dynamic-codex-models.zh-CN.md)移除等同取消勾选；[WorkBuddy](../workbuddy.md)、[天工 Work](gmclaw.md)、Harness、ZCode 确认后移除已有项。后两端精简模型页底部。[厂商修改](client-channel-scope.md)随选择突出，[桌面按钮](../development/desktop-visual-system.md)按操作、选择和编辑状态定色。无配置迁移，真实安装与客户端操作待用户验收。

V1.1.11 · [第二轮决定](../design/desktop-audit-supplement/README.md)与[27 项实施及 Windows x64 测试包](../releases/v1.1.11.md)，待用户验收。[小分队](tiancai-squad-account.md)调整密钥、用量、扣费、组织工作台、资料和选购；[通用反馈与动效](../development/desktop-visual-system.md)统一操作结果及等待提示；[本机协助](tiangong-local-assistance.md)、[远程网页](remote-connection.md)、[网页导入](../hub-external-import.md)按操作呈现状态。精简[渠道绑定](client-channel-scope.md)、[请求日志](../ai-gateway-request-log-detail-patch.zh-CN.md)、[客户端概览与资源装配](desktop-capability-management.md)、[搭档按钮更新](genius-buddy.md)、[旧图标和赋值代码](desktop-and-packaging.md)。沿用现有数据格式。

V1.1.10 · [第一轮用户确认的 20 项及交付状态](../releases/v1.1.10.md)。TC-006 / 018：可见模型移除、压缩设置、按模型保留编辑与展开状态。TC-009 / 010 / 013 / 016 / 019：概览周期、厂商重名和删除、无目录导入、小分队恢复与筛选、日志日期错误。TC-014 / 023 / 025 / 026：MCP 状态与目标、清空对话、电脑连接码；另调整聊天平台入口、设置与帮助。保持 8 项原状，暂缓 3 项。

V1.1.9 · TC-006 / TC-007 / TC-016。[增强启动](codex-startup-repair.md#哪些能确认实际使用)分开统计「已确认」和「仅识别」。内外浏览器与电脑操控优先显示客户端判断或本次实际调用结果，侧栏和 Power 可确认控件显示，[历史会话](codex-history-recovery.md#增强启动复检)可核对准备恢复与重试返回。缺少匹配标记不再报告「未适配」。[验证与交付](../releases/v1.1.9.md)。

V1.1.8 · TC-006 / TC-007 / TC-016。[增强启动](codex-startup-repair.md#增强启动)成功后在第 3、10、30 秒复检，支持手动「重新检测」。区分等待加载、未适配、未启用和异常，识别新版原生入口，补充[历史恢复与分页重试](codex-history-recovery.md#增强启动复检)。[验证与交付](../releases/v1.1.8.md)。

V1.1.7 · TC-006 / TC-007 / TC-016。[ChatGPT 增强启动](codex-startup-repair.md#增强启动)兼容部分 Windows 客户端的内置浏览器判断；状态概览列出三组 18 项，详情可复制，结束仅提示成功或失败。[状态概览样稿](../design/hub-desktop-preview/enhanced-start.html) · [验证与交付](../releases/v1.1.7.md)。

V1.1.6 · TC-007 / TC-030。[Hub 后台更新](desktop-and-packaging.md#hub-正式版更新)中断后可在底栏重试，[客户端管理](client-management.md#下载中断后重试)重新下载相同安装包时自动尝试续传。外部商店和包管理器仍独立下载。[验证与交付](../releases/v1.1.6.md)。

[V1.1.5 正式版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.1.5)已整合 V1.1.2 至 V1.1.4 的三个本地测试批次。[下载、校验值与发布核验](../releases/v1.1.5.md#正式发布)。

V1.1.5 · TC-007 / TC-016 / TC-019。[设置 → 日志管理](../ai-gateway-request-log-detail-patch.zh-CN.md#分开管理两类日志v115)把请求和运行日志分为两行，默认各保留 3 天，可分别设置天数、MB 或关闭。合计仅展示，移除请求日志页的清理控件。[小分队网络圆点](tiancai-squad-account.md#主站网络状态圆点v115)显示实际主站连接状态，悬停显示脱敏地址和解析信息。[验证与交付](../releases/v1.1.5.md)。

V1.1.4 · TC-006 / TC-009 / TC-019 · [小分队主站双入口解析](tiancai-squad-account.md#主站双入口解析v114)。Windows 和 macOS 的[公共 HTTP 客户端](../../src/outbound_http.rs)默认按主站 DNS 结果连接，解析异常时使用[两个备用地址](../../src/outbound_http/site_dns.rs)。Windows 内置登录和付款窗口可复用最近连通的主站入口。[本地测试批次](../releases/v1.1.4.md)。

V1.1.3 · TC-006 / TC-007 · [厂商多模态输入](../dynamic-codex-models.zh-CN.md#厂商模型的多模态输入v113)。[模型表](../../src/gui/provider_form.rs)按上游 ID 管理，普通厂商默认开启；[`textOnlyModels`](../../src/ai_gateway/config.rs) 只记录关闭项。[目录](../../src/ai_gateway/catalog.rs)、[选路](../../src/ai_gateway/router.rs)及[音频转换](../../src/ai_gateway/transform/responses_to_chat.rs)随之调整。[本地测试批次](../releases/v1.1.3.md)。

V1.1.2 · TC-030 · [本地测试批次](../releases/v1.1.2.md)。[Windows 桌面版回退](client-management.md#windows-桌面版回退)可从 GitHub 的 WinGet 历史清单选择旧版，校验并安装 OpenAI 原包；普通更新仍走 Microsoft Store。

[V1.1.1 正式发布](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.1.1) · [各平台安装文件与核验记录](../releases/v1.1.1.md#正式发布)

V1.1.1 · TC-006 / TC-007 / TC-030 / TC-029。ChatGPT / Codex 的第三方模型使用[接入设置中的上下文和可用思考档位](../dynamic-codex-models.zh-CN.md#codex-上下文设置v1070)。增强启动适配[新版 Fast / Ultra](../dynamic-codex-models.zh-CN.md#fast-与-ultra-的独立界面资源适配v111)。[客户端管理](client-management.md)可检查、安装和更新 ChatGPT 桌面版与独立 Codex CLI，并核对或修复国产桌面依赖。Hub 自身从「帮助」[检查本机对应的 DEB](kylin-uos.md#检查更新)。[验证与交付](../releases/v1.1.1.md)。

V1.1.0 · [发布记录](../releases/v1.1.0.md)。汇总 V1.0.73 后的远端模型接入、长对话压缩、日志自动清理、后台更新及工作台移除；[TC-029](kylin-uos.md) 采用按系统和架构命名的试用 DEB，实机验收单独记录。

V1.0.89 · TC-029。[国产桌面首批适配](kylin-uos.md)面向麒麟 V10 和 UOS V20，各有 amd64、arm64 两种 DEB 目标。首批为 AI Gateway、天才小分队、请求日志、基础设置、Codex 和 WorkBuddy 模型配置。[构建状态与验证边界](../releases/v1.0.89.md)

V1.0.88 · TC-028。移除 AI 协作工作台、后台调度和协作专用接口。保留原生会话、项目数据库和已有文件。[数据与回退](ai-collaboration.md#移除后的数据与回退) · [验证与交付](../releases/v1.0.88.md)

V1.0.87 · TC-007。[请求日志](../ai-gateway-request-log-detail-patch.zh-CN.md#查看详情与自动清理v1087)双击可看摘要和已有正文，自动清理默认超过 1 GB，启动及每 24 小时检查，可调或关闭。[正式版更新](desktop-and-packaging.md#hub-正式版更新)支持后台下载、随时取消，校验完成后点击安装。[验证与交付](../releases/v1.0.87.md)

V1.0.86 · TC-006 / TC-007。ChatGPT 的模型页[保存远端模型时同步补齐来源渠道](../dynamic-codex-models.zh-CN.md#远端模型保存到来源渠道v1086)，修复已选型号因渠道缺项而返回 HTTP 422 的问题。保留渠道已有型号及别名。[验证与交付](../releases/v1.0.86.md)

V1.0.85 · TC-006 / TC-007。ChatGPT 的 [80 MB 自动压缩](../dynamic-codex-models.zh-CN.md#大请求自动压缩v1085)优先使用当前渠道的对话接口，明确拒绝触发项时才尝试独立压缩接口。[请求日志与事件](../ai-gateway-request-log-detail-patch.zh-CN.md#转发前压缩v1085) · [验证与交付](../releases/v1.0.85.md)

V1.0.84 · TC-006 / TC-007。ChatGPT 大请求改为[转发前压缩](../dynamic-codex-models.zh-CN.md#大请求自动压缩v1084)。在同一轮后续模型调用中也生效，沿用 80 MB 开关。移除 V1.0.83 的轮末触发。[请求大小与结果](../ai-gateway-request-log-detail-patch.zh-CN.md#转发前压缩v1084) · [验证与交付](../releases/v1.0.84.md)

V1.0.83 · TC-006 / TC-007 / TC-015。此版本首次提供[轮末压缩](../releases/v1.0.83.md#使用与验收)。明确的[请求过大](../ai-gateway-request-log-detail-patch.zh-CN.md#大请求与上游超限v1083)不再按地址缺少版本号重发。

<details>
<summary>TC-028 旧版记录（V1.0.74 至 V1.0.82，功能已移除）</summary>

V1.0.82 · TC-028。新项目默认[直接工作](ai-collaboration.md#直接工作与手动编排)，由主对话决定何时并行，画布展示原生子任务。可以逐条消息或手动逐任务[选择 Skill](collaboration-library.md#按次选择-skill)。[验证与交付](../releases/v1.0.82.md)

V1.0.81 · TC-028。[节点对话和失败继续](ai-collaboration.md#节点对话和失败继续)支持直接发送。普通节点正常输出即显示「已完成」，旧版误报可按原执行回执恢复。执行阶段可移除任务及其后续分支。[文件预览](collaboration-library.md#查看成果与版本) · [自测与交付](../releases/v1.0.81.md)

V1.0.80 · TC-028。[日常对话与请求处理](ai-collaboration.md#日常对话与请求处理)按时间组织成员消息，等待回复时可起草下一问。审阅时标出工作目录，命令、文件、权限或问题逐项确认，过期请求不能再提交。汇总可显示完整表格与代码块。[原生适配](remote-sessions.md) · [自测与交付](../releases/v1.0.80.md)

V1.0.79 · TC-028。[节点对话和失败继续](ai-collaboration.md#节点对话和失败继续)支持从画布直接提问、发送补充、改派和继续制作。可写任务后的只读提问会核对原会话的权限。Hub 可将逐页文字保存成可编辑的 PPTX。[确认记忆](collaboration-library.md#记忆来源与更新影响)后，同一版本只显示一份。[交付记录](../releases/v1.0.79.md) · [内部测试](../releases/v1.0.78.md)

V1.0.77 · TC-028。[AI 协作画布](ai-collaboration.md#画布与讨论)支持自由组织节点、讨论、运行中补充和追加分工。[资料与成果](collaboration-library.md)保存技能、已确认决策、任务交付和文件版本，可在本机预览、比较 PPTX 和 DOCX 正文。天工 Work 可选原会话自动执行，CodeBuddy Code CLI 为独立运行端，WorkBuddy 桌面采用人工交接。[交付记录](../releases/v1.0.77.md)

V1.0.76 · TC-028。[AI 协作 2.0](ai-collaboration.md)支持常驻团队、团队模板、跨轮共享规则、成员交流、串行复用、增援及返工复验。Codex 自动执行，WorkBuddy 和天工 Work 采用[人工交接](ai-collaboration.md#联合-workbuddy-和天工-work)。[交付记录](../releases/v1.0.76.md)

V1.0.75 · TC-028。[AI 协作](ai-collaboration.md)在同一项目继续安排任务，分轮保存交付，支持选择复用执行会话、同步短标题、移除节点和可选归档。[交付记录](../releases/v1.0.75.md)

V1.0.74 · TC-028。[AI 协作工作台](ai-collaboration.md)支持本机 Codex 分工、确认后派发、任务依赖图、审批与汇总。用户已确认首版自动分工、会话并行和最终汇总可用。[交付记录](../releases/v1.0.74.md)

</details>

V1.0.73 · TC-006 / TC-007 / TC-023。ChatGPT 只处理已选模型，移除内置目录和启动默认型号。GPT-6.3 Astra 增加持续模式入口，旧版受管默认档位按条件迁移；天才搭档可读写已选型号的能力覆盖。[模型及官方核对](../dynamic-codex-models.zh-CN.md) · [增强启动](codex-startup-repair.md#增强启动与-persistent-modev1073) · [交付记录](../releases/v1.0.73.md)

V1.0.72 · TC-006 / TC-007。未初始化 ChatGPT 或恢复配置后，启动 Hub 会自动还原 `CODEX_API_BASE_URL` 原值，或移除旧版留下的 Hub 地址。 [使用说明](codex-startup-repair.md#hub-启动时同步-chatgpt-地址) · [交付记录](../releases/v1.0.72.md)

V1.0.70 · TC-002 / TC-006 / TC-018 / TC-027。ChatGPT 接入设置支持修改当前配置的上下文大小和自动压缩阈值。WorkBuddy 模型增加上下文大小，新建预填 272000 token 或已知较小的天工来源上限。小程序源码补齐连接码和 iPhone 风格界面。桌面构建与实机状态见交付记录。[ChatGPT](../dynamic-codex-models.zh-CN.md#codex-上下文设置v1070) · [WorkBuddy](../workbuddy.md#设置上下文大小) · [小程序](wechat-mini.md) · [V1.0.70](../releases/v1.0.70.md)

V1.0.69 · TC-007 / TC-009 / TC-019。更新自动检查改为每次启动后一次。API 密钥导入完整成功后关闭窗口，主窗口显示 3 秒悬浮提醒，新建且取得模型的渠道默认启用。Windows 本地测试包已完成，待用户验收。[正式版更新](desktop-and-packaging.md#hub-正式版更新) · [导入反馈与默认启用](../hub-external-import.md#导入完成反馈与默认启用v1069) · [本批交付](../releases/v1.0.69.md)。

V1.0.68 · TC-016 / TC-018。返回客户端的「新建模型」草稿后，模型下拉跟随已保存的渠道目录，保留仍可用的选择及草稿参数。[客户端适配](desktop-client-adapters.md#新建模型草稿跟随渠道更新v1068) · [正式版交付](../releases/v1.0.68.md)。

V1.0.67 · TC-007：Hub 自动检查 GitHub 正式版，也可从「帮助」手动检查。经用户确认下载并校验安装包，Windows 再退出并打开 MSI，macOS 打开 DMG。[Hub 正式版更新](desktop-and-packaging.md#hub-正式版更新) · [Windows 测试交付](../releases/v1.0.67.md)

V1.0.66 · TC-026：XshellB-MCP 支持按完整命令登记项目巡检，可选择自动同意或逐次询问。「复制验证指令」用于在本机 Agent 确认是否已加载工具并读到目标标签页。[接入与权限](xshellb-mcp.md#配置客户端并验证) · [Windows 测试交付](../releases/v1.0.66.md)

V1.0.66 · TC-006：ChatGPT / Codex 模型页移除「同步渠道模型」，仍可按渠道勾选、获取远端模型列表和保存。[模型页操作](../dynamic-codex-models.zh-CN.md#当前行为模型列表与渠道)

V1.0.66 · TC-019：天才小分队「API 密钥」等原生列表完成建列后才按窗口宽度布局，修正触发 macOS 调试弹窗的问题。已纳入 Windows 测试包，macOS 待构建与实机验收。[账户专题](tiancai-squad-account.md#macos-小分队列表切换未发布)

V1.0.65 将 Windows 增强启动提示中的操作改为「完全退出 ChatGPT」，退出结果可按编号导出。[使用说明](codex-startup-repair.md)

V1.0.64 的微信小程序允许输入手机连接码或扫码，目标电脑确认后才能打开会话。[手机配对](wechat-mini.md) · [联调交付](../releases/v1.0.64.md)

V1.0.63 的 Windows「增强启动」可以在客户端已运行或本地 CDP 端口启动超时时重启 ChatGPT，并按诊断编号导出前后台窗口状态。[使用说明](codex-startup-repair.md) · [交付与验收](../releases/v1.0.63.md)

2026-11-25 微信小程序精简说明和按钮，设备、会话和小分队统一为 iPhone 风格分组布局。[小程序界面与测试](wechat-mini.md#界面账户与验收)

V1.0.62 修复 Windows 主窗口标题栏方框的鼠标操作，单击可最大化或还原。[标题栏](../development/desktop-visual-system.md) · [交付与验收](../releases/v1.0.62.md)

V1.0.61 修正 ChatGPT / Codex 的会话移动确认、历史项目恢复和空模型清单的首次保存。三个入口与验收见[本次交付](../releases/v1.0.61.md)。

V1.0.60 的桌面设置按外观、启动、网络和客户端分组，可选择当前 Windows 用户登录时打开 Hub。天才搭档提供五类操作与故障帮助，搭档页面也可离线查看。[桌面设置](../development/desktop-visual-system.md) · [开机启动](desktop-and-packaging.md) · [搭档问答](genius-buddy.md)

TC-007 自 V1.0.59 起，Windows 文件占用页默认“关闭应用程序并继续安装”，正常退出超时后允许结束占用，安装后不自动重开 Hub；成功页仅主动点击“打开”才启动。[行为与回退](desktop-and-packaging.md#v1059-windows-升级时关闭-hub) · [本批验收](../releases/v1.0.59.md)

TC-025／027 自 V1.0.58 起，将思考过程、工具执行、文件变更、产物四项勾选统一放到会话所在电脑（发送端）Hub「远程连接 → 设置 → 显示内容（本机发送）」。A 查看 B 的会话由 B 控制，网页与小程序逐条跟随发送端设置，旧本端偏好不再使用。[设置保存](remote-network.md) · [测试路径](../releases/v1.0.58.md)

TC-025 自 V1.0.57 起可在远程网页点正文链接、文件卡上的下载按钮或「查看产物」清单，以原文件名保存目标电脑上的会话文件。旧会话也可找回仍在工作目录下指定交付位置的文件。[网页下载](remote-web.md) · [会话文件关联](remote-sessions.md)

TC-025／027 自 V1.0.56 起按可读文字显示 Codex 桌面批注与填答。网页及小程序共用目标 Hub 的[会话适配](remote-sessions.md)。

- TC-025 远程会话由目标 Hub 统一选择实时思考摘要、工具执行、文件变更和产物，网页及手机跟随，生成文件可在产物清单手动下载，历史分页沿用原有显示。[网页专题](remote-web.md)
- TC-027 微信小程序复用目标端会话，手机配对与小分队财务分开授权。手机自有界面沿用 iPhone 设计。注册和联调进度见[小程序专题](wechat-mini.md)。

2026-11-19 **TC-025／026 · V1.0.53**：[远程网页](remote-web.md)与[目标端](remote-sessions.md)配合隐藏过程卡片，识别原生待确认请求；[XshellB-MCP](xshellb-mcp.md) 支持批量填写巡检权限，修复功能区有多个同名「脚本」项时无法启动。

2026-11-19 **TC-025／026 · V1.0.52**：[远程网页](remote-web.md) 不再显示工具执行、思考过程和文件变更卡片；[XshellB-MCP](xshellb-mcp.md) 的「启动脚本」可自动替换所选标签页的旧脚本。

2026-11-19 **TC-026 · V1.0.51**：[XshellB-MCP](xshellb-mcp.md) 优先识别实时脚本菜单，列出已接入标签页，提供逐条巡检权限和可协商的客户端确认。

2026-11-19 **TC-026 · V1.0.50**：[XshellB-MCP](xshellb-mcp.md) 支持预先同意内置巡检，免去逐条确认，取消后下一条恢复。

2026-11-19 **TC-025／026 · V1.0.49**：[远程网页](remote-web.md) 首屏、目录和跨设备传输减负；[远程连接](remote-connection.md) 采用三个页签、区分发送和等待授权；[XshellB-MCP](xshellb-mcp.md) 匹配主窗口所拥有的核心子进程文件框。见[测试说明](../releases/v1.0.49.md)。

2026-11-19 **TC-025／026 · V1.0.48**：[远程连接](remote-connection.md)记住设备授权，支持删除离线设备；[网页历史](remote-web.md)向上滚动分批读取；[XshellB-MCP](xshellb-mcp.md)直接接入所选标签页。见[验收说明](../releases/v1.0.48.md)。

2026-11-19 **TC-026 · V1.0.47**：[XshellB-MCP](xshellb-mcp.md) 支持没有传统 Windows 菜单的 Xshell 8，可复制脚本路径。见[本机菜单核对与试用说明](../releases/v1.0.47.md)。

2026-11-19 **TC-025／026 · V1.0.46**：[远程网页](remote-web.md)切回标签时恢复原会话；[XshellB-MCP](xshellb-mcp.md) 首次纳入同一份 [Windows 测试包](../releases/v1.0.46.md)。V1.0.45 的构建未包含 Xshell。

2026-11-19 **TC-023／025 · V1.0.45**：[远程连接](remote-connection.md)改进本机网页、新会话和历史读取、目标端授权及工作目录选择；[桌面外壳](../development/desktop-visual-system.md)改为右下角悬浮入口与贴边滚动。见[测试交付](../releases/v1.0.45.md)。

2026-11-19 **TC-026 · XshellB-MCP**：[XshellB-MCP](xshellb-mcp.md) 内置本机桥接，支持配置 ChatGPT / Codex、WorkBuddy、ZCode；由用户选择 Xshell 8 窗口与已登录标签页，确认接入及只读命令。Windows 实机待验收。

2026-11-19 **V1.0.44 · 桌面导航精简**：天才小分队归入工作空间、请求日志归入共用能力；顶栏移除前进、返回、快捷分组与问号。概览入口与服务状态见[视觉专题](../development/desktop-visual-system.md)及[本地交付](../releases/v1.0.44.md)。

2026-11-19 **V1.0.43 · 桌面工作空间**：新[原生导航与概览](../development/desktop-visual-system.md)、[模型和会话多选](codex-repair-center.md)、[操作提示](../development/operation-feedback.md)及[搭档浮窗](genius-buddy.md)纳入同一份 [Windows 测试交付](../releases/v1.0.43.md)。

2026-11-19 **TC-006／007 · V1.0.42**：[检查与修复中心](codex-repair-center.md)把项目勾选操作与[撤销修复](codex-partial-project-recovery.md)分开；撤销展示同一批次的项目与会话影响。[Windows 验收](../releases/v1.0.42.md)。

2026-11-19 **TC-006／007 · V1.0.41**：[项目恢复](codex-partial-project-recovery.md)在手动重建的同目录项目下，支持逐条选回标记为“无项目”的当前用户会话。默认不选，支持撤销。[Windows 验收](../releases/v1.0.41.md)。

2026-11-19 **TC-006／007 · V1.0.40**：[部分侧栏项目恢复](codex-partial-project-recovery.md)覆盖仅找回部分卡片、尚未手动移入任何会话的情况。按目录找回有证据的缺失项目；未记录账号的旧会话默认不动。[Windows 测试与交付](../releases/v1.0.40.md)。

2026-11-19 **TC-006／007 · V1.0.39**：[Codex 历史恢复](codex-history-recovery.md)覆盖项目清单已被用户手动重建的情况，按已核实项目根目录补回未归属会话；有手动归入的样本时可重连同根不可见旧项目，保留现有手动归属及其他账户数据。Windows 本地测试与验收见 [V1.0.39](../releases/v1.0.39.md)。

2026-11-18 **TC-002／006／007 · V1.0.38**：[ChatGPT 模型页](../dynamic-codex-models.zh-CN.md)改为从渠道勾选模型，保留旧清单；初始化处理 CC Switch 的已知目录引用。[请求日志](../ai-gateway-request-log-detail-patch.zh-CN.md)区分 WorkBuddy 客户端条目和模型。[交付与验收](../releases/v1.0.38.md)。

2026-11-18 **TC-006／007 · V1.0.37 本地测试**：[Codex 历史恢复](codex-history-recovery.md)支持删除配置后接回有备份记录的原库，检查与修复可核对项目归属数量。操作及验收见 [V37](../releases/v1.0.37.md)。

2026-11-18 **TC-006／016／018／023 · V1.0.36 本地测试**：本批 ChatGPT / Codex 聊天模型、分批导入和生图设置的范围与验收步骤集中见 [V36 交付](../releases/v1.0.36.md)。

2026-11-18 **TC-006 · 未发布**：[ChatGPT / Codex 默认生图模型](../ai-gateway-image-generation-5.5-5.6.zh-CN.md)可独立选择渠道提供的图片型号或别名。独立生图、改图及托管图片工具按请求类型应用；不修改聊天模型，不新建渠道，旧配置默认沿用客户端。

2026-11-18 **TC-006／016／018／023 · 未发布**：普通 ChatGPT / Codex 配置仅维护客户端模型 ID；模型页、搭档及小分队导入不再创建渠道副本，同名 ID 在请求时自动匹配。升级自动沿用旧版内置勾选、顺序和空列表；旧别名及宿主分享保留。原生菜单免重启刷新的 Windows 核对与待验边界见[模型专题](../dynamic-codex-models.zh-CN.md)。

2026-11-17 **TC-014 V1.0.35 诊断测试交付**：[Dumpling MCP](nvwa-mcp.md) 保留本机桥 502 后的具体原因，认证／MCP 遵循 Hub 出站设置，默认记录接入／检测阶段。Windows GUI／release、50 项回归及唯一 MSI `180134` 的版本／升级／5 项载荷核验通过，产品源码本地提交 `6e75ed4`，推送遇网络失败；[交付与复现](../releases/v1.0.35.md)。现场根因与 macOS 待验，不触发 Actions／标签／Release，旧包不改名。

2026-11-17 **TC-025 V1.0.34 内置组网**：基于 EasyTier v2.6.4 核心源码内置并保留可二开入口，移除用户侧下载、安装及组件准备确认；Hub 管理独立网络运行域，沿用已有配对／网络资料，保留 TCP／UDP、AES-GCM、无 TUN 用户态转发和双链访问控制。网络库／完整 GUI、91 项不同定向回归及 Windows 依赖树通过，release／唯一 MSI `095734` 已核验、源码 `f6c4b35` 已推送。包身份及实机待验见[V34](../releases/v1.0.34.md)；维护见[组网](remote-network.md)和[远程连接](remote-connection.md)，不触发 Actions／标签／Release。

2026-11-16 **V1.0.33 天工 Work 1.1.0 适配（TC-011/012/022/024/025）**：根据新版实际资源和官方清单，补本地 AI Gateway 主进程／renderer 账号、任务／项目归属迁移与撤销、独立目录、模型显示／预算、协助 IPC、会话版本与子运行隔离。安装布局、分享和 MCP 原接口继续复用；云端智能体仍按真实账号使用。266 项不同 Rust、86 项 Node、16 项静态合同、Windows GUI／release 与唯一 MSI `143320` 核验通过，源码本地提交 `c9dd09a`，推送连接重置。见[当前核对](tiangong-work-compatibility-assessment.md)和[V33 交付](../releases/v1.0.33.md)；Windows 实机及 macOS 待验，未触发 Actions／标签／Release。

2026-11-15 **TC-025 远程连接首版**：[远程连接](remote-connection.md) 将设备组网、配对及 Codex／天工原会话网页入口纳入 Hub；默认关闭，确认后准备组件。源码集成、Windows GUI 检查、105 项不同 Rust 和 25 项网页离线测试通过；1.0.32 Windows release 与唯一 MSI `20261116-131913` 的版本／升级及 5 项内嵌载荷核验通过，包身份见 [V32 交付](../releases/v1.0.32.md)。双机和 macOS 构建／实机待验，不触发 Actions、标签或 Release。

2026-11-12 **V1.0.31 已提交并启动发布（TC-024）**：[天工 AI Gateway 本地账号与会话历史](tiangong-session-history.md) 贯通新建／列表／恢复与记忆，支持选中迁入和恢复原归属；累计 WorkBuddy、搭档等源码 `674f6df` 已推送，`v1.0.31` 标签与 Release 已创建，Windows／macOS Actions 已运行。Windows 本地 GUI／release、61 项不同 Rust、29 项 Node 及唯一 MSI `120156` 核验通过；Actions 最终构建、真实续聊／IM／macOS 与未来新版智能体仍待验证。运行链接和边界见 [V31](../releases/v1.0.31.md)。

2026-11-12 **V1.0.30 测试交付（TC-002/021/023）**：[WorkBuddy 分享](workbuddy-builtin-sharing-assessment.md) 在接入设置持久保留入口，增加授权账号、有效状态、真实积分及刷新；取消勾选只隐藏，分享和模型保留。[搭档](genius-buddy.md) 沿猫娘资格揭示并等待实际打开回执。Windows GUI/release、40 项受影响 Rust 和唯一 MSI `112520` 静态核验通过，真实积分与 macOS 待验；[天工新版归属管理](tiangong-work-compatibility-assessment.md) 仅评估，待尚未发布的新版本资源。身份及待办见 [V30 交付](../releases/v1.0.30.md)，暂不推送。

2026-11-12 **V1.0.29 测试交付（TC-002/018/021/023）**：[WorkBuddy 分享](workbuddy-builtin-sharing-assessment.md) 首次显式授权后由 Hub 独立请求／续期，就绪后可真正退出 WorkBuddy，重启 Hub 后显式启用恢复。目录按主 Agent 过滤及 ID 去重，同名加标识，展示实际积分倍率；[搭档](genius-buddy.md) 先介绍真实可用能力，提供五端官方下载指引。Windows GUI/release、53 项不同 Rust、17 项 Node 和唯一 MSI `103014` 核验通过，详见 [V29 交付](../releases/v1.0.29.md)；真实独立调用、续期与扣费待用户验收，暂不推送。

2026-11-12 **V1.0.28 测试交付（TC-002/018/023）**：修正 [WorkBuddy 分享](workbuddy-builtin-sharing-assessment.md) 的正式包预加载入口；[搭档](genius-buddy.md) 三项性格横向显示，温柔女友补自然初恋感，WorkBuddy／天工 Work 内置分享只允许软萌猫娘触发入口和启停。Windows GUI/release、45 项不同 Rust、6 项 Node 及唯一 MSI `005946` 核验通过；用户确认 V27 两端增强启动可用。本批未提交、未推送，真实 WorkBuddy 连接及 macOS 待验，身份见 [V28 交付](../releases/v1.0.28.md)。

2026-11-12 **V1.0.27 测试交付（TC-002/018/023）**：搭档按用户新版[性格设定](genius-buddy-personalities-draft.md)同步三套模板，设置页改可见的三项单选；ZCode 修共享 CDP 无关通知积压，天工修未登录启动的真实模块识别；新增 [WorkBuddy 内置模型跨端分享](workbuddy-builtin-sharing-assessment.md)，由宿主保管登录凭据。MiniMax 继续共用 API／订阅预设，按相应 Key 使用不同额度。Windows GUI/release、58 项不同 Rust、23 项 Node 和唯一 MSI `001105` 核验通过，产品源码 `67fda53` 已推送；实机和 macOS 待验，详情见 [V27 交付](../releases/v1.0.27.md)。

2026-11-11 **V1.0.26 测试交付（TC-016/018/019/023）**：搭档接入三套已审核性格、完全访问、半宽最大化、结构化追问、专用模型／渠道删除和真实导航回执；天工内置分享移至搭档显式入口。统一倒计时提示，小分队删除可用渠道页签、修首次使用记录布局并移除菜单读取等待窗；追加模块／页签和公共弹窗过渡、提示收放，见[视觉规范](../development/desktop-visual-system.md)；[加载动态](../development/loading-feedback.md) 复用实际读取，快速完成和后台轮询保持安静。ZCode 补登录加载识别和本 Hub 启动连接重试。[WorkBuddy 自带模型分享](workbuddy-builtin-sharing-assessment.md) 本轮仅完成静态评估，未新增分享能力。行为见 [搭档](genius-buddy.md)、[客户端](desktop-client-adapters.md)、[账户](tiancai-squad-account.md)、[反馈](../development/operation-feedback.md)，检查与唯一包见 [V26 交付](../releases/v1.0.26.md)；不沿用历史检查宣称实机通过。 Windows GUI/release、57 项不同 Rust、12 项 Node 和唯一 MSI `230102` 核验通过，产品源码 `eac0ea2` 已推送；实机待用户验收。

V1.0.25 追加：[统一操作反馈](../development/operation-feedback.md) 与导入文案简化；[搭档统计查询](assistant-usage.md) 直接读取当前小分队账户用量、实际扣费及本机请求，回复简短自然。[性格草案](genius-buddy-personalities-draft.md) 按用户最新决定保留干练搭档、软萌猫娘、温柔女友三套，允许自然使用少量 emoji，待用户审核，产品尚无性格开关。Windows GUI/release、31 项 Rust、10 项 Node 和唯一 MSI `210620` 核验通过，源提交 `8c3b3ed` 已推送；包身份与实机待验范围见 [V25 交付](../releases/v1.0.25.md)。

2026-11-11 **TC-016/018/023 V1.0.25 用户反馈修复**：ZCode 首屏脚本发现不再依赖资源计时缓冲区；搭档正文裁切、快捷发送残留和可见滚动条，以及保存后模型/渠道刷新、专用客户端模型名称显示纳入同批。维护入口见 [客户端](desktop-client-adapters.md)、[搭档](genius-buddy.md)、[视觉](../development/desktop-visual-system.md)；实现、必要检查、唯一包和待用户验收状态统一见 [V25 交付](../releases/v1.0.25.md)。

2026-11-11 **TC-011/012/016/018/019/023 V1.0.24 集成**：搭档原生滚轮、Markdown 表格、真实来源解析及客户端副本回读；Codex 模型同步并保留草稿。左栏五端全展示、菜单/对话框动画、小分队统一弹窗与多模型多客户端导入；ZCode 外部模型免登录启动和天工增强启动反馈。行为及回滚见 [搭档](genius-buddy.md)、[客户端](desktop-client-adapters.md)、[天工](gmclaw.md)、[账户](tiancai-squad-account.md) 和 [视觉](../development/desktop-visual-system.md)，检查及唯一测试包见 [V24 交付](../releases/v1.0.24.md)。 Windows GUI/release、45 项不同 Rust、7 项 Node 和真实 Server 5 轮验收通过；唯一 MSI `193313` 已生成并完成静态核验，用户实机和 macOS 仍待验收。

2026-11-11 **TC-016/018/019/023 V1.0.23 搭档流水线与界面精简**：Windows浮层补原生裁剪，同源中文指引要求执行后回读；修正参数范围、身份和导航反馈。隐藏WebStorm/VS Code、增加MiniMax厂商模板，以及当前用户密钥列表选择/创建后用引用配置渠道与指定客户端。GUI测试目标编译和57项定向回归通过；原真实模型7轮/屏幕检查与新增密钥3轮实测分别登记。Windows release及唯一MSI `181709`的版本/升级/六项载荷核验通过，源码已推送`b05775a`，见 [搭档](genius-buddy.md)、[账户](tiancai-squad-account.md)、[客户端](desktop-client-adapters.md)、[V23交付](../releases/v1.0.23.md)。

2026-11-11 **TC-016/023 V1.0.22 搭档对话与浮层修复**：对话改为 Hub 内容区浮层，右下角只留图标、框内无产品标题；修正新版 Server 拒绝旧只读权限字段的问题。GPT 模型与 API 继续来自小分队配置接口，其余配置、目录和会话请求复用 Hub Codex 实现。Windows 编译、46 个不同定向离线用例、唯一 MSI `152228` 及静态核验通过，真实界面/调用和 macOS 待用户验收。细节见 [天才搭档](genius-buddy.md)、[桌面视觉](../development/desktop-visual-system.md)，包身份与验证边界见 [V22 交付](../releases/v1.0.22.md)。

2026-11-11 **TC-011/012/016/023 V1.0.21 天工增强启动与 Server 修复**：右上显式增强启动，使用已保存的外部模型初始化本地工作区，官方登录失效后保留外部对话；接入设置保留普通启动，旧启动 API 和 `/tg` 不切换模式。搭档共享 Server 修复失效来源路径、桌面/新版 npm 发现及缺少时的安装提醒；确认后准备，取消不下载。实现与回滚见 [天工模型](gmclaw.md#外部模型免登录增强启动v1021)、[天才搭档](genius-buddy.md)，最终检查和唯一包见 [V21 交付](../releases/v1.0.21.md)。DeepSeek V1.0.20 模型修复已有本次用户通过反馈，其他客户端配置格式及专用 writer 保持，实机验收按各端分别登记。

2026-11-11 **TC-016/018/019 V1.0.20 统一测试交付**：Harness 补桌面 Profile、原生参数及旧设置导入识别，修正模型不可见和长期“待核对”；客户端与账户高频执行改原位置反馈。详见 [客户端适配](desktop-client-adapters.md#harness-模型不可见与待核对修正未发布)、[视觉规范](../development/desktop-visual-system.md) 和 [账户专题](tiancai-squad-account.md)；本批 14 项不同离线用例及 GUI 测试目标编译通过，Windows release、唯一 MSI 和静态核验结果见 [V20 交付](../releases/v1.0.20.md)。真实客户端及 macOS 待用户验收；天工外部模型免登录增强启动仍为评估。

2026-11-11 **TC-016/018 V1.0.19 Harness 状态与四端启动修正**：修复带空格的 Harness 主进程漏报，并参考 Magpie 补齐四端共用的 Windows 安装登记发现；VS Code 启动复用便携/产品身份/版本/Scoop 解析，ZCode/WebStorm 补已登记的自定义目录。Harness 模型导入后直接启动，不增加登录前提。离线编译及 32 个不同定向用例通过，四端核对、许可、兼容见 [客户端适配](desktop-client-adapters.md#deepseek-harness-状态与四端启动修正)。唯一新 Windows MSI `113557` 已生成，release、版本/升级及六项载荷核验通过，见 [V19 交付](../releases/v1.0.19.md)；旧 V1.0.18 包保留，真实客户端及 macOS 待用户验收。

2026-11-11 当前开发 **TC-023 天才搭档与共享 Server**：独立助手模块、临时对话及 Hub 配置工具；运行端与天工协助共享，明确确认后准备，两项停用后可以移除 Hub 自管安装。通用 Skill/MCP 管理隐藏，Dumpling-MCP 独立。小分队仅新增单配置 GET，Hub 直连普通模型 API，工具及 Server 摘要内置。同步适配新版 ChatGPT Ultra/Fast 和两处 Node REPL 资源形状，逐项审计见 [修复中心](codex-repair-center.md)。Windows GUI 测试目标编译及 77 个不同 Rust 定向用例通过，准确范围和 Node 检查见 [实现专题](genius-buddy.md)；服务端另见 [接口契约](../contracts/assistant-server.md)。本批 V1.0.18 唯一 Windows MSI 已生成，release 与静态核验通过，见 [V18 交付](../releases/v1.0.18.md)；真实客户端及 macOS 待用户验收，不沿用 V1.0.17 的历史验收结果。

2026-11-10 当前 **V1.0.17 统一测试交付（TC-022/016）**：用户确认 V1.0.16 天工协助 MCP 已实际调通。本批实现缺 CLI 时自动准备并持久复用、协助后台完全访问选项，以及概览/日志的“协助处理 MCP”来源。104 项定向离线回归、两个示例编译、Windows release 和唯一新 MSI `232744` 静态核验通过；源码及准确包身份见 [本批交付](../releases/v1.0.17.md)。真实首次下载、权限/模型连线及 macOS 待用户验收，未提交、推送或发布；历史结果保留原版本归属。

2026-11-10 当前 **V1.0.16 统一交付（TC-016/019/022/017）**：汇总旧菜单移除、主题日历、密钥今日/近30天实际扣费，以及 CLI 定位/运行缓存/系统错误反馈、MCP 定时升级与删除/移除同步。共同源码已完成必要回归和 Windows release 构建，唯一新包 `220951` 及静态核验完成，具体结果见 [本批交付](../releases/v1.0.16.md)，历史定向数字不累加。长期协作见 [共同规则](../../AGENTS.md) 及 [角色与统一管理流程](../development/documentation.md#统一会话协作与测试打包)。全部累计有效开发及本轮整理已按授权提交并推送至 GitHub `main`（`4f3e3a0`），详见 [清理记录](../development/repository-cleanup.md)。真实客户端、账户、Windows 实机及 macOS 待用户验收，未触发 Actions、标签或正式发布；下方各阶段“未提交”等状态保留当时事实。

2026-11-10 **V1.0.16 TC-022/017本轮修正**：[本机协助](tiangong-local-assistance.md)明确Codex CLI、调整自动发现与商店包运行缓存、保留系统错误码/恢复入口；受管目录每15秒核对，外部删除/停用同步，Hub停用移除归属匹配的连接。[普通资源](desktop-capability-management.md)增加端内移除及确认缺失后的使用记录清理。本任务开发就绪，GUI测试目标编译及68项定向离线检查通过；保留其他开发，定向检查与最终集成分开；统一打包，本会话不产独立MSI，实际CLI/天工及macOS待用户验收。

2026-11-10 **V1.0.16 本轮TC-016/019**：移除顶部旧菜单、帮助保留诊断；账户/组织主题日历保留今天默认和校验；密钥按站点批量接口显示今日/近30天已用及独立限额，失败不伪零。见 [视觉](../development/desktop-visual-system.md)、[账户](tiancai-squad-account.md)、[V16交付](../releases/v1.0.16.md)。无配置迁移或站点部署，TC-022及原开发保留，真实业务待用户验收。

2026-11-10 当前 V1.0.16 修正 **TC-022 本机协助**：[现行行为](tiangong-local-assistance.md)。针对用户缺少context_ref的反馈，补齐任务目录、参数和mcp_call示例及可定位状态；新增思考强度，支持时默认xhigh，首轮/追问固定。独立后台、全部交互回天工、单次人类审批及独立记录清理保持；真实端到端待用户验收。TC-001～021和全部未提交开发保持。构建/离线/MSI见 [交付](../releases/v1.0.16.md)。

2026-11-10（北京时间）方案评估：[天工 Work 调用本机 Codex 协助](tiangong-local-assistance-assessment.md)，关联 TC-012/017/016。首期按用户要求在处理过程中自动调用，Hub MCP + 常驻协作规则 + 独立任务执行，不要求点名/手动选 Skill；本页既有已实现能力不扩大，本轮未改产品或版本。

2026-11-10（北京时间）当前 **V1.0.16** 增补参数及模型清单：天工内置来源是上下文/生成/流式/超时权威，普通来源仍跨端独立；个人登录可选，随机身份仅用户主动测试；Codex unary 文本摘要兼容保留明确 v2 限制。ChatGPT 左清单/右渠道候选统一，获取不自动全选，删除经保存生效，再分享恢复原别名。行为及回滚见 [天工模型](tiangong-builtin-models.md)、[动态目录](../dynamic-codex-models.zh-CN.md)，最终构建、离线及新包身份见 [V1.0.16](../releases/v1.0.16.md)。保留全部原开发和旧包；真实客户端/调用/压缩及 macOS 待用户验收，未推送或发布。

维护：2026-11-10（UTC）。上一轮 **V1.0.15** 新增 TC-021，保留 TC-001～020 和全部未提交开发；当前实现、授权限制及回滚见 [天工内置模型](tiangong-builtin-models.md)，构建/测试/包身份见 [本版交付](../releases/v1.0.15.md)。下方 V1.0.14 状态为原版本记录。


维护：2026-11-10（UTC）。上一轮修复版本 **V1.0.14**；唯一 main 未提交，保留 v13 及 TC-001～020。修正统计日期选中、模型草稿默认强度及 OpenAI 流式偏好；小分队日历、活动正文、价格比较和购买布局按反馈调整。配置路径、独立条目和事务保护保持。实现边界见 [桌面视觉规范](../development/desktop-visual-system.md)，验证和包身份见 [V1.0.14](../releases/v1.0.14.md)。真实客户端、账户/支付、Windows 实际缩放和 macOS 待用户验收，未推送或发布。

TC-017/018/020 本轮维护定位：`desktop/targets/paths.rs`、`targets.rs`、`models.rs`、`mcp.rs`、`harness_models.rs`、`workbuddy_config.rs`。路径识别不写用户配置；原三端专用服务和 WebStorm 双模式保留。旧记录新增字段缺省兼容，旧错误位置及历史包不自动删除。

TC-016 视觉呈现共用基线：页面间距/表面/字体/控件见 [桌面视觉规范](../development/desktop-visual-system.md)；V1.0.14 区分统计选中与键盘焦点，TC-018 新建模型明确默认强度与上游流式偏好，TC-019 默认今天的日历、活动正文、价格对比和充值布局见对应专题。组织用量分布/清账规则入口移除，组织预存充值直达原操作。本轮验证及边界见 [V1.0.14](../releases/v1.0.14.md)。

| 编号 | 功能 | 当前实现与边界 | 专题 |
| --- | --- | --- | --- |
| TC-031 | ChatGPT / Codex 显示预测消息 | 增强启动后按需采样当前会话。模型、渠道与强度默认跟随，可独立指定。按 Tab 填入草稿。V1.1.22 由原生查询和编辑器管理建议，切回同轮可恢复有效结果。 | [使用与数据范围](codex-predictions.md) · [测试交付](../releases/v1.1.22.md) |
| TC-030 | ChatGPT / Codex 客户端管理 | 显示平台、来源和版本；单击安装或更新，按本机版本确认完成。支持导入官方包、核对和修复国产桌面 DEB 依赖、Windows 桌面版原位回退。V1.1.6 起，Hub 直接下载的包可在重试时续传。 | [操作与实现](client-management.md) · [V1.1.6 交付记录](../releases/v1.1.6.md) |
| TC-029 | 银河麒麟与统信 UOS 桌面 | V1.1.0 已提供 V10 / V20 的 amd64、arm64 四个试用 DEB。V1.1.1 可手动检查 Hub 更新，安装或升级客户端，并通过 APT 预检和补装 ChatGPT 依赖，实机安装待验。 | [平台和配置](kylin-uos.md) · [首批发布](../releases/v1.1.0.md) |
| TC-028 | AI 协作工作台（V1.0.88 已移除） | 旧项目不再加载或派发，保留数据库、工作目录、成果与原生会话。V1.0.74 至 V1.0.82 的操作说明仅适用于旧版。 | [移除与回退](ai-collaboration.md#移除后的数据与回退) · [旧版资料与成果](collaboration-library.md) · [现有远程会话](remote-sessions.md) |
| TC-026 | XshellB-MCP | Windows 侧栏「聊天接入」上方；为 ChatGPT / Codex、WorkBuddy、ZCode 接入所选 Xshell 8 标签页，可用 Agent 列出标签页验证接入。支持逐条登记自定义巡检及客户端内确认，默认不写入客户端、不预先自动同意 | [XshellB-MCP](xshellb-mcp.md) |
| TC-025 | Hub 远程连接与浏览器会话 | Codex／天工、Windows／macOS；默认关闭、确认准备、双向设备配对、隔离会话服务和两套网页布局。浏览器续读原会话，附件独立保留；Windows 本地测试包按 V32 单独登记，双机和 macOS 待验 | [远程连接](remote-connection.md)、[网络](remote-network.md)、[会话](remote-sessions.md)、[网页](remote-web.md) |
| TC-024 | 天工 AI Gateway 本地账号与会话历史 | V31 增强工作区和新 IM 会话统一使用 `ai-gateway`；接入设置支持只读列表、多选迁入及恢复原归属，旧历史不自动迁移。调整时要求天工完全退出和 IM 释放会话，保留任务、模型、正文及迁移后上下文。当前适配已知 1.0.4，未来新版智能体待验 | [天工会话历史](tiangong-session-history.md) |
| TC-023 | 天才搭档与共享 Server | V26 半宽最大化、点阵与等待省略号、短句实际测宽。默认停用；独立模块、右下角纯对话图标和 Hub 内临时对话浮层，框内无产品标题；经小分队登录取得单 GET 配置中的模型/API，配置与能力目录复用 Hub Codex 流程。内置指引要求先读、执行、回读，配置工具复用原保存接口；V26 接入三套性格、完全访问、选择填写追问、专用模型删除及实际导航回执，默认删除一次确认，完全访问后直接处理；外部凭据走本机表单，当前小分队密钥可脱敏列表选择或按要求创建，以引用准备并配置渠道/客户端。工具/摘要内置，不增专用推理/压缩接口。天工与搭档共用品牌运行包，确认后准备，均停用后可移除自管安装；真正退出清理临时内容，保留运行包/保存配置。V23配置及密钥流程有隔离真实模型验收，实际客户端加载、计费和macOS待验收 | [天才搭档](genius-buddy.md)、[配置契约](../contracts/assistant-server.md) |
| TC-022 | 天工自动本机协助 | 默认关闭、只读；接入设置唯一入口，共享“天才搭档 Server”并取消静默下载安装，未就绪需用户明确确认准备。临时任务按停止/明确清理/真正退出管理，不再五分钟自动删除。完全访问默认关闭，显式开启后免后台权限审批；只分析任务仍只读，权限及原模型来源独立。概览/日志保留“协助处理 MCP”。用户确认 V16 已调通，新共享运行端和退出行为待实机验收 | [本机协助](tiangong-local-assistance.md)、[天才搭档](genius-buddy.md) |
| TC-021 | 天工登录与内置模型分享 | 内置分享首次入口隐藏，仅软萌猫娘明确打开及启停／分享，完全访问不覆盖；切换性格保留已有分享。V30 WorkBuddy 接入设置持久保留已打开入口，显示授权账号、有效状态、真实积分及按需刷新；取消勾选只隐藏，授权和模型保留。独立授权系统保护存储，就绪后可真正退出宿主，重启显式启用恢复；用户已反馈 V29 独立分享可用，新积分与授权界面待验。主 Agent 目录按 ID 去重、同名区别、显示真实积分倍率；未知值不估算。天工原生登录及既有能力保持，macOS 未验 | [天工内置模型](tiangong-builtin-models.md)、[WorkBuddy 分享](workbuddy-builtin-sharing-assessment.md)、[V30 交付](../releases/v1.0.30.md) |
| TC-016 | 桌面导航、状态与用量 | V1.0.17 协助 MCP 按真实请求连接实际模型/渠道；日志详情、来源筛选及用量统一显示“协助处理 MCP”，响应结束/取消退流。V1.0.7通用/Dumpling MCP仅在观测到实际调用后出现，配置不触发节点；运行图自适应、结束延迟暗淡、重进清理；统一近7天默认值，日期选中用强调边框、焦点用独立标识；短选择器收窄，滚动虚拟尺寸允许随内容缩小。保留普通窗口、二级返回、展开冻结侧栏、统计短窗切换、筛选/悬浮/下钻及真实活动 V1.0.11 统一模型底部操作和按端字段。V1.0.16 Windows 一体化顶部，移除旧菜单条；设置保留主题/网络，帮助保留诊断，日期改主题日历。原生命中/窗口命令及浅深主题保持，底部不重复状态条。 | [整体](desktop-ui-redesign.md)、[主题](../gui-theme.zh-CN.md)、[盘点](desktop-ui-inventory.md) |
| TC-017 | Skill/MCP 后台与独立 Dumpling | 本轮隐藏通用管理、Skill广场、客户端相关页签/卡片/跳转及恢复入口；既有配置、writer、使用记录和后台协议保留。Dumpling-MCP 改为独立一级入口，天工协助仅在接入设置管理。旧版管理功能留作维护实现，隐藏不视为删除配置 | [管理规格](desktop-capability-management.md)、[Dumpling](nvwa-mcp.md)、[天才搭档](genius-buddy.md) |
| TC-018 | 七端与独立模型复用 | V1.0.10 在已有列表末尾加入唯一“新建模型”草稿，旧两端直接原完整参数表单，Codex 已有可见模型与新建项同列，新四端保留参数编辑；保存才写，切换保留原始输入与原 revision。显式重读才更新基线，放弃不回填；最小窗完整字段检查。统一接入设置、Codex 只保存模型 ID，由网关自动选路；其他端的显式复制/同步及条目隔离保持。Cursor 暂缓，无 Gemini 入站承诺 | [客户端适配](desktop-client-adapters.md)、[Codex模型](../dynamic-codex-models.zh-CN.md) |
| TC-019 | 天才小分队原生账户 | V1.1.18 账户和密钥分阶段显示，组织分页列表按条件复用 15 秒。V26 移除可用渠道导航，修使用记录首次留白，菜单请求异步执行，取消短请求等待窗口；表单关闭／切号／切页后丢弃旧后续动作。金额只换人民币标识、数字原样，取消显示汇率请求；财务分转元与付款报价合同保留。成员查看和编辑同窗，批量选择可搜索，组织 10 分区，移除部门预算/设置预算/预算方式/提醒/可用分组/分组授权/用量报告。分配区分配置与本期，挂账区分已出账待清和未出账累计，预存独立；缺数据不伪零。原权限/财务/订单、页内购买/兜底、个人资料页内退出、连接复用、菜单精简与导入修复保持；浏览器接续仍需站点接口，未修改或部署站点，真实业务待验收 V1.0.16 移除模型广场，可用渠道归入账户；主题日历默认今天；密钥读取今日/近30天实际扣费及独立限额，缺失不伪零；恢复会话和失败重试保持。 | [账户](tiancai-squad-account.md)、[站点补丁](../../integrations/tiancai-squad-browser/README.md) |
| TC-020 | WebStorm 双模式 | AI Assistant Java 辅助插件通过 IDE API/PasswordSafe 读写；Air/ACP 显式安装固定 OpenCode 1.2.21，哈希核验及原生配置。Java 合同测试不等于真实 IDE 加载通过，SDK 兼容限定262系列 | [客户端适配](desktop-client-adapters.md)、[实施](../development/v1-implementation.md) |

## 原型评审及既有版本沿革（历史）

下方“未实施到产品”仅描述当时评估阶段；现行代码与范围以上表及 V1 交付为准。

## 桌面整体重构评估（未实施到产品）

2026-11-08（原评审 2026-11-07）：基于 `0.4.30-13` 未提交 main 工作区形成 [整体方案](desktop-ui-redesign.md)、[盘点](desktop-ui-inventory.md) 与 [第三稿合成原型](../mockups/desktop-ui-review/README.md)。推荐沿用 wxDragon；此处登记评估状态，不将规划列为已实现 TC 功能。

新增规划 [天才小分队账号模块](tiancai-squad-account.md)：基于用户提供的本机 Vue/Go 源码核对菜单、六项组织权限、功能开关、精简与充值订阅模式、资金优先级及原导入 v1。一级入口与七组页内功能已有合成原型；组织内部深层管理、账户安全和交易只示入口。推荐局部 wxWebView + 站点共享布局，登录/权限/账单复用原视图；API 密钥接现有单次导入，配置默认、专用副本及保存保护不改，本机用量不反算账单。当前产品未启用 WebView，尚无真实登录、组织修改或付款；站点源码只读未改。

按 [参考研究](desktop-ui-research.md) 与用户决定，运行状态第一、使用统计第二；输入/输出分列、缓存归入输入，实际日志保持。活动图谱客户端 → Hub → 进行中模型 → 对应渠道，无活动端仅 Hub；精确路由请求集合与渠道配置可直达。同名专用身份不合并。客户端标题显示短状态，正文改六节点图，模型/执行/聊天及扩展的证据仍独立。

我的模型只管理模型与来源，添加及各端独立调整在客户端页，来源变化选择同步。模型保存和 [Skill/MCP 管理](desktop-capability-management.md) 直接按目标使用，普通界面不要求经过收藏、写入、加载、调用检查；这些是真实适配器的内部职责，原型只用合成内存演示。来源表单依现有八类厂商，聊天入口叫聊天接入，Dumpling 原认证与一次连接并检测保持。

新增 [多客户端与外部模型适配规格](desktop-client-adapters.md)，记录 Magpie 固定提交的 74 名声明名单、重点客户端原生配置、外部协议转换与 Hub 缺口；形成 discover/read/capabilities/set_use/plan/apply/restore 建议合同及回归组，供原型确认后正式 Rust 实施。现有 Chat 旧 WorkBuddy 入口不能给新端通用复用，Messages/Gemini 客户端入站尚未实现。

本轮按用户继续细化：默认三端位置固定，访问已列端不重排，新增端只替换最久未用位置；“⋯”在第三端下方，展开后标题右侧收起。客户端选择为每行 2–4 个小图标，最大宽 124/最小高 84 CSS px；成功才点亮且使用端排前，失败保留旧状态/顺序，网格排序不改变左栏。运行图整行列标题移除。首批按用户指定研究 Cursor、VS Code、DeepSeek Harness、ZCode、WorkBuddy，详见 [适配规格](desktop-client-adapters.md#5-首批五类客户端的研究与实施建议)。

本轮 125 组合成检查（原 107 + 账号 18）、138 组原页面、20 组原新增表单、117 组账号页面/子页和原 29 个帮助上下文加 1 个模块帮助通过，静态/原开发及日志保护已核对。第三稿 43 组独立图，另留 7 组第二稿，本轮逐一查看账号模块新增 9 组；前轮 MCP 结果保留原归属；不等于 HTML/原生/真实调用验收。不改产品、版本、配置、包或发布摘要，不构建、提交、推送、发布，v13 开发与 v12 有限反馈保留原归属。

本轮补充：2026-11-08 用户提供天工 Work 与 ChatGPT 截图后，MCP 添加改为默认完整“表单配置”与可编辑“JSON 配置”；远程地址/认证/Headers、本地命令/逐行参数/环境变量/传递变量/工作目录直接显示，两视图共用草稿，JSON 多项明确选择、错误与附加字段保留。目标客户端同窗选择后一次添加并使用，已有配置复用和 Dumpling 环境/NVWA 流程保持。前两轮用途分类及单粘贴框已替代。详见 [管理规格](desktop-capability-management.md)。验证及原开发保护记 `target/ui-mcp-form-json-20261108/`，仍未实施到产品。

2026-11-07 `v0.4.30-13` 本地测试开发：新增 TC-015 大模型地址缺版本恢复；扩展 TC-004，WorkBuddy 的 GPT-6、GPT-5.6 家族与别名可选择、保存和传递 `max`。源码仍为唯一 `main` 的未提交修改，未推送/未发布、用户实机待验收；实际验证和本地包身份见 [v13 交付](../releases/v0.4.30-13.md)。

2026-11-02 `v0.4.30-12` 用户反馈 Windows 本地测试成功且此前报错解决；产品源码 `5466ec2` 已按授权推送至唯一 `main`，Windows/macOS Actions job 均已实际开始，核对时 `in_progress`。347 个产品输入与测试包一致，版本和功能不变；运行链接及本次反馈边界集中见 [v12 交付](../releases/v0.4.30-12.md#2026-11-02-源码已推送与两平台-actions-打包)。未创建标签/Release，下方保留开发阶段，不扩大为所有客户端或 macOS 实机通过。

2026-11-02 `v0.4.30-12` 本地测试开发（TC-014）：移除手工检查、刷新状态、单独上游检测和退出登录入口，配置自动查找核对；客户端选择框紧凑固定宽度，主按钮紧邻，原“更多操作”按钮区替换为“⋯”中的断开当前客户端、撤销上次连接更改和删除当前环境。两种删除范围分别说明，配置路径移入高级设置；首次状态读取失败持续退避重试，成功载入前禁用编辑。确认、备份和后台 API 保留。源码、验证及测试包状态见 [专题](nvwa-mcp.md) 与 [v12 交付](../releases/v0.4.30-12.md)，未推送、未发布、待用户实机验收。

2026-11-02 `v0.4.30-11` 本地测试开发（TC-014）：客户端只保留“连接并检测”主操作，自动核对、确认接入或修复、保存后检测连成一条流程；其他诊断与管理操作默认折叠。已知受管连接可备份修复地址、接入凭据和启用状态，保留兼容的超时、工具选择及额外头；新归属记录按设置含义识别格式变化，仍保留预览后变化和归属冲突保护。实现、回滚和实际验证见 [专题](nvwa-mcp.md) 与 [v11 交付](../releases/v0.4.30-11.md)。未推送、未发布、待用户实机验收。

2026-11-02 `v0.4.30-10` 用户本地试用反馈“可以了”，MCP 摘要和继承的历史恢复/Fast 修复已按授权推送到 GitHub 唯一 `main`（`7c78350`），Windows/macOS Actions job 均已实际开始，核对时 `in_progress`。344 个构建输入核对一致，不新增功能或提升版本；运行身份和验收边界见 [v10 交付](../releases/v0.4.30-10.md#2026-11-02-源码已推送与两平台-actions-打包)。本轮产物上传 Actions artifacts，下方未推送/未发布状态保留开发阶段归属。

2026-11-01 `v0.4.30-10` 本地测试交付（TC-014）：MCP 检测向界面回传模块/工具统计与少量用途示例，避免大参数目录超过管理响应限制；目录读取受限时明确已连通、总数未知，认证和协议失败保持真实失败。完整工具定义先用于天工目录同步，不修改本机授权规则，继承 v9 历史恢复。30 项离线回归、Windows 构建和 MSI 静态核验通过；现行行为见 [Dumpling-MCP](nvwa-mcp.md)，本地包身份及待用户验收范围见 [v10 交付](../releases/v0.4.30-10.md)；当前未推送/未发布。

2026-10-29 `v0.4.30-9` 本地测试开发（TC-006/TC-007）：增强脚本 v25 兼容新版 Fast 认证条件，并在本机历史恢复配置未就绪时按需等待最多 15 秒；分页失败即使已有部分内容也提供实际重试。Fast 开关与历史修复独立，布局未知不阻塞基础启动；不修复尚未确认根因的 EBADF 文件写入异常。详见 [历史恢复](codex-history-recovery.md)、[v9 交付](../releases/v0.4.30-9.md)。当前未推送、未发布，Windows 本地包由用户验收。

2026-10-27 `v0.4.30-8` 已发布源码与 Pre-release：用户初步反馈本地包“暂时没问题”后授权发布，产品源码 `f322634` 已推送到唯一 `main`，完整标签和非草稿 Release 已创建；Windows x64、macOS universal Actions 均已确认 job 开始，按要求停止等待。正式包由 Actions 完成后自动上传，本地 debug MSI 不作为正式分发包；构建结果、安装包及 macOS/完整实机验收仍需分别确认。准确源码和运行链接见 [v8 交付](../releases/v0.4.30-8.md#2026-10-27-源码与-release-已发布两平台-actions-已开始)。

2026-10-22 本地测试阶段 `v0.4.30-8`：已实现天工 Work 主运行收尾/审批、任务模型绑定、默认流式上下文与后台运行/重连保护；WorkBuddy、天工 Work 的页面字段、说明及按钮统一，思考强度并入连接卡片，三页只读/编辑底色统一。Hub 不再提供天工默认模型设置，原配置、渠道及 `/tg` 保留。Windows 编译、162 个不同 Rust 聚焦用例及本地 MSI 静态核验已通过；当时源码未推送、未发布，详见 [v8 交付](../releases/v0.4.30-8.md)、[Work 适配](tiangong-work-compatibility-assessment.md)。

2026-10-20 当前交付：`v0.4.30-7` 的 [13 类修复中心](codex-repair-center.md)、增强脚本 v24 与 [程序路径修复](codex-startup-repair.md) 已提交并推送到 GitHub 唯一 `main`（`3b96fa6`）；Windows x64、macOS universal Actions 均确认 job 开始并停止等待。运行链接、源码和平台边界见 [v7 两平台打包](../releases/v0.4.30-7.md#2026-10-20-源码已推送与两平台-actions-已开始)。没有迁移冲突也能修路径，Windows 当前用户与 Mac 登录会话分别备份、恢复，Hub 保持运行。当前仅生成 Actions artifacts，包结果和实机待确认；[v6 包](../releases/v0.4.30-6.md) 与 v7 本地包保留原身份。下方 v5 的“当前/最新”保留当时事实。

2026-10-20 最新交付：按用户要求，组织设置修复按钮、原生迁移保护及 Commands 对话模式修复已提交到 GitHub 唯一 `main`（`500574c`），版本仍 `0.4.30-5`。Windows x64 与 macOS universal Actions 均已确认 job 开始，按既有要求停止等待；运行链接和准确源码身份见 [本轮打包](../releases/v0.4.30-5.md#2026-10-20-启动修复源码提交与两平台打包已启动)。Hub 内置按钮保持 Hub 打开，仅要求关闭 ChatGPT/Codex，自动定位、备份和验证已知冲突，无需解压、终端或 Python；用法与恢复见 [启动修复](codex-startup-repair.md)。本轮只生成 Actions artifacts，构建结果/正式新包及实机尚待确认；此前本地包、独立脚本和未推送记录保留当时身份，不代表已发布或验收。

2026-10-20 TC-006/TC-007 当前追加（未推送）：初始化、更新配置和每次增强启动前固定 `desktop.conversationDetailMode="STEPS_COMMANDS"`；缺失或其他字符串先备份再修正，正确值的启动预检查不重写，旧模式的运行实例须先退出。新增可选受管模式备份，恢复原值并保留后改；不提供 Work 浏览器账号身份。现行行为见 [对话模式](../dynamic-codex-models.zh-CN.md#初始化与增强启动固定-codex-对话模式)，本轮编译与本地测试包见 [交付](../releases/v0.4.30-5.md#2026-10-20-初始化与增强启动修正对话模式)，Windows/macOS 实机待用户验收；下方 Actions 为此前源码，不含本轮修改。

2026-10-20 TC-006/TC-007 最新构建：用户后续已要求打包，`main` 的 `645f6fd` 对应 Windows / macOS universal Actions 均确认 job 开始，已停止等待。完整运行身份与链接见 [本轮打包](../releases/v0.4.30-5.md#2026-10-20-最新-main-两平台-actions-打包已启动)。版本仍 `0.4.30-5`，仅上传 Actions artifacts，包生成和实机尚待确认；下方源码提交阶段未启动构建的记录保留当时归属。

2026-10-20 TC-006/TC-007 源码已推送：按用户要求，10 月 19 日的增强启动与旧版模型控制兼容修复已提交并推送到唯一 `main`（修复提交 `8745292`），版本保持 `0.4.30-5`。完整身份、编译证据及有限 Fast 实际参数核对见 [本轮交付](../releases/v0.4.30-5.md#2026-10-20-兼容修复源码提交与-fast-参数核对)，参数判读见 [当前专题](../dynamic-codex-models.zh-CN.md#fast-实际请求核对)。本次仅提交源码和文档，没有新建标签、启动 Actions 或发布新包；下方旧阶段未提交 / 未推送与待验收结论保留所属轮次，不能将 MAX 单条链路结果扩展为所有强度或平台通过。

2026-10-19 旧机资源补齐（TC-006/TC-007）：确认 `26.917.51856` 资源使用布尔型 Fast，已兼容其界面与请求结构；旧机及前两份较新资源的 Fast UI/请求、Ultra 均各唯一匹配，静态改写语法通过。原 requirements、返回类型、缓存、模型能力及受管本机范围保留；Fast/Ultra 仍独立可选，缺项继续启动，旧机未知设置结构保持原行为。本轮构建、本地 Windows MSI 与待用户验收见 [交付](../releases/v0.4.30-5.md#2026-10-19-旧版布尔型-fast-结构兼容)，现行规则见 [模型控制选项](../dynamic-codex-models.zh-CN.md#初始化开启-maxultra-与-fast-选项)。版本仍 `0.4.30-5`、唯一 `main`，未推送；下方资料待补状态保留对应历史阶段。

2026-10-19 当前启动策略（TC-006/TC-007）：Fast、Ultra 与设置入口按能力独立适配，缺项保留原行为和已成功项，不阻塞基础启动；可选 browser 补装最多占 30 秒，包含在原 45 秒同步时限内，失败或会话中断后继续独立 page 基础检查。模型、语言等必要配置与真实状态校验保留。版本仍 `0.4.30-5`、唯一 `main`，本地 Windows 测试 MSI 放 `target/`，待用户验收后再推送。现行规则见 [模型控制选项](../dynamic-codex-models.zh-CN.md#初始化开启-maxultra-与-fast-选项)，本轮构建与包身份见 [交付](../releases/v0.4.30-5.md#2026-10-19-模型增强按能力启用且不阻塞启动)。下方旧轮必需标记、待资料及包结果保留原阶段归属。

2026-10-19 较旧客户端补充诊断（TC-006/TC-007，新策略前的历史记录）：另一台机器早挂载及 Ultra 适配成功，Fast 界面/请求适配未加载，最终报桌面配置未完成。现有 ASAR 主模块仍与上一台资源一致，需确认该机实际运行资源后继续扩展结构规则；本轮只读定位与文档登记，没有修改产品源码或新包，不扩展此前可用反馈的范围。见 [诊断记录](../releases/v0.4.30-5.md#2026-10-19-较旧客户端-fast-适配缺项诊断)。

2026-10-19 后续反馈（TC-006/TC-007）：用户确认最新 `late-attach-test-20261019-161621` Windows 测试包“这版是可以的”，仅登记本次整体使用反馈。适配按关键代码结构识别，没有 Codex 版本号或资源哈希白名单；具有已覆盖结构的其他版本可用，未知结构仍保留原样并反馈，不能保证所有历史/未来版本。Fast 实际请求、其他版本与 macOS 仍待验收，源码和测试包保持原身份；详见 [当前规则](../dynamic-codex-models.zh-CN.md#初始化开启-maxultra-与-fast-选项) 与 [交付记录](../releases/v0.4.30-5.md#2026-10-19-窗口挂载超时后的有限重连)。

2026-10-19 第四次诊断（TC-006/TC-007）：最新截图为桌面适配补装失败；日志确认本次在 `Target.attachToTarget` 5 秒未响应后结束，尚未加载模型适配脚本，不能据此判定上一轮 ULTRA 结构修复效果或商店更新失败。当前将窗口握手单独限 10 秒、连接尝试限 15 秒，最多顺序尝试两次；重试前释放失败连接并重新发现实际 app 窗口，仅重试尚未安装脚本的握手阶段。补装与同步继续共用 45 秒，整体 80 秒、GUI 90 秒保护及真实完成校验保留；普通命令仍限 5 秒，补装不再套早挂载 8 秒窗口。新增固定阶段日志，底层未响应的原因仍待实机核对。 源码、编译与本地测试 MSI 见 [本轮交付](../releases/v0.4.30-5.md#2026-10-19-窗口挂载超时后的有限重连)；版本仍 `0.4.30-5`、唯一 `main`，实机待用户验收，测试完毕再推送；下方前轮记录保持当时归属。

2026-10-19 第三次诊断（TC-006/TC-007）：已收到测试机原始 `app.asar`。其模型查询缺少本机较新资源中的 `teamCatalog`，原 ULTRA 规则要求该字段，造成匹配为零；新日志确认只有该标记缺失而等待到阶段截止点，截图因此提示“桌面配置适配未完成”。当前兼容两种已核对结构，仍校验唯一匹配、同局部变量及本地受管范围。两份原始资源的四类静态匹配、等效改写后 JavaScript 语法均通过；不更改安装资源或真实能力。编译与本地 MSI 身份见 [本次修复](../releases/v0.4.30-5.md#2026-10-19-测试机原始资源核对与-ultra-兼容修复)，实机待用户验收。仍在唯一 `main` 工作区，版本 `0.4.30-5`，测试包放 `target/`，用户测试完毕再推送及发布；下方前轮记录保持当时边界。

2026-10-19 第二次诊断（TC-006/TC-007）：用户确认 Fast 已出现，ULTRA 仍缺；新日志确认 browser 补装成功、Fast 与设置区块的源码适配命中，但 ULTRA 尚未命中，不能当作完整验收。截图为 GUI 等待本机服务 60 秒后超时，后端日志没有本次结束结果；源码确认 CDP 命令没有单独超时、可能越过循环外层时限。当前补齐单命令 5 秒、同步步骤共用 45 秒截止点、增强启动整体 80 秒保护，GUI 等待 90 秒并用普通中文说明超时。ULTRA 的具体脚本差异仍需测试机 `app.asar` 核对，本次不猜改匹配规则；编译与待补资料状态见 [本次诊断](../releases/v0.4.30-5.md#2026-10-19-第二次诊断与启动超时保护)。版本仍 `0.4.30-5`、唯一 `main`；用户追加调整测试安排：本次先在 `target/` 内交付本地 Windows 测试 MSI，由用户安装测试，完成后再进行推送与后续发布；当前未推送或安排新 Actions，下方前轮运行保持原身份。

2026-10-19 TC-006/TC-007 诊断后修复：测试机日志显示早期 renderer 挂载超时，原备用路径只注入增强脚本、漏装模型脚本拦截，最终仅“桌面配置适配”未完成。当前在找到实际 app 窗口后显式挂载 browser 会话，补齐缓存处理、Fetch 与新文档脚本并核对安装响应；新启动首窗才允许 load 后按需单次刷新，已运行窗口不刷新，三个实际加载标记仍须通过。普通日志补充固定适配结果与缺项标记，配置/备份格式及 Hub 简洁提示保留；当前行为见 [模型控制选项](../dynamic-codex-models.zh-CN.md#初始化开启-maxultra-与-fast-选项)，本轮编译、源码与两平台构建身份见 [v5 交付](../releases/v0.4.30-5.md#2026-10-19-早期挂载超时后的桌面适配补装)。版本仍 `0.4.30-5`、唯一 `main`，实机待用户验收；下方前轮结果保持各自源码身份。 修复源码 `2d24711` 已推送，Windows 必要编译与静态核对通过，两平台 Actions 已确认 job 开始并停止等待；包结果尚未确认。

2026-10-18 TC-006/TC-007 继续修复：用户确认前轮 Fast 标志出现，ULTRA 仍缺，并反馈两个配置区块缺失、增强启动反复未同步。当前在原受管 Provider/Fast=true/local host 范围内适配“模型功能 / 工作空间依赖项”入口，保留 Work 排除、local kind 和真实 primaryRuntime；设置按需加载，不加入启动成功条件。CDP 帧/消息上限均为有限 64 MiB，增强会话禁用旧资源缓存，连接中断立即反馈、超时列实际缺项，GUI 不再显示原始 HTTP/JSON 外层。原三个模型适配标记仍须实际生效，配置、备份、账号态和普通提示规则保持。实现与回退见 [当前规则](../dynamic-codex-models.zh-CN.md#初始化开启-maxultra-与-fast-选项)，本轮源码、必要编译及 Windows/macOS 待验收见 [交付](../releases/v0.4.30-5.md#2026-10-18-配置区块与增强启动超时修复)。版本仍 `0.4.30-5`、唯一 `main`。 修复源码 `ff935c7` 已推送，两平台本轮 Actions 已确认 job 开始并停止等待；包结果尚未确认。

2026-10-16 TC-014 已保存凭据回显：密码/ClientSecret 在保存和登录后继续明文显示；加载、刷新或重启后，仅通过受实例管理授权保护的 `POST profile/credential/read` 读取当前环境已显式保存的对应凭据。环境 ID、认证方式与完整 profile 指纹必须一致，迟到结果不覆盖当前非空输入，不跨环境回填；未保存输入仍只在本次表单。普通列表/状态/配置不返秘密，读取失败明确提示，主认证方式切换清旧输入、共享应用勾选切换保留 ID/Secret；读取不登录、不续期、不变更接入。现行规则、接口及回退见 [专题](nvwa-mcp.md#已保存密码与应用密钥回显)，本轮源码、编译、两平台 Actions 和待用户验收见 [v5 交付](../releases/v0.4.30-5.md#2026-10-16-已保存密码与应用密钥回显)。唯一 `main`、版本仍 `0.4.30-5`；普通配置 version `1` 与认证保护快照 v2 不变。

2026-10-16 TC-014：Dumpling-MCP 接入恢复按实际认证范围与 `user_id/identity_id/tenant_id` 核对，环境展示名称、等价 URL/default 与保存凭据引用不再直接决定旧接入是否作废。同范围更名/未变凭据保留登录，更换或取消保存凭据及“取消登录”保留不可用的挂起锚点，同身份真实登录后恢复；范围或身份变化、退出、单端移除/恢复仍撤销。保护快照新增 `schemaVersion=2/authScopeFingerprint`，旧记录须完整旧指纹吻合才迁移，token 格式无法恢复只恢复挂起，损坏明确反馈；客户端操作同步运行状态。现行行为、兼容和回退见 [专题](nvwa-mcp.md#有效期恢复与重新认证)，本轮编译、源码、Actions 及待用户验收见 [v5 交付](../releases/v0.4.30-5.md#2026-10-16-认证到期后的客户端接入恢复)。唯一 `main`、版本仍 `0.4.30-5`；旧构建不包含本轮修复。

2026-10-12 TC-006/TC-007/TC-013 保存流程优化：普通/ChatGPT 厂商列表没有条目时保存先异步获取，获取到非空模型后继续本次保存；失败或空结果弹窗且留窗。ChatGPT 须授权，列表有条目但未勾选仍要求选择；手动获取只填表。网关候选模型缺失的正文改为中文厂商/列表指引，HTTP 422、`invalid_model_error/invalid_model` 和入口隔离不变，客户端自身英文外层可能保留。完整行为、兼容与回退见 [动态模型](../dynamic-codex-models.zh-CN.md#厂商保存时自动获取模型)、[入口与错误](client-channel-scope.md#模型未配置提示)、[编辑窗口](desktop-and-packaging.md#大模型接入编辑窗口)，本轮源码/编译/Actions/待用户验收状态见 [v5 交付](../releases/v0.4.30-5.md#2026-10-12-空模型自动获取与模型未配置提示)。版本仍 `0.4.30-5`、唯一 `main`，前轮包保持原身份。

2026-10-12 前轮 TC-014/TC-007（当时规则，保存/取消与快照规则已由上方 10 月 16 日修复更新）：Dumpling-MCP 同环境、同 `user_id/identity_id/tenant_id` 手动重新登录后保留各端本机凭据及运行内 session，未成功前挂起；异身份、取消、退出及用户保存环境时的字段/密钥引用变化仍撤销。客户端接入改为默认 ChatGPT(Codex) 的下拉，共用路径、五按钮与一处反馈，后台三端隔离保留。大模型普通/ChatGPT 新增编辑窗口按可见大小适配，滚动表单和固定底部操作保证小屏可访问。实现和回退见 [Dumpling-MCP](nvwa-mcp.md)、[桌面专题](desktop-and-packaging.md#大模型接入编辑窗口)，本轮编译、源码、Actions 和用户验收状态见 [v5 交付](../releases/v0.4.30-5.md#2026-10-12-重新登录保留接入客户端选择与编辑窗口滚动)，旧阶段验证不扩大为本轮通过。

2026-10-11 TC-007 页签排列与图标：前三项为“ChatGPT(Codex) 接入”“WorkBuddy 接入”“天工Claw 接入”，再依次为“大模型接入”“聊天工具接入”“请求日志”和可选 Dumpling-MCP。前三个客户端页签使用各自应用标识改制的透明线条 SVG，内嵌且随主题文字色显示；Dumpling 显示偏好、概览客户端对应关系和请求日志定时刷新随新索引保持兼容，不新增配置字段。实现、回退见 [品牌专题](desktop-and-packaging.md#客户端页签顺序与图标)，本轮编译、Actions 及待用户验收状态集中于 [v5 交付](../releases/v0.4.30-5.md#2026-10-11-客户端页签排序与应用线条图标)。版本仍 `0.4.30-5`、唯一 `main`，下方历史构建不作为本轮证据。

2026-10-11 TC-014 三端名称统一：Codex、WorkBuddy、天工接入 MCP 均采用已保存环境名称；旧 hash/前环境名只有明确受管归属才可预览确认更新，外部修改、同名占用、路径/用户归属歧义、pending 和预览后变化继续拒绝覆盖。WorkBuddy 与 Codex 使用定向双槽文件事务，天工通过官方接口逐步核对，非原子操作的未确认中间状态停止处理并保留保护记录；天工工具目录同步跟随实际受管名称。v0.4.30-5、唯一 `main`，状态与回滚见 [专题](nvwa-mcp.md)和 [v5 交付](../releases/v0.4.30-5.md)，三端与 macOS 实机待用户验收。 同轮兼容天工刷新工具时重复但相同的会话头；静态代码与工具列表 HTTP 404 现象吻合，具体效果待用户用新包验证。 本轮最终 Windows GUI/测试代码 check 18.86 秒与 GUI build 49.82 秒、EXE 静态身份核对通过；未运行测试或产品，macOS 构建与各端实机待验收。 本轮修复 `b3d704e` 已推送，两平台 Actions 已确认 job 开始；按要求停止等待完成，包结果和实机待确认，链接与源码身份见 v5 交付。

2026-10-11 TC-014 历史客户端连接修复：非 pending 的受管记录存在、但实际条目已缺失时，不再按外部修改拒绝；显式预览确认后重新创建。Codex 按已保存环境名接入，旧目标不存在时也可更新为环境名；WorkBuddy/天工修正同类缺失判断，名称仍保持既有受管名。重建备份按实际缺失前像记录，恢复不会复活用户已删除的连接；旧备份已不适用于当前连接时不提供恢复。已有目标被改、待确认 journal、归属歧义、名称占用及预览后变化继续拒绝。界面区分配置检查和本机桥检测，并在客户端区域显示旧/新名称、重登录后先更新接入的指引与操作失败原因；完整版本仍 `0.4.30-5`、唯一 `main`。验证/交付见 [v5](../releases/v0.4.30-5.md)，实际重新接入及调用待用户验收。 本轮修复 `eae9b9b` 已推送，Windows/macOS Actions 已开始运行；按要求停止等待，包生成/核验及用户验收待确认，完整运行身份见 v5 交付。

2026-10-11 TC-007 MSI 升级修复：首次 main 两平台 Actions 已成功，但用户安装 v5 MSI 后仍是 v4。已确认旧包语言标识 `0` 与新包升级限定 `1033` 不匹配，且两版数字文件版本同为 `0.4.30.0`。当前 `MajorUpgrade` 忽略升级语言限制，EXE 第四段写数字修订号（v5 为 `0.4.30.5`），`REINSTALLMODE=emus` 覆盖相同或较低文件版本；新装/升级都经过确认、进度和成功后的“打开 / 完成”；Actions 增加 MSI/EXE 升级及界面元数据静态核对。完整产品版本仍 `0.4.30-5`、唯一 `main`，MSI 三段版本、升级身份与用户配置保留；修复 `4966b1f` 已推送，新 Windows Actions 已开始编译，按用户要求停止等待，修复包生成/核验和升级实机待完成，见 [交付](../releases/v0.4.30-5.md)。macOS 沿用此前成功包，无安装流程变更。

2026-10-11 TC-007/TC-014 前一轮打包启动记录：包含按需续认证修复的 `main`、源码 `b05b489` 已手动启动 Windows/macOS Actions，两者核对时均为 `in_progress`，仅上传 Actions 安装包附件。Windows 扩展安装补齐原 build 已有的 WiX 7 参数，并提前到 Rust 编译前；macOS 旧包已生成，旧流程失败是等不到 Windows 发布清单，本次非标签构建跳过该等待。两工作流 YAML、Windows PowerShell 语法及 WXS 静态核对通过，按用户要求确认开始后停止等待；包生成、核验和安装/实机仍待确认。版本保持 `0.4.30-5`，既有标签/Release 不变，运行链接与完整身份见 [交付](../releases/v0.4.30-5.md)。以下 10 月 10 日状态保留原阶段归属。

维护日期：2026-10-10。当前开发基线为 `v0.4.30-5`，源码只维护 `main`。范围：TianCaiSpaceHub 相对于 CodexHub 上游的定制，以及上游升级时必须保留的兼容衔接。

2026-10-10 前期 `main` 追加 [TC-014 按需自动续认证修复](nvwa-mcp.md#有效期恢复与重新认证)：password/application 仅复用此前显式保存的密码/ClientSecret，在下次使用前按需重新登录或取票换 token；身份核验 401、主桥与直连工具检测的真实 HTTP 401 统一失效处理，已发送请求不重放，自动认证失败后同代次重试最小间隔 60 秒。非 401 核验失败保留身份但不放行当前请求，browser/挑战仍需人工。此次已实现、未发布、版本不变，不改既有 v5 标签、Release 和历史包，不触发新发布构建；最终 Windows locked GUI build 32.62 秒、38 条既有警告通过，独立新 debug EXE 版本/PE/x64/复制哈希通过、未运行。macOS 平台中立逻辑静态审阅通过、未原生编译，真实续认证待用户验收；新 EXE 身份见 [专题验证](nvwa-mcp.md#维护定位与验证)。

此前 v5 发布阶段保留唯一 `main` 的全部 TC-001～TC-013，并调整 [TC-014 Dumpling-MCP / NVWA MCP](nvwa-mcp.md)：页签更名、透明线条品牌图标、帮助菜单显示勾选（默认隐藏并保存 `showDumplingMcp`）；Codex 按已保存环境名接入并兼容旧哈希/旧名迁移；五按钮悬浮说明和 MCP `tools/list` 中文简介/说明/原始代码。密钥保护保存、密码闲置/换票固定期限与分步骤 HTTP 401 诊断继续保留。用户已有限反馈 Hub 接入 Codex MCP，名称迁移/显示与工具展示待用户逐项验收；构建与新旧产物身份见 [v5 交付](../releases/v0.4.30-5.md)，用户已反馈该本机测试版“可以了”并授权发布，完整标签/非草稿 Pre-release 已创建；此前停止核对时两平台 Actions 已启动、未确认完成，按用户要求不等待，安装包和全部 MCP/macOS 实机仍待验收。

TC-007 同轮修正系统关机：query 不再走关闭到托盘的 veto，确认 end-session 快速清理自有后台、普通 × 仍隐藏；MSI 新装/major upgrade 完整交互成功页提供“打开 TianCaiSpaceHub”和“完成”，不自动启动。用户明确前述所有产品改动兼容 Windows/macOS，实际仅 Windows 测试；macOS 原生构建与实机验收分别记录，不用 Windows 反馈替代。详情及 Actions/MSI/实机待验收边界见 [品牌与交付](desktop-and-packaging.md)、[GUI 维护](../gui-runtime-maintenance.zh-CN.md)。

NVWA 认证下拉为“账号密码”和“认证服务连接”，新环境仍默认账号密码。用户新切到认证服务连接时默认勾选“使用共享应用代表指定用户”，主区显示代表账号、`ClientID`、`ClientSecret` 和共享选项，说明为“在认证服务管理添加应用服务，获取ClientID和ClientSecret”；取消勾选才使用原浏览器个人页面授权。加载旧 `password`、`application`、`browser` 环境分别保持密码、勾选共享、未勾选浏览器，不自动迁移；下拉始终可切换。密码模式隐藏并忽略共享选项，不要求应用 ID。签名算法仅共享模式显示于高级设置，浏览器限定授权账号仍为高级可选项。

页面 `?` 打开原生帮助对话框，提供应用服务注册、两种认证、保存/记住、MCP 检测及客户端接入完整步骤，并解释共享身份和切换差异。密码与 ClientSecret 均直接可见。主认证下拉切换清理旧认证字段；共享复选框切换保留 ClientID、ClientSecret 和保存密钥选项，其他旧输入/状态仍清理，两者都取消旧授权并拒绝迟到结果。常驻切换/旧检测说明及身份横幅继续移除。双因子仅在挑战时出现；保存刷新仅在完整 profile 一致时保留 GUI 内存秘密，不写普通配置。

服务方式勾选保存应用密钥后保存环境立即写 DPAPI/Keychain：非空保存/替换，空输入仅在实际认证范围未变且已有可读引用时复用，没有可用引用或范围变化时要求重新填；取消勾选并保存移除旧密钥。载入有引用的服务环境恢复勾选和保存状态，并通过专用受保护读取接口明文回填 ClientSecret；已保存密码同样回填，普通配置/列表/状态仍不返回秘密。密码记住仍登录成功后存；顶层请求保存选项不落 profile，旧 API 不带选项维持原语义。配置冲突清理新 blob，成功再清旧引用；同范围更名/等价保存保留接入，更换/取消保存凭据先挂起、同身份核验后恢复。HTTP 401 说明取票、换票、读取账号租户等失败步骤，真实问题仍待用户联调。

用户明确密码 token 默认闲置 30 分钟、正常认证访问更新会话；Hub 两份 password token 使用 `slidingIdle`，不保留初次硬期限或本机推算 touch。换票 token 使用 `fixed`，默认固定 24 小时、调用不延长，应用 `tokenValidTime` 可覆盖；准确期限仅来自交换 token 自身字段，缺服务时间不补造，apply ticket 600 秒不继承。界面/帮助显示期限规则或 UTC 到期+剩余时间；旧保护快照按已核对模式迁移，密码清旧非零期限但保留真实 401 标记，服务方式保留原期限。按需续认证不新增后台定时器；成功必须同 user/identity/tenant 和代次，保留本机 capability/session。身份核验缓存最长 60 秒与自动认证失败后 60 秒冷却分别处理，手动登录不受失败冷却限制；普通 schema v1、DPAPI/Keychain 和不重放保护保持。

仍只填写一个 NVWA 服务地址，认证服务默认同址。高级 MCP 输入直接显示 `/mcp`，可改为单 `/` 路径或完整 HTTP(S) 地址；路径跟随服务地址部署前缀，完整地址独立覆盖，空值与 `/mcp` 同默认。独立认证地址、租户和登录单位留在高级设置；密码空租户请求使用 `__default_tenant__`，此值为有效默认租户，服务返回时正常接受并显示。仍只取返回的非空上下文租户，不用表单补值，显式账号/租户匹配保留。

GUI 常见登录/检测提示、身份/有效期、确认主内容和帮助有中英；适配器说明仍中文，未知后端错误保留固定安全文本，未做全量国际化。预览确认显示环境、客户端、MCP 名称、配置文件（天工为官方连接设置）及添加/更新、移除、恢复后果；Codex 更新旧名明确展示旧名和环境名。未登录接入先提示登录，移除/恢复可未登录。检测只读取工具清单，展示服务返回的 title/annotations.title 或 description 短简介及原代码，缺中文字段不猜译。接入后仍需客户端刷新/信任及真实调用验收。重新登录清 GUI 旧状态快照、工具和客户端检测，等待浏览器/双因子/改密时不沿用旧“已登录”及账号；同环境同真实身份核验成功后，后台原本机凭据及匹配 session 可恢复。

账号密码使用原始 `Authorization`；换票 token 使用 `authorization-ticket-token`，分别记录期限。每端本机凭据和会话绑定真实用户/租户/认证代次；操作客户端前预览并核对目标指纹，失败或未知工具结果不自动重放。与模型渠道、IM 执行和网页导入分开维护。

天工按实际安装身份、HTML 脚本入口与可写运行能力同步；`/tg`、`/gpt` 共用平台会话入口，`/wb` 外部执行仍未接通。已有模型路由、任务、历史与审批继续保留。历史包、构建和有限反馈只属于 [v4](../releases/v0.4.30-4.md) 等原版本，不替代本轮功能验收。

## 已实现的二开能力

2026-10-03 天工模型/外部消息已保存于 `9b9702e`，上游合并为 `22ee850`。`v0.4.30-2` 保留 TC-001～TC-012，扩展 TC-002 为 WorkBuddy 多模型，并新增 TC-013 接入点用途标识；本次 v0.4.30-3 开发统一 TC-001/TC-007 的产品与可执行文件命名，扩展 TC-007/TC-012 的概览与天工自动连接。2026-10-04 将 TC-012 收敛到各平台共用会话流程，并固定逐会话目录和模型，已移除天工专用目录菜单。2026-10-06 分阶段修复已运行实例接入及模型/日志状态，扩展自动重连、真实桌面任务与完整场景恢复，修复残留 `processing` 误判及原生步数兼容，并新增桌面启动按钮。此前另行修复天工安装发现、每轮等待消息及已打开会话的局部消息同步；前阶段复用平台审批按钮或文字选项，用户已有限确认该次测试；本轮修复退出端口、补齐原生项目目录并新增临时回复状态，各阶段分别登记。构建和预发布结果单独记录，历史产物和测试不作为后续改动的验收。

编号用于后续需求、修复和合并记录引用，已有编号不复用。

| 编号 | 内容 | 当前行为与必须保留的约束 | 详细说明 |
| --- | --- | --- | --- |
| TC-001 | 天才空间品牌与打包 | v0.4.30-3：产品/CLI/可执行文件/App 统一 `TianCaiSpaceHub`，Cargo package 为 `tiancaispacehub`；保留配置目录、协议与安装升级身份，历史包名不回写 | [品牌、桌面与交付](desktop-and-packaging.md) |
| TC-002 | WorkBuddy 多模型独立接入与登录模型分享 | V27 增加显式启用的登录模型分享测试入口，宿主保管凭据、当前账户确认目录、JSON/SSE 与工具续轮转接；支持停用及切号撤销，首版无远端压缩，实机待验。原页签逐条新增/编辑/删除/撤销、专用 `workbuddy` 与 `workbuddy:<entryId>`、数组/未知字段和版本保护保持兼容 | [WorkBuddy](../workbuddy.md)、[登录模型分享](workbuddy-builtin-sharing-assessment.md) |
| TC-003 | WorkBuddy 错误重试 | 上游 HTTP 502/503 最多额外重试两次，等待 1 秒、2 秒；与传输错误共用预算，同一上游和请求，流已建立后不重发 | [WorkBuddy](../workbuddy.md) |
| TC-004 | WorkBuddy 思考强度与缓存 | 模型、别名和协议联动；Claude、GPT-6/GPT-5.6 家族五档至 max，GLM high/max，其他保留四档；保存/加载/转换保留有效默认值；OpenAI 缓存键按优先级回退，Anthropic 用原生 `cache_control` | [WorkBuddy](../workbuddy.md) |
| TC-005 | 通用 Chat Completions | 新建通用渠道使用 `compatibility=openai_chat`；保留旧 DeepSeek Chat 行为；按渠道关闭推理，不改全局 | [Chat Completions](../openai-chat-completions.md) |
| TC-006 | 动态 Codex 模型 | V1.2.2 [默认生图模型](../ai-gateway-image-generation-5.5-5.6.zh-CN.md#生图匹配与验收v122)保留独立渠道缺失提示和受管图片请求诊断。V1.2.1 增加 Opus-5.5、Sonnet-5 完整型号与短名识别，GPT-6.2 / 6.3 按型号载入协议数据，旧型号与用户覆盖优先级不变。V1.1.1 [接入设置](../dynamic-codex-models.zh-CN.md#codex-上下文设置v1070)可统一保存上下文、压缩阈值与可用思考档位（多选，默认全选）；非 GPT 模型按别名解析后继承，专用限制优先。增强脚本 v27 补齐 26.1215 独立界面资源的 Fast 菜单、请求和按模型恢复速度，以及 Ultra 查询与主机能力，仍限本机受管路径。历史：2026-11-11 未发布开发补齐 26.1103 数字异步资源中的 Fast 界面/请求与 Ultra 查询、Host 参数，增强脚本 v26；保留本机受管、requirements 和模型能力边界，实机待验收。v9 补齐 Fast `amazonBedrock` 认证分支，保留同变量/唯一匹配、requirements 与能力约束。v6 增强脚本 v24 新增可选 Power、Ultra 本地偏好、Goal、语言和插件/浏览器组件适配，按局部结构独立跳过，见修复中心。初始化/更新补齐模型控制配置；增强启动仅对 Hub 受管本机 Provider 适配 ULTRA 过滤及 Fast 布尔/访问状态两类界面与请求条件，保留真实 requirements、模型能力和默认选择，各可选适配独立保留，缺项不阻塞基础启动、标记如实记录；新增两个配置区块入口的按需适配，保留 Work/host/runtime 条件，不要求打开设置才能启动。按 skill 分层核对 Fast 显示、实际请求档位和 Ultra 模型过滤，测试机旧资源已实现 Ultra，不以更新客户端为前提；实际请求和实机显示仍待验收。未知脚本保持原样。Hub 仅显示普通接入提示，受管恢复保留后改。手动新增、读取渠道候选和远端获取；保存列表不写渠道；普通/ChatGPT 厂商空模型列表点击保存自动获取，非空成功继续保存、失败或空结果留窗；模型列表仍需原有保存；v13 可见模型页获取后可单独保存已确认的 URL 修正。当前模板按完整型号匹配，手工覆盖优先；可见模型与路由分开管理 | [动态模型](../dynamic-codex-models.zh-CN.md) |
| TC-007 | 桌面启动与升级方式 | V1.1.1 采用[仅运行时发布构建](codex-repair-center.md#v111--独立界面资源与发布构建)，保留七类检查与修复，不携带客户端安装文件工具。历史：2026-11-11 未发布开发复用新版模型适配器生成深层界面候选，补齐 Node REPL 代理继承双引号结构，当前 13 类项目审计见 [修复中心](codex-repair-center.md)；未启动实际产品或安装修复。v9 新增独立于 Fast 的 [历史恢复](codex-history-recovery.md)：增强启动安装，点击会话后最多等待执行配置 15 秒，切换取消、重复合并；部分历史失败后原分页实际重试并保留游标/锚点，持续 EBADF 根因未修复。v0.4.30-7：启动修复独立检查程序路径和数据库，未绑定/失效 CODEX_CLI_PATH 可重绑当前内置程序，不要求迁移冲突；平台原值备份、变化保护及恢复记录独立。v0.4.30-6：本地配置区统一“检查与修复”，13 类问题先检查再显式修复，跨重启读取记录、核对后改并联合恢复；插件正式注册隔离、Win/Mac 安装文件流程独立，不自动随启动修改安装包。当前验收边界见专题。原有组织设置修复引擎已纳入窗口：Hub 保持运行、仅要求 ChatGPT/Codex 退出，自动定位并备份/验证已知冲突，协调相关写入；无需脚本或 Python，Windows/macOS 实机待用户验收。 提供 Windows/macOS 独立组织设置错误检查/修复脚本，默认只检查；显式修复先备份并在副本核对已知状态库冲突，原生迁移、会话与偏好验证通过才替换，新增数据保护恢复。Hub 不提前创建原生 state 库/表/列，增强成功后仅补试偏好；增强启动不自动修复旧库；原生按钮另行显式执行，本地 MSI 及验证状态见交付。初始化/更新与每次增强启动前固定 Commands 对话模式，缺失/其他字符串先备份再修正，正确值的启动预检查不重写；运行中的旧模式先要求退出，恢复保留用户后改，不提供 Work 身份。Codex 模型控制缺项时允许更新，中英文配置页、悬浮说明和成功弹窗仅显示普通接入内容；配置后完全退出，再从 Hub 增强启动。增强会话 CDP 帧/消息有限 64 MiB；早期挂载未覆盖实际窗口时显式挂载 browser 会话，等待缓存/Fetch/新文档脚本安装确认并持续服务暂停请求；补装与同步操作共用 45 秒截止点，普通 CDP 命令限 5 秒；窗口握手单独限 10 秒、每次连接尝试限 15 秒、最多顺序两次，重试前释放失败连接并重新发现窗口，仅重试未装脚本的握手；补装与同步共享 45 秒、不再复用早挂载 8 秒。增强启动整体限 80 秒，GUI 等待 90 秒并使用中文超时说明。已按测试机原始资源兼容有/无 teamCatalog 的两种 ULTRA 查询结构，唯一匹配和局部变量核验保留，修复后实机待用户验收。固定适配结果及各项加载标记写入普通诊断日志，可选 browser 会话失败仅记诊断并继续独立 page 基础配置，基础连接及必要配置失败仍使用中文提示；启动接口错误不显示原始 HTTP/JSON。可选补装最多占原预算中 30 秒；新启动首个 app 窗口在未有 v2 源码标记时可于 load 后单次刷新，已有部分适配不因缺项刷新，已运行窗口不自动刷新；显示和请求兼容仍受模型真实能力与 requirements 限制。大模型普通/ChatGPT 编辑窗口按 Hub 可见大小适配，表单滚动、底部保存取消固定，窄窗上下布局；空模型表保存先异步获取，已有表的选择/映射校验与配置格式保留。页签前三项为 ChatGPT(Codex)、WorkBuddy、天工Claw 接入，使用各自应用的透明线条图标，内嵌并跟随主题色；公共页与可选 Dumpling 顺序、概览和日志刷新兼容。v0.4.30-5：系统关机/注销直接放行，确认结束会话非阻塞清理自有后台，取消关机继续运行，普通 × 仍隐藏；Windows MSI 新装/升级完整交互成功页提供“打开 TianCaiSpaceHub”和“完成”，仅主动点击才非提升启动。Windows MSI 新装/升级均经确认、进度及成功双按钮；升级按 UpgradeCode 跨语言检测旧版，数字文件版本第四段保留二开修订号，同修订重打包覆盖相同/较低版本；Actions 校验 EXE/MSI 升级元数据。安装升级、关机与实际菜单显示仍待验收。此前 Windows 监听和天工子进程禁止句柄继承，正常退出只等待/必要时结束 Hub 自有后台，保留天工任务；旧已继承实例需正常退出一次迁移。V1.0.4改为普通窗口（早期曾自动最大化）；该阶段曾取消帮助菜单/托盘的检查更新入口和启动自动检查；v0.4.30-3：改名同步安装目录/程序/快捷方式并保留升级身份；概览随接入页签切换，公共页保留视角，不修改 IM 选择。天工 Claw/WorkBuddy 接入页各有显式启动按钮；天工自动准备启用与内置授权、复用启动互斥，并从 App Paths/卸载元数据定位正式程序，兼容仅登记图标的非系统盘安装，保留完整资源校验。天工按钮下方持续显示同步状态，页面未出现、完整地址不匹配、多页面及标识异常分别显示固定原因；App/Panel 作用域、引用/类型以及 IPC、身份、消息/摘要结构以类型化错误提供固定诊断；采用最近 30 秒的脱敏诊断及经过时间，区分完整 renderer Runtime/字段能力已准备、实际上次更新、延期与失败，旧结果过期后不作为当前刷新证据。WorkBuddy 仅启动桌面，用户本次反馈该按钮可启动，仅覆盖该次本机操作。按钮不切换 IM 或发送任务，`/wb` 仍暂不支持外部会话；前阶段窗口同步多次失败，用户随后确认 `fe48829e…` 修复后桌面消息能更新，仅覆盖该次操作；其他机器/macOS、分页及重启恢复待验收。天工模型连接由当前本地请求、配置地址与桌面进程证明，与 Harness 授权及窗口同步分别核对 | [修复中心](codex-repair-center.md)、[启动修复](codex-startup-repair.md)、[品牌、桌面与交付](desktop-and-packaging.md)、[天工模型](gmclaw.md)、[WorkBuddy](../workbuddy.md) |
| TC-008 | 上游升级的二开衔接 | 最后完整基线 v0.4.30，V1.2.1 选择性吸收普通模型获取、新 Claude 型号与 GPT 目录调整。V1.2.2 采用手选图片型号建议，不采用静默改发。保留动态清单、已验证地址修正、用户生图设置与独立发布流程。 | [v0.4.31 / v0.4.32 取舍](../upstream-v0.4.32-integration.md)，历史 [v0.4.30](../upstream-v0.4.30-integration.md)、[v0.4.29](../upstream-v0.4.29-integration.md)、[v0.4.28](../upstream-v0.4.28-integration.md) |
| TC-009 | Sub2API 网页渠道导入 | Windows 协议唤起；macOS App 协议声明、URL 事件与同用户 Unix socket 转交已随本版成功构建打包，实机待验收；共用一次性码兑换、模型查询、HTTP/HTTPS 兼容和预览保存；默认禁用，一次一个渠道 | [网页导入](../hub-external-import.md)、[契约 v1](../HUB_EXTERNAL_IMPORT_CONTRACT_V1.md) |
| TC-010 | 导入带来的配置并发保护 | 保存重读最新配置，只合并目标；目标指纹防止覆盖预览期间修改；全量 API 保存带版本，文件锁及原子替换；空模型导入渠道不能事后直接启用 | [网页导入](../hub-external-import.md)、[配置](../configuration.md) |
| TC-011 | 天工 Work 模型接入与厂商兼容 | v8 页面统一“管理模型/大模型接入渠道”，隐藏路径/ID/地址，不设默认；保留多模型独立路由、参数、定向备份和旧显式 API。默认流式增有界终态采集与严格推理/工具回放，中文拆包和工具 call_id 保持；非流式路径及上游重试边界保留。无原生库迁移，Windows 隔离验证及本地包见 v8，实机待用户验收 | [模型接入](gmclaw.md)、[Work 适配](tiangong-work-compatibility-assessment.md) |
| TC-012 | 天工 Work 外部消息与桌面衔接 | v8 兼容旧行协议及新 run/seq/session/chat 绑定，over 后等待已知收尾/终态，主审批按原 run/cursor 续跑，子审批仍桌面处理；断流未知不重放。IM 新任务传原生 model_id，恢复优先任务实际选择，历史明确空绑定经复核只补模型、保留 options，旧 API 不写；桌面改模型要求重新恢复。IM 恢复/续聊查后台活动，旧 404 沿用历史证据。同步补完整运行/重连能力组、finalizing/queued/未知忙保护，保留原作用域、可写、草稿和身份保护。原自动授权、目录/会话、平台审批、关联文件和来源缓存沿用；两平台实机待用户验收 | [外部消息](gmclaw-im.md)、[Work 适配](tiangong-work-compatibility-assessment.md) |
| TC-013 | 接入点用途标识与隔离 | 大模型渠道列表/编辑器明确普通与专用用途，专用身份不可误改；整个 WorkBuddy/天工命名空间排除普通请求与导入，条目地址精确选渠道，不跨客户端或条目回退。模型没有适用候选时正文提示新增厂商或检查模型列表，HTTP 422及机器错误字段不变，不自动换模型或跨入口回退 | [用途与隔离](client-channel-scope.md) |
| TC-014 | Dumpling-MCP / NVWA 认证与三端接入 | v12 保留保存、登录和“连接并检测”，自动查找核对配置；移除手工检查、刷新、单独上游检测和退出登录 UI。紧凑选择框与主按钮靠左，“⋯”仅断开当前客户端、撤销上次连接更改、删除当前环境，分别说明作用范围；路径移入高级设置。首次状态失败自动退避重试，载入前禁用编辑。继承 v11 确认修复、兼容偏好保留、语义指纹和归属/并发保护；同身份恢复、按需续认证、受保护凭据回显和三端隔离不变。v10 工具摘要、目录容量状态保留；本轮构建与包身份见 v12 交付，本次 Windows 试用用户反馈成功，其他环境、工具及 macOS 按各自范围验收 | [Dumpling-MCP](nvwa-mcp.md) |
| TC-015 | 大模型地址缺版本恢复 | 原地址优先；明确 HTTP 失败后同源补 `/v1` 一次，协议结果有效才保存；双失败保留原地址和原错，流中断不重放；已确认修正保留路由、推理范围及历史身份，原有版本和独立目录不猜测改写 | [地址自动修正](provider-url-recovery.md) |

## 代码与配置定位

| 范围 | 入口 | 配置或兼容注意点 |
| --- | --- | --- |
| TC-014 | [界面](../../src/gui/nvwa.rs)、[认证](../../src/nvwa/auth.rs)、[配置](../../src/nvwa/config.rs)、[凭据](../../src/nvwa/secrets.rs)、[服务](../../src/nvwa/mod.rs)、[桥](../../src/nvwa/bridge.rs)、[目录摘要](../../src/nvwa/discovery.rs)、[运行态](../../src/nvwa/runtime.rs)、[管理](../../src/nvwa/server.rs)、[适配器](../../src/nvwa/adapters/mod.rs) | 普通环境集合 version 1、`_revision`、默认 3849；旧完整地址和 application 兼容；空 mcpUrl/`/mcp` 同默认、路径保留部署前缀、完整 URL 覆盖及 `resolvedMcpUrl`；DPAPI/Keychain 保护快照 schemaVersion=2/authScopeFingerprint，名称/secret 引用不属认证范围，旧指纹吻合才迁移；pendingIdentity/capabilities 与秘密只存系统保护；token 不可用挂起、损坏 recovery_failed/clientAccessRecoveryFailed；同范围保存/三ID同身份恢复、取消登录与换凭据挂起、RPC 返回核验；按需续认证/60秒失败冷却/401按token代次标记/不重放；GUI 紧凑单主入口与三项管理菜单、路径在高级、移除检查/刷新/独立上游检测/退出 UI、首次状态失败退避重读且载入前禁用编辑；client/prepare 只读核验与 client/repair 确认修复，实际配置/名称/已知凭据核对；ledger 可选 semanticFingerprint 保留 raw CAS/恢复规则；单端临时选择及最新运行态同步；summaryOnly 默认 false/GUI true，32 组/每组 3 示例、准确总数与未知分开，天工完整目录同步先于摘要；只管自身 MCP 项，天工不用 SQLite；回退先退出并按需移除/恢复 |
| TC-001 / TC-007 | [修复协调入口](../../src/codex_repair_center.rs)、[安装文件与恢复](../../src/codex_repair_center/package.rs)、[修复窗口](../../src/gui/startup_repair.rs)、[原生修复](../../src/codex_startup_repair.rs)、[修复协调锁](../../src/codex_access.rs)、[不可继承监听](../../src/main.rs)、[Windows 天工启动](../../src/gmclaw_runtime/windows_start.rs)、[自有后台退出](../../src/gui/daemon.rs)、[GUI](../../src/gui.rs)、[托盘](../../src/gui/tray.rs)、[天工启动与持续状态](../../src/gui/gmclaw.rs)、[运行与同步诊断](../../src/gmclaw_runtime.rs)、[页签概览](../../src/gui/client_overview.rs)、[页签图标缓存](../../src/gui/widgets.rs)、[ChatGPT 编辑窗口](../../src/gui/chatgpt.rs)、[Windows MSI](../../packaging/windows/TianCaiSpaceHub.wxs)、[macOS 信息](../../packaging/macos/Info.plist)、[打包脚本](../../scripts/package-hub-import.ps1) | 产品名与编译/安装输出同步；协议、状态目录、环境变量及升级身份保持兼容；恢复 [正式版更新](desktop-and-packaging.md#hub-正式版更新)，不新增 TOML 字段。同步诊断最多采纳最近 30 秒结果，四类页面识别失败及 App/Panel、IPC、身份/数据结构失败固定脱敏显示；能力准备、实际更新及失败独立于模型连通/Harness 授权，不新增 TOML 字段 |
| TC-002 / TC-004 | [WorkBuddy UI](../../src/gui/workbuddy.rs)、[配置与备份](../../src/workbuddy_config.rs)、[协议转换](../../src/ai_gateway/workbuddy.rs)、[请求分发](../../src/ai_gateway/handler.rs) | `WORKBUDDY_CONFIG_PATH`；v8 页面字段/按钮与天工统一，思考强度并入连接卡片，隐藏内部地址/Key但后台继续生成；保留完整数组，兼容旧对象；独立 entryId、集合版本与备份；切换协议清理不适用缓存字段 |
| TC-003 | [上游请求及重试](../../src/ai_gateway/providers/mod.rs) | 重试不能叠加预算、切换渠道或重放成功建立的流 |
| TC-005 | [渠道配置](../../src/ai_gateway/config.rs)、[Chat 转换](../../src/ai_gateway/providers/deepseek_chat.rs)、[GUI](../../src/gui.rs) | `providerType=chat_completions`、`compatibility=openai_chat`、`chatDisableReasoning` |
| TC-006 | [接入设置](../../src/gui/codex_tab/context_settings.rs)、[读写与缓存](../../src/codex_app_config/context_settings.rs)、[模型目录](../../src/ai_gateway/catalog.rs)、[网关配置](../../src/ai_gateway/config.rs)、[初始化/恢复](../../src/codex_app_config.rs)、[增强会话](../../src/codex_app_enhanced.rs)、[历史源码适配](../../assets/codex-repair/history-adapter.js)、[历史等待](../../assets/codex-repair/history-recovery.js)、[定向模型适配](../../src/codex_app_enhanced/model_controls.rs)、[自动选路](../../src/ai_gateway/router.rs)、[Codex 页签](../../src/gui/codex_tab.rs)、[普通接入提示](../../src/gui/text.rs)、[GUI](../../src/gui.rs)、[ChatGPT 编辑器](../../src/gui/chatgpt.rs) | `model_context_window`、`model_auto_compact_token_limit`、`desktop.enabled-reasoning-efforts` 由用户保存，保留 `model_reasoning_effort`。`desktop.conversationDetailMode="STEPS_COMMANDS"` 在初始化/更新与增强启动前受管修正，manifest v1/v2 可选 conversation_mode 保存原模式，恢复仅处理仍为受管值的键；已有普通档位选择原样保留，缺失列表才填入默认值；`features.fast_mode=true`，model_controls 备份规则保留；内存适配仅本 Hub 受管 Provider/Fast=true/local host，四类结构唯一匹配并校验局部变量，Fast 同时兼容已核对的布尔及访问状态结果、保留原返回类型，原 requirements、账号态、Work/host/runtime 条件及模型能力保留。source marker v2 / 增强脚本 v24，四项可选标记如实记录、settingsSections 按需合并，均不纳入基础启动成功条件；早期挂载与显式 browser 补装共用拦截器，按 session 去重、替换前释放旧 browser 连接，补装须确认安装响应；CDP 帧/消息有限 64 MiB，增强会话禁用旧资源缓存，最多 10 秒放行、不改安装文件，普通提示与原恢复规则兼容。`codexVisibleModels`、`codexModelProfiles`、`modelAliases`；厂商空表保存先异步发现，已有表/手动获取规则保留，配置无需迁移；继承不证明上游真实能力 |
| TC-008 | [账号登录](../../src/ai_gateway/chatgpt_auth.rs)、[WorkBuddy 配置](../../src/workbuddy_config.rs)、[浏览器启动](../../src/gui/browser.rs) | 保留账号引用和刷新，不把账号令牌变成普通 API Key；不能因移除更新入口破坏 OAuth |
| TC-009 | [导入模块](../../src/external_import.rs)、[网络](../../src/external_import/client.rs)、[IPC](../../src/external_import/ipc.rs)、[关联注册](../../src/external_import/registration.rs)、[导入 UI](../../src/gui/external_import.rs)、[macOS 事件](../../src/gui/external_import/macos.rs)、[macOS IPC](../../src/external_import/ipc/macos.rs)、[CLI](../../src/cli.rs) | `tiancaispacehub://import/v1`；`importSource` 持久保存来源；ticket 和待保存 Key 仅在内存；macOS 关联由 App 与 Launch Services 管理 |
| TC-010 | [配置读写](../../src/config.rs)、[本地 API](../../src/web.rs) | `_revision` 仅用于 API，不写 TOML；导入更新保留用户权重、超时、缓存及默认原有映射 |
| TC-011 | [模型配置](../../src/gmclaw_config.rs)、[页签](../../src/gui/gmclaw.rs)、[参数](../../src/ai_gateway/gmclaw.rs)、[推理状态](../../src/ai_gateway/gmclaw_replay.rs)、[流式聚合](../../src/ai_gateway/gmclaw_stream.rs)、[模型连接证据](../../src/client_overview.rs)、[请求日志](../../src/ai_gateway/request_log.rs)、[日志界面](../../src/gui/request_browser.rs)、[API](../../src/web.rs)、[路由](../../src/ai_gateway/router.rs) | `GMCLAW_CONFIG_PATH`；只管理既有数据库的旧 `tiancaispacehub` 与新 `tiancaispacehub-<entryId>`；`gmclawParameters` 仅存 Hub；makeActive 省略默认 false，GUI 不激活；流式/非流式严格历史回放均有界且只存内存；`gmclaw`/`gmclaw:<entryId>` 全部排除普通路由与导入；备份元数据 v2 兼容 v1。模型活动只存内存，旧日志不能证明当前连接；`upstreamStream` 省略/空表示上游模式未知，SQLite 兼容新增可空列 |
| TC-012 | [临时回合与终态](../../src/im/core/executor_turn.rs)、[天工审批展示结构](../../src/im/core/executor_approval.rs)、[独立审批投递载荷](../../src/im/core/outbound.rs)、[共用会话后端](../../src/im/core/session_backend.rs)、[天工会话数据与操作](../../src/gmclaw_im/sessions.rs)、[桌面关联与恢复](../../src/gmclaw_im/desktop.rs)、[官方桌面数据接口](../../src/gmclaw_desktop.rs)、[共用表单与能力](../../src/im/core/thread.rs)、[飞书表单](../../src/im/feishu/renderer/threads/create.rs)、[微信流程](../../src/im/wechat/flow.rs)、[企微卡片](../../src/im/wecom/adapter.rs)、[只读模型列表](../../src/gmclaw_config.rs)、[自动授权、来源缓存与诊断](../../src/gmclaw_runtime.rs)、[已有实例授权识别](../../src/gmclaw_runtime/credentials.rs)、[局部消息同步](../../src/gmclaw_runtime/display.rs)、[renderer 定位](../../src/gmclaw_runtime/display-target.js)、[setup 能力核对](../../src/gmclaw_runtime/display-setup-schema.js)、[能力字段核对](../../src/gmclaw_runtime/display-schema.js)、[renderer 适配](../../src/gmclaw_runtime/display-sync.js)、[IM 分派与审批](../../src/gmclaw_im.rs)、[Harness 客户端](../../src/gmclaw_executor.rs)、[配置](../../src/config.rs) | `gmclawBridge` 默认未启用；v8 新运行审批保存原 run/chat/cursor 仅在内存，任务 model_id 为可选 API 能力，不迁移关联文件；启用后每 5 秒检查，状态 worker 同配置共享且最多 18 秒、发现失败 5 秒限流，概览缓存不超过 15 秒；运行授权只留内存，后台不启动。显式接入最多等待 30 秒。桌面数据固定 `127.0.0.1:18768`、同运行授权；默认原生场景项目 ID 为 `0`，其他用真实场景 ID。`<config stem>.gmclaw-sessions.json` 版本 `1` 原子保存精确模型/任务/会话/记忆身份及未知/待审批标志，可选 `context.owned_reply_ids` 缺失默认空、每关联最多 128 个互不重复的正安全整数行 ID，仅登记本 Hub 官方 `append_message(system)` 成功返回行；整文件最多 20000 关联/8 MiB，不存口令或正文。旧版重写关联会丢新增字段，旧无来源占位需一次正常重开加载。独立内存来源缓存最多 128 键×128 行，展示队列出队不丢来源；App/Panel 均有界检查 Closure/Block，每组件最多 8 个同作用域完整候选、只读 setup schema 通过且有效候选唯一，不绑定组件 __name，忽略 Module/Global/Script；前阶段本机只读结构/schema 核对仅属于当时实现，不替代本轮实际能力或消息更新验证。完整 Runtime/schema 能力通过后才显示准备。恢复列表最多 20000 任务/8 MiB。Hub 重启不恢复发送者当前选择或审批控件，真实桌面历史仍可读；旧默认目录配置兼容，新建/恢复均固定目录与模型；`GmClawApproval` 展示与 `GmClawApprovalDecision` 动作独立，callback/pending 不交给 Codex，审批交互不新增 TOML 或持久字段 |
| TC-013 | [渠道身份](../../src/ai_gateway/config.rs)、[列表用途](../../src/gui/ai_gateway.rs)、[路由](../../src/ai_gateway/router.rs)、[WebSocket](../../src/ai_gateway/websocket/mod.rs)、[共用错误](../../src/ai_gateway/error.rs)、[Codex 帮助](../../src/gui/text.rs) | 用途由保留名称派生，原始名称与展示标签分开；权重和粘性不能突破入口隔离；模型无候选正文固定中文，HTTP422/type/code保持；旧版不理解新 WorkBuddy 命名空间 |

TC-015 关键入口：[URL 与身份](../../src/ai_gateway/config.rs)、[探测/确认/并发保护](../../src/ai_gateway/endpoint_repair.rs)、[出站](../../src/ai_gateway/providers/mod.rs)、[模型发现](../../src/gui.rs)、[GUI 保存](../../src/gui/ai_gateway.rs)、[历史回放](../../src/ai_gateway/gmclaw_replay.rs)。`baseUrlRepairOrigin` 为可选字段，仅已验证的自动修正保持原身份；副本同步、回滚和实际验收边界见专题。

## 沿用的上游能力

本地二开继续依赖 AI Gateway、IM remote-control、多执行端路由、Codex 初始化与恢复、增强启动、插件兼容、各厂商适配器及请求日志。Kimi K3、ChatGPT 账号登录、Responses WebSocket 和新版内置 GPT 目录来自上游合并；二开记录描述其与定制功能的衔接，不能把上游整项功能记为本地新开发。

相应专题均列在 [文档总入口](../README.md)。对这些模块做新的本地修复时，更新原专题并在本表新增或关联条目，而不是另建重复说明。

## 当前边界与后续衔接

- 仓库只保留 `main`，当前 `1.0.16` 累计源码及整理已推送 GitHub（`4f3e3a0`），见 [仓库清理记录](../development/repository-cleanup.md)。版本通过完整二开标签及 GitHub Releases 管理，本轮未触发 Actions、标签或 Release；源码、编译、用户验收和发布分别记录，历史包保持原身份。
- Windows 优先，macOS 次之。国产桌面仅覆盖 [TC-029](kylin-uos.md) 明确的系统与功能。历史 Linux 工作流保留原用途。
- `0.4.29-3` 用户反馈 Windows 本地导入正常；后续流程调整、其他站点及安装/升级/卸载待用户验收。`0.4.29-5` 当时只有 macOS 接入源码，未完成 Mac 构建/验收；前版 `v0.4.30-2` 当时已通过 macOS 原生 Actions 构建并交付 universal 包；本版 `v0.4.30-3` 双架构包亦已构建发布，实机导入仍待用户验收。
- 模型发现与推理调用分开；远端返回模型 ID 不等于证明所有协议和能力可用。导入不发起计费模型测试。
- Chrome 插件完整兼容、按模型选择 Remote Compact V2、Agent Manager 等研究资料不属于本表已交付功能。用户授权新任务后再更新状态。
- WorkBuddy 支持模型接入，`v0.4.30-3` 提供显式启动桌面按钮；用户本次反馈按钮可启动，仅覆盖该次本机操作，不代表其他机器/macOS 或外部会话接口验收。`/wb` 为已发布的暂不支持提示入口。本机 5.6.2 程序资源已只读核对，尚未取得能管理现有桌面会话的稳定授权接口，不能用独立 CLI 冒充桌面接入。
- Codex 会话归入 AI Gateway 的操作只涉及 Codex `rollout/threads.model_provider`，不改天工的任务、会话或模型元数据；天工原生历史的步数兼容在其独立恢复/请求链路处理，不依赖 Codex 归档操作。
- 当前测试由用户负责；已有历史测试数量仅属于对应版本，不能用于宣称后续变更已通过测试。
- 用户已确认上一轮天工模型保存成功，且无需完全退出再重开；该有限反馈不覆盖本轮多模型、流式聚合和外部消息执行端。历史调试 EXE 的大小与哈希保留在专题，不能作为本轮产物身份。

每次功能变更同时更新对应专题和 [变更记录](CHANGELOG.md)。新增能力扩充本表及 [索引](../README.md)，执行步骤见 [维护规范](../development/documentation.md)。
