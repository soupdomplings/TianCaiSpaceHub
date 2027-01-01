# CodexHub v0.4.31、v0.4.32 选择性整合

2027-01-01，天才 Hub V1.2.1 本地测试批次。用户要求完成模型获取、Claude 型号和 GPT 目录三个批次。以 `main` [2b54c9b](https://github.com/soupdomplings/TianCaiSpaceHub/commit/2b54c9b1b1a14f5c593e35343b34d9a3d891dbcc) 为起点（[V1.2.0](releases/v1.2.0.md)）。本次在工作区做选择性移植和本地适配，未执行 Git merge、未创建合并提交；上一完整上游基线仍为 [v0.4.30 / 6520da4](upstream-v0.4.30-integration.md)。

## 来源和取舍

| 固定来源 | 采用内容 | 本地取舍 |
| --- | --- | --- |
| [CodexHub v0.4.31 / 8131cb8](https://github.com/happy-loki/codexhub/compare/v0.4.30...v0.4.31) | 独立目录 URL 的路径判断、模型列表限时重试、诊断分类；新增 Claude 两个型号 | 保留原地址优先、确认后修正、首错提示、旧版 Claude、显式映射与动态模型。完整目录地址保留查询值；不回显服务端错误正文。 |
| [CodexHub v0.4.32 / f164f27](https://github.com/happy-loki/codexhub/compare/v0.4.31...v0.4.32) | GPT-6.3 Astra 的逐型号协议与回归思路 | 不恢复原版的静态候选清单；三款 GPT 型号都从同一份 OpenAI Codex 公开数据提取。 |
| [OpenAI Codex cfbdbdc · 目录](https://github.com/openai/codex/blob/cfbdbdcc4a6308425c91e70d30fca332f1bdd530/codex-rs/models-manager/models.json) · [协议定义](https://github.com/openai/codex/blob/cfbdbdcc4a6308425c91e70d30fca332f1bdd530/codex-rs/protocol/src/openai_models.rs) | 每个型号各自的模型指令、工具、协作及确认策略、思考档位、上下文与传输字段 | 客户端和 Hub 仍管理渠道、显示、可用偏好与配置。不会按外部套餐列表开通或排除候选。 |

两个上游增量共 3 个提交、20 个不同文件。未整体采用原版的无版本地址直接补 `/v1`、旧图像型号自动改发 Sunburst、打包工作流、版本文件或发布文案。天才 Hub 已有[用户指定生图型号](ai-gateway-image-generation-5.5-5.6.zh-CN.md)和 macOS 按标签重建支持。菜单、启动态和远程兼容测试中的型号仅是历史样例，无须改名。

## 四批验收入口

[V1.2.2](releases/v1.2.2.md) 包含 V1.2.1 三批输入及第四批生图改动。第四批参考上游对旧图片型号的兼容需求，保留用户指定的默认型号。保存预设时提示渠道缺失，独立请求匹配失败时按条件提供手动选择建议。上表来源与原基线不变。用户可按现有渠道选择适用的步骤。

| 批次 | 在哪里操作 | 能确认的结果 |
| --- | --- | --- |
| 1 · [获取模型](dynamic-codex-models.zh-CN.md#普通厂商获取模型v121) | 编辑普通厂商，在「模型列表接口（可选）」填厂商提供的完整地址，保留查询参数，点「获取远端模型列表」。 | 应显示相应列表。只请求目录，不调用推理。超时、重试次数及查询串原样送达由本地模拟服务核对。 |
| 2 · [Claude 型号](dynamic-codex-models.zh-CN.md#claude-与-gpt-分型号能力v121) | 在获取的列表中，查看 `claude-opus-5-5` 和 `claude-sonnet-5` 所在行的「Codex 映射模型」列。 | 无冲突时建议 `opus-5.5` 和 `sonnet-5`，不改手动映射。同名冲突、多个来源时不强行猜测。只检查时可以取消编辑。若是手工添加，新行在保存后重新打开时核对。 |
| 3 · [GPT 目录](#协议字段对照) | 查看已有 GPT-6.2 Sol、6.2 Astra 和 6.3 Astra，必要时退出客户端再增强启动。核对型号、档位。 | 客户端支持、未关闭推理且同名渠道均为原生 OpenAI / ChatGPT Responses 并指向真实 6.3 Astra 时，可有持续模式入口（∞），6.2 不应继承。内部指令与预算以下方固定数据比对为准。 |
| 4 · [生图](ai-gateway-image-generation-5.5-5.6.zh-CN.md#生图匹配与验收v122) | 在「ChatGPT / Codex → 接入设置 → 默认生图模型」选择预设或已有别名。 | 默认生图设置仅一行。无匹配独立渠道时仍可保存预设，保存后会提示。真实生成或改图可能计费，可通过请求日志核对转发型号及错误。 |

## 协议字段对照

对照上游 v0.4.32 的 `models.json` 与上述 OpenAI 固定快照，GPT-6.3 Astra 条目相同；6.2 Sol 相差优先级，6.2 Astra 相差优先级与说明。三者的协议部分相同。相比 V1.2.0 的共享 [coding.json](../src/ai_gateway/catalog/coding.json)，主要实质差异是 `model_messages`，而非窗口上限或 `comp_hash`。Codex 的 `instructions_template` 是实际指令内容，`confirmation_policies` 用于转发的工具确认文档。保留同一型号的整组协议数据，避免把其他型号的协作、确认或持续模式指令拼在一起。

| 协议片段 | 核对字段数 | 行为 |
| --- | ---: | --- |
| [GPT-6.2 Sol](../src/ai_gateway/catalog/gpt-6.2-sol.json) | 43 | 保留 Sol 的 approvals、guardian_v2 和协作配置，持续指令为空。 |
| [GPT-6.2 Astra](../src/ai_gateway/catalog/gpt-6.2-astra.json) | 43 | 基础指令与 6.2 Sol 一致，自动评审、多代理和确认策略不同，持续指令为空。 |
| [GPT-6.3 Astra](../src/ai_gateway/catalog/gpt-6.3-astra.json) | 45 | 使用独立指令、工具配置、持续指令和原版预算。若可用路由不兼容或用户关闭推理，一并移除持续档、持续指令和预算。 |

上表是各型号的字段数，不代表不同模型共用完全相同的值。只在用户选择的模型需要时载入对应片段。公开目录不新增账号套餐、升级、推荐、优先级等外部约束。已选名称、顺序和展示字段由 Hub 生成；用户的单模型覆盖、厂商多模态开关和协议限制照常生效。参见[具体适配](../src/ai_gateway/catalog/capabilities.rs)、[动态模型](dynamic-codex-models.zh-CN.md)和 [OpenAI 持续模式说明](https://learn.chatgpt.com/docs/long-running-work?surface=app)。

[离线核对脚本](../scripts/check-codex-models.py)要求本地文件来自固定快照。先准备上述公开 `models.json`，执行 `python scripts/check-codex-models.py <文件路径>`，只比对目标字段。仅在确认维护数据时追加 `--write` 重建三个片段；升级快照需先复核来源、校验值和字段变化。构建与运行不拉取远端目录。署名、许可与本地删改见[第三方说明](../THIRD_PARTY_NOTICES.md)。

## 二开保留核对

依据[二开总表](customizations/README.md)和本批改动范围核对；以下是源码范围与兼容性判断，不代表逐端实机验收。

| 编号 | 保留与衔接 |
| --- | --- |
| TC-001、007、029、030 | 本批只提升产品版本并更新协议数据署名，沿用 Windows 封装、增强启动、更新与客户端管理；无新增平台。 |
| TC-002～005、011～014、020、021 | WorkBuddy、天工、WebStorm、NVWA 的专用渠道、订阅认证、调用协议与重试不变；普通编辑器中的别名建议不接管推理请求。 |
| TC-006、008、015 | 只吸收本页选定内容。普通模型发现保留地址修正、来源校验和手动覆盖；独立目录的成功不证明对话地址应补版本。 |
| TC-009、010、016～019 | 网页导入、保存并发保护、导航、Skill/MCP、客户端复用及小分队逻辑保留；模型页继续只保存选中来源。 |
| TC-022～027 | 协助、搭档、历史、远程、XshellB 和上下文偏好入口不变。复用网关目录的调用方可得到更新的协议数据；不写用户偏好。 |
| TC-028、031 | 不恢复已移除的工作台，不改变预测触发、查询缓存或独立模型设置。 |

## 验证和回退

三个片段与固定快照逐字段核对通过。Windows 离线定向测试 59 项通过，含模拟 HTTP、原路径回退、脱敏、Claude 映射与档位、模型来源及 GPT 目录输出。未启动实际 Hub、ChatGPT / Codex、安装器或真实上游，macOS 未执行。具体测试包与验收边界见 [V1.2.1 记录](releases/v1.2.1.md)。不迁移旧配置，回退可备份后恢复 V1.2.0；新版已保存的显式映射保留，旧版不包含新模板和获取策略。
