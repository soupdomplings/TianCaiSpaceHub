# 动态 Codex 可见模型

## 预测模型与推理强度（V1.1.19）

在「接入设置 → 模型与请求」开启[显示预测消息](customizations/codex-predictions.md)。默认跟随主对话的模型、渠道与推理强度，可只选强度，也可固定一个「模型 · 渠道」。切换模型后强度恢复跟随。旧配置若选过具体模型，升级后仍使用该选择。无法确定原渠道或所选档位不支持时暂停预测，不自动更换同名模型。

首次开启后请完全退出客户端再增强启动，并确认「常规 → 编辑器」中的预测开关已打开。预测使用当前有效上下文，可能包含较早的消息、压缩内容及工具结果；选择其他渠道会将这些内容交给它，可能额外计费。[配置兼容、数据范围与回退](customizations/codex-predictions.md#配置与维护)。

## 预测模型与推理强度（V1.1.17）

以下为 V1.1.17 和 V1.1.18 的历史行为。

「接入设置 → 模型与请求」可单独为[显示预测消息](customizations/codex-predictions.md)选模型和渠道。先在「模型」保存对话模型，选择器只列出启用的普通来源，按「模型 · 渠道」区分同名项。预测不跟随主对话的临时模型变化。切换来源后恢复「模型默认」，可再从该渠道对应的模型档位中选择。模型、渠道或档位失效后暂停，无自动替换。

开关默认关闭。首次打开后需完全退出客户端再增强启动；之后改变模型或强度从下一轮生效。每次生成建议都可能额外消耗所选渠道额度。[配置兼容、数据范围与回退](customizations/codex-predictions.md#配置与维护)。

## Windows 滑动开关（V1.1.15）

用户反馈 V1.1.14 离屏显示为滑块，实际窗口却为方块。[WebSocket](../src/gui/codex_tab.rs)和 [Hub 请求压缩](../src/gui/codex_tab/context_settings.rs)统一使用 Hub 自绘开关。开关的状态与提交结果同步，保存失败回到原值。WebSocket 仍在重启客户端后生效，Hub 请求压缩仍立即生效。沿用原配置，无需迁移。

[控件和验证边界](development/desktop-visual-system.md) · [本批记录](releases/v1.1.15.md)。回退 V1.1.14 会恢复原生按钮，可能再次显示方块。

## 接入设置的布局与说明（V1.1.14）

在「ChatGPT / Codex → 接入设置」，WebSocket 和 Hub 请求压缩改用滑动开关。右侧标明各自的生效时间：WebSocket 重启客户端后生效，默认生图模型下次生图时生效，Hub 请求压缩立即生效。点各行的「i」查看完整说明，包括 WebSocket 回退、生图路由和请求压缩的适用条件。压缩行始终显示 80 MB 阈值及可能额外消耗额度的提醒。

「客户端上下文与思考强度」右侧显示当前摘要、展开箭头和未保存或磁盘冲突状态。展开后，上下文大小与自动压缩阈值按两列排布。思考强度仍与这两项一起保存；收起保留草稿。磁盘配置有变化时，载入磁盘值会替换草稿，保存前继续核对路径与原值。

「维护」右侧的「更多」可展开或收起配置文件和恢复操作。「配置文件」行右侧可查看或隐藏目录。展开后，「打开配置文件夹」与目录同排；有多个配置位置时先选目标。模型目录与配置目录不同时分行显示，长路径可悬停查看完整值。恢复仍需确认。

入口：[接入设置](../src/gui/codex_tab.rs)、[上下文与压缩](../src/gui/codex_tab/context_settings.rs)、[默认生图模型](../src/gui/codex_tab/image_model.rs)、[配置文件区](../src/gui/client_header.rs)。沿用原配置和生效规则，无须迁移；回退到 V1.1.13 可恢复上一版布局。编译及离屏核对结果见[本批测试记录](releases/v1.1.14.md)，Windows 和 macOS 实机待用户验收。

## ChatGPT / Codex 接入设置（V1.1.13 · P01–P04）

「接入设置」按日常操作分为三组，页头仍保留「增强启动」。

| 分组 | 操作与生效方式 |
| --- | --- |
| 接入 | 首行「Hub 接入配置」在尚未接入或需要更新时提供「初始化 Codex 配置」或「更新 Codex 配置」。已初始化时只显示状态文字。该状态仅核对接入配置，不判断登录或模型请求是否可用。「优先使用 WebSocket」单独保存，重启客户端后生效。 |
| 模型与请求 | [默认生图模型](../src/gui/codex_tab/image_model.rs)下次通过 Hub 生图或改图时生效。客户端上下文与思考强度须保存并重启客户端。[Hub 请求压缩](#大请求自动压缩v1085)独立保存，立即生效。保留生图路由说明和压缩适用渠道、80 MB 阈值及额外额度消耗提示。 |
| 维护 | 「检查与修复」和「会话历史」并排显示。「更多」展开后可查看配置目录、打开文件夹或恢复原有配置；恢复继续沿用原确认和可用条件。 |

「客户端上下文与思考强度」默认收起，摘要显示模型默认值或自定窗口／阈值及已选档数。展开修改后出现「保存上下文与思考强度」，有可提交的编辑时优先突出保存。收起保留输入并标记「未保存」。外部修改与草稿冲突时暂停保存，显示「载入磁盘值」；载入会放弃本次草稿。成功保存后收起并标记「待重启」。切换生图模型或请求压缩不会替用户保存这份草稿。

入口：[接入装配与状态](../src/gui/codex_tab.rs)、[上下文编辑器](../src/gui/codex_tab/context_settings.rs)、[共用配置目录](../src/gui/client_header.rs)。沿用原配置字段、路径和保存前核对，无迁移；回退旧版恢复原布局。已增加 Windows 原生离屏检查，覆盖首次、待更新窄窗、已初始化、维护展开和草稿冲突；编译与运行结果以管理会话的集成记录为准。真实客户端和 macOS 待用户验收。

## 桌面模型与压缩设置（C02、C05）

自 [V1.1.12](releases/v1.1.12.md) 起，在「ChatGPT / Codex → 模型」左侧悬停任一模型，点击[行尾「×」](../src/gui/model_list.rs)即可从可见列表移除该项，也可用 Tab 聚焦行尾按钮后按 Enter 或空格，或直接取消右侧同一模型的勾选。两种操作都只改本次可见清单，保存后生效，来源渠道的模型及别名保留。「放弃新建」只关闭新建行。搜索时「匹配」统计当前渠道的候选，「已选」统计所有渠道选中的不同模型；切换渠道或移除条目不清空其他选择。「有未保存的修改」表示清单或明确选定的来源仍待保存。有修改时「保存模型列表」变为主色，未改时仍可点击重试同步；保存期间暂时锁定两侧编辑，未能确认保存时保留输入。

外部仅调整清单顺序也算更新，与保存时的顺序核对一致。没有草稿时跟随新顺序；本地已改勾选或重新指定同名模型的来源时，两侧保留同一份草稿，左侧移除也只作用于这份草稿。「载入更新」会放弃本地选择并显示外部清单；保存前仍严格核对清单及待追加的模型来源。离屏断言覆盖外部重排、重勾同名模型后外部更换清单及移除、载入。

「接入设置」里客户端上下文按 Token 计算，修改后保存并重启客户端。「Hub 请求压缩」开关独立写入，成功后立即生效；默认开启、80 MB 阈值、额度消耗和适用渠道沿用[大请求自动压缩](#大请求自动压缩v1085)的规则。两组设置互不代为保存。

入口：[模型选择器](../src/gui/codex_models.rs)、[可见清单](../src/gui/codex_tab.rs)、[上下文编辑器](../src/gui/codex_tab/context_settings.rs)。配置字段不变，无须迁移；回退旧版恢复此前的移除入口和分组。已补 Windows 合成离屏断言，编译与运行结果以管理会话的集成记录为准，真实客户端和 macOS 待验收。

## 厂商模型的多模态输入（V1.1.3）

在「模型与渠道 → 新增 / 编辑大模型厂商」的模型列表最右侧点「多模态」。开启允许文字、图片和音频输入，关闭只允许文字。开关只改当前草稿，点原有的保存按钮统一生效；取消则放弃本次修改。旧配置、厂商预设、手工添加、批量添加和新获取的型号均默认开启。同一厂商重新获取列表时，保留仍在列表中的上游型号的开关和映射。删除并重新添加按新模型处理。

例如已接入的 MiniMax-M4 不用删掉重加。模型的上游名和映射名共用开关，开关不改变上下文、思考强度、原图精度和图片生成工具。保存已选模型的输入设置后，Hub 会在后台请求刷新受管目录；如果桌面客户端仍显示旧能力，完全退出客户端后再增强启动。只在厂商中添加的新型号仍需按下方流程加入客户端可见列表。

- [表格](../src/gui/provider_form.rs)与[厂商保存](../src/gui.rs)按上游 ID 在各自厂商的 [`textOnlyModels`](../src/ai_gateway/config.rs) 记录关闭项，空集合省略。回退旧版后恢复该版模板与 `supportsImages` 行为，旧版重新保存配置可能丢失关闭项。
- [桌面模型目录](../src/ai_gateway/catalog.rs)对普通厂商以开关为准，覆盖旧 `supportsImages` 的输入声明；关闭同时撤下图片和音频。账号登录、内置来源、专用渠道、本机协助和搭档独立目录沿用各自规则。
- 多个普通渠道公开相同模型名时，只要有一条启用的渠道允许多模态，桌面目录即可显示附件能力。[HTTP 选路](../src/ai_gateway/router.rs)跳过关闭项，纯文本保留原选路；[WebSocket 续接](../src/ai_gateway/websocket/mod.rs)重新检查原渠道，不能因附件转移已绑定的会话。
- 开关声明允许的输入类型，不改变上游实际识别能力。[Chat Completions 转换](../src/ai_gateway/transform/responses_to_chat.rs)保留图片和 `input_audio` 的数据与格式，原生 Responses 仍透传；Anthropic Messages 适配器不转发音频，缺少可用渠道时明确报错。测试范围见 [V1.1.3](releases/v1.1.3.md)。

## 远端模型保存到来源渠道（V1.0.86）

在「ChatGPT / Codex → 模型」选择已启用的渠道，点击「获取远端模型列表」，勾选所需型号后点击「保存模型列表」。仅获取时只更新候选项。保存时，Hub 把新勾选的远端模型追加到提供它的渠道，同时更新客户端可见列表。保存提示会显示实际追加数量。未勾选的远端型号不会整批导入，取消勾选或从客户端列表移除也不会删除渠道原有的模型和别名。

如果以前已经保存了 `gpt-6.3-astra`，但请求提示 HTTP 422 且找不到渠道，请在目标渠道重新获取列表。确认返回的型号已勾选，直接保存即可。已有可见 ID 缺少可用路由时，Hub 会从本次获取结果中补齐唯一匹配的来源。若多个渠道都提供同一型号，请在目标渠道取消勾选后再勾选，明确要更新的渠道。多个已启用渠道提供同一型号时，实际请求仍按[现有规则](#当前行为模型列表与渠道)选路。

[勾选控件](../src/gui/codex_models.rs)记录勾选时的渠道，切换搜索或渠道后仍保留。[保存逻辑](../src/gui/codex_tab.rs)先读取最新配置，核对可见模型列表及[待追加模型的来源](../src/gui/codex_model_catalog.rs)，在一次带版本校验的配置保存中写入，再请求客户端刷新。来源同名冲突、停用、移除或其配置已变化时，停止写入并保留草稿。重新获取后再保存。原有的[目录地址修正](customizations/provider-url-recovery.md)仍独立生效。

沿用 `codexVisibleModels` 和渠道的 `models` 字段。旧版本仍能读取已保存的数据，但不会为新勾选的远端模型补齐渠道。如需撤销新增的渠道型号，请在「模型与渠道」编辑相应渠道。验证范围与安装包见 [V1.0.86 交付记录](releases/v1.0.86.md)。

## 大请求自动压缩（V1.0.85）

「ChatGPT / Codex → 接入设置 → 模型与请求 → Hub 请求压缩」默认开启，升级保留原选择。修改后立即生效，无须重新初始化。关闭开关即可停用 Hub 的自动压缩，客户端按 Token 计算的压缩设置独立生效。

同一轮里，工具返回结果后，客户端可能再次请求模型。Hub 在**每次实际转发前**检查请求体，达到 80 × 1024 × 1024 字节时才尝试压缩。已经开始的回复流不会被打断。Hub 保留最新输入或最近一组完整的工具调用和结果，只把更早的历史交给同渠道、同模型处理。客户端本地历史保持原样。

1. [网关](../src/ai_gateway/large_request.rs)在较早历史末尾追加 [`compaction_trigger`](https://developers.openai.com/api/docs/guides/compaction)，通过普通 `/responses` 发起流式压缩，设置 `store: false`。上游返回完成状态且包含非空加密压缩项时，Hub 将完整输出与保留的最新内容拼接。拼接后主请求确实变小才使用。
2. 只有 HTTP 400 或 422 明确拒绝 `compaction_trigger` 时，才向同一渠道的 `/responses/compact` 再试一次。成功后同一缓存组优先使用独立接口。两次尝试共享渠道超时预算，最长 120 秒。
3. 收到 HTTP 413、普通回复、无效密文、流中断或压缩后请求未变小，Hub 沿用本次压缩前的输入，暂停尝试 5 分钟。若主请求明确报告压缩密文无效，Hub 按[既有规则](#转发和复用)清除缓存并用原始历史重试一次。

适用于有可靠会话标识、完整历史且可分出较早内容的 OpenAI Responses 或 ChatGPT 账号 HTTP 请求。[跳过条件、缓存范围与配置](#大请求自动压缩v1084)沿用 V1.0.84。首次压缩需要上传较早历史，可能增加等待时间和额度消耗。如果历史本身已经过大，或最新工具结果单独就超过渠道限制，仍可能收到 413。可在[请求日志与事件](ai-gateway-request-log-detail-patch.zh-CN.md#转发前压缩v1085)判断是否压缩成功。验证范围见[本版交付记录](releases/v1.0.85.md)。

## 大请求自动压缩（V1.0.84）

「Hub 请求压缩」（原「上游请求达到 80 MB 时自动压缩会话」）默认开启。Hub 按实际发往上游的请求体大小判断，沿用请求日志的单位（80 × 1024 × 1024 字节）。不必打开请求日志。请求字节数和 Token 数没有固定换算关系。

当请求达到阈值时，Hub 在转发本轮请求前，尝试调用当前上游的 `/responses/compact` 压缩上下文。Hub 校验压缩结果后再使用，且仅限同一会话、同一模型和同一渠道。压缩可能消耗额外额度。该操作只影响网关转发的内容，客户端会话文件保持原样。

适用范围为 ChatGPT / Codex 通过 Hub 发往普通 OpenAI Responses 或 ChatGPT 账号渠道的 HTTP 请求。渠道需支持压缩接口。渠道不支持、压缩失败或结果未通过校验时，Hub 保留原输入。80 MB 是触发阈值，实际请求上限由渠道决定。单次加入大附件时，原请求和压缩请求都可能超限。

开关保存在 [Hub 配置](../src/ai_gateway/config.rs) 的 `[aiGateway]` 下，字段为 `codexAutoCompactLargeRequests`。旧配置缺少此项时默认启用，之前手动关闭的设置在升级后仍然有效。取消勾选即可关闭。切换会单独保存并立即生效，无须初始化或重启客户端。[设置界面](../src/gui/codex_tab/context_settings.rs)保留未保存的 Token 草稿，「载入磁盘值」和「保存上下文设置」仍只处理下文两个客户端字段。

验收时可用支持压缩的渠道，在长会话中观察本轮请求达到阈值后的转发体积和回复，确认最新输入及工具结果仍可用。再关闭开关，核对重启 Hub 后仍为关闭状态。实际客户端和渠道待用户验收。

### 转发和复用

Hub 在每次[构建 HTTP 请求](../src/ai_gateway/providers/openai_responses.rs)后检查实际字节数。达到阈值时，[网关](../src/ai_gateway/large_request.rs)以最新用户输入或最近一组工具调用为分界，保留分界后的内容。并行调用及其结果成组保留。压缩接口只收到较早、已经完成的历史及模型、指令、工具定义等必要参数。请求由原渠道处理，不更换模型。上游[独立压缩接口](https://developers.openai.com/api/docs/guides/compaction)返回的完整 `output` 包括加密的压缩项，也可能保留部分原消息。Hub 将这些内容按原顺序与最新内容一起转发。

关闭开关、缺少可靠的对话标识、没有可分离的历史、工具调用不成对、已有服务端上下文管理、增量引用或包含 `configuration_update` 等不兼容项目时，沿用原请求。WebSocket、其他上游协议、本地辅助、专用客户端入口及手动压缩请求不走这项处理。客户端原有 Token 阈值仍然生效。客户端历史和上下文用量显示可能与上游实际接收的内容不同。

只在内存中复用结果。会话、渠道、账号、模型、指令和工具定义要一致，旧历史也必须逐项匹配。修改已压缩的历史时，Hub 会重新评估。后续内容再次增长到阈值，可以把上次结果和新增历史一起压缩。缓存最多 8 组，空闲 30 分钟后在下次取用时淘汰，重启 Hub 后清空。单次压缩响应上限为 24 MiB，请求超时取渠道设置且最长 120 秒。

压缩接口不支持、超时、返回无效或未缩小请求时，继续使用压缩前的输入，对同一组请求暂停尝试 5 分钟。对话接口明确返回 HTTP 400 且拒绝压缩密文时，清除对应结果，改用完整原始输入重试一次。压缩和正常请求均有可能超过渠道上限。查看[日志和排查方法](ai-gateway-request-log-detail-patch.zh-CN.md#转发前压缩v1084)。

## 大请求自动压缩（V1.0.83）

[V1.0.83 的历史交付](releases/v1.0.83.md#使用与验收)曾在本轮结束且会话空闲后向桌面端请求压缩。V1.0.84 已移除该触发方式。

## Persistent mode 与官方配置核对（V1.0.73）

选择并保存 `gpt-6.3-astra`（或指向它的别名），完全退出 ChatGPT / Codex 后点「增强启动」。在原生模型选择器点滑杆旁的 **∞** 才会为任务选择持续模式。已有自定义档位时，可在客户端「设置 → 通用 → Persistent mode」开启入口。普通回复继续使用现有推理强度。参见[官方长任务说明](https://learn.chatgpt.com/docs/long-running-work?surface=app)和[迁移、恢复条件](customizations/codex-startup-repair.md#增强启动与-persistent-modev1073)。

2026-12-12 按 [Codex 官方配置参考](https://learn.chatgpt.com/docs/config-file/config-reference)、[配置 Schema](https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/config.schema.json)、[官方模型协议数据](https://raw.githubusercontent.com/openai/codex/main/codex-rs/models-manager/models.json) 和 Windows 版 26.1209.4107.0 的静态偏好、模型选择器核对。官方 main 为滚动版本，以下为本次核对结果。

| 范围 | 旧行为与处理 |
| --- | --- |
| 桌面偏好 | 原六档名单漏掉 `persistent`。模型的 `supported_reasoning_levels` 和桌面 `enabled-reasoning-efforts` 要同时允许。通用 Schema 把 `desktop` 作为客户端自管配置；没有单独的 `features.persistent_mode`。不改 `model_reasoning_effort`。 |
| 模型能力 | 原先 6.3 Astra 继承了 6.2 的六档。现在识别实际上游，6.3 Astra 默认仍为 low，另声明持续模式、音频输入和持续任务预算。6.2 与 6.3 使用新工具名 `request_user_input_async`、`send_message_to_user_async` 等，保留 `clock`。 |
| 上下文 | 6.3 / 6.2 Astra 默认 272000，6.2 Sol 及 6.1 Sol / Terra 为 500000。上述型号当前官方目录的 `max_context_window` 为 872000，曾给 6.2 写的 1000000 不再作为默认。保留用户显式设置；顶层 `model_context_window` 和 `model_auto_compact_token_limit` 均有效。 |
| 网关与搜索 | `model_provider`、`model_providers.*.model_catalog_url`、`wire_api="responses"`、`chatgpt_base_url`、`api_key_model_discovery`、`standalone_web_search`、`supports_standalone_web_search` 仍有效。Hub 已用顶层 `web_search="live"`，无需写旧的 `features.web_search*`。 |
| 速度与功能 | `features.fast_mode` 仍有效；`ultrafast_mode` 是速度功能，和推理档 Ultra、持续模式不同。原有 `features.apps=false` 与命令详情模式属于 Hub 本地接入策略，不能据此推断官方登录账户的功能状态。 |

[Codex 客户端协议](https://raw.githubusercontent.com/openai/codex/main/codex-rs/protocol/src/openai_models/reasoning_effort.rs)与[公开 Responses 持续推理 API](https://developers.openai.com/api/docs/guides/persistent-reasoning)的请求编码不同。前者可以出现 `reasoning.effort="disabled"`，后者使用 `reasoning.experimental.persistent.deadline="24h"` 和 `clock`，省略固定 effort。Hub 按客户端原始请求转发，不主动填入 24 小时任务或改写普通请求。真实上游是否接受须实测。[测试交付与验收](releases/v1.0.73.md)。

本轮模型与渠道调整纳入 [V1.0.36 Windows 本地测试](releases/v1.0.36.md)，含从旧版覆盖升级及桌面列表刷新观察步骤。

从 CC Switch 切换后仍只显示旧模型，以及 V1.0.38 保存与刷新提示的验收，见 [V1.0.38 Windows 本地测试](releases/v1.0.38.md)。

如果要改变对话中出图或改图用的型号，见[默认生图模型](ai-gateway-image-generation-5.5-5.6.zh-CN.md)。无需把图片模型加入聊天模型列表。

## Codex 上下文设置（V1.0.70）

V1.1.1 在「ChatGPT / Codex → 接入设置」增加「思考强度」多选。首次没有偏好时六档全选，已有列表按原值回填。日常在 ChatGPT 内随时切换已勾选的可用档位，无需重新保存 Hub 设置。三项共用「保存设置」，成功后在原位置提示。保存后完全退出并重新打开 ChatGPT / Codex；建议先开新会话验证，再切回旧会话。客户端可能保留会话自己的选择，Hub 不改写历史消息或线程快照。

| 设置 | 当前接入目录 `config.toml` 键 | 用法 |
| --- | --- | --- |
| 上下文大小（Token） | `model_context_window` | 按渠道支持的容量填十进制正整数，例如 `128000`。留空恢复默认。 |
| 自动压缩阈值（Token） | `model_auto_compact_token_limit` | 正整数或留空。由客户端执行，与 Hub 的 80 MB 开关独立。 |
| 思考强度 | `desktop.enabled-reasoning-efforts` | 勾选 `low`、`medium`、`high`、`xhigh`、`max`、`ultra`，至少保留一档。原有 `persistent` 和自定义项单独保留；不改当前的 `model_reasoning_effort`。 |

窗口和阈值是 [Codex 全局配置](https://learn.chatgpt.com/docs/config-file/config-reference)，可用档位来自桌面偏好。Hub 先按渠道解析别名，再对非 GPT 模型生成目录：

- 有上下文设置时，将其用作窗口和上限，可用比例为 100%。旧版未识别型号的窗口和上限都为 32768，[客户端取较小值](https://github.com/openai/codex/blob/main/codex-rs/models-manager/src/model_info.rs#L17)后再按 95% 计算，约为 31K。现在未填写时，已知模型保留模板值；通用第三方模板沿用 Responses 的 272000，不再声明 32768 上限。此默认值不是上游容量保证，实际限制以渠道为准。
- 通用第三方模型使用勾选的普通档位，专用模板只保留勾选且支持的档位。例如默认全选时，DeepSeek V4 可在客户端切换 `low/high/max`；只勾选 `medium/xhigh` 时该模板没有交集，需勾选它支持的档位。模板默认档被移除时改用剩余首档。支持的会话选择直接透传，DeepSeek/Kimi 原生 Responses 将旧请求的 `medium` 映射为 `high`，`xhigh`、`ultra` 映射为 `max`，DeepSeek 兼容 Chat 使用 `high/max`。
- 专门配置的模型窗口和上限、禁用推理的模型或 Chat 渠道、天工分享的原生参数优先。GPT 目录沿用自己的能力参数。天才搭档与本机协助的独立目录不读取这组桌面默认值。

Hub 从磁盘预填，刷新保留草稿。任一项外部变化时可用「载入磁盘值」替换草稿。保存前核对路径、三项原值和文件后改，备份并原子写入后回读，保留其他分组和注释。数字可清空，普通档位可全部勾回或恢复原组合，也可核对同目录 `config.toml.bak`。回退旧版时客户端配置仍在，旧网关可能重新限制未知型号。

模型列表和会话返回相同来源的 ETag；读取列表时重读设置，普通请求复用快照。修改窗口或强度后使快照失效，仅清理当前 Hub 受管动态目录的 `models_cache.json`，不接管第三方静态目录。入口：[目录构建](../src/ai_gateway/catalog.rs)、[能力与档位](../src/ai_gateway/catalog/capabilities.rs)、[网关](../src/ai_gateway/handler.rs)、[本批验证](releases/v1.1.1.md)。

上下文设置与客户端初始化独立。Hub 启动时根据接入状态同步地址。 [Hub 启动时同步 ChatGPT 地址](customizations/codex-startup-repair.md#hub-启动时同步-chatgpt-地址)

设置界面和配置读写分别记录在 [Codex 设置界面](../src/gui/codex_tab/context_settings.rs) 和 [Codex 配置读写](../src/codex_app_config/context_settings.rs)。

V1.0.70 已通过 Windows GUI 测试编译。离线验证了读取与回写、清空单项、保留其他配置及注释、拒绝无效或过期保存，以及原有渠道状态读取。真实客户端重启和新会话上下文表现待用户验收。

## 当前行为：模型列表与渠道

ChatGPT / Codex 客户端只保存希望展示的模型 ID（`codexVisibleModels`）。「模型与渠道」保存每个厂商的地址、认证、协议、模型和别名。同一个 ID 只需添加一次，模型页、天才搭档和小分队导入均不会因为添加普通 Codex 模型而复制渠道或凭据。

例如，A、B 都公开 `team-model`，在 Codex 勾选一次即可。发送时 [网关](../src/ai_gateway/router.rs) 在启用且声明该 ID 的适用渠道中选路：优先沿用当前会话仍健康的渠道，否则按现有健康状态及优先级选择。若选中 B 且其映射为 `team-model → upstream-b`，发给 B 的是 `upstream-b`。渠道停用、改密钥或改映射后，后续请求按当前配置处理。没有可用渠道时返回模型未配置，不把其他相近名字当作同一个模型。

- [模型页](../src/gui/codex_model_catalog.rs)可勾选渠道中已有的模型或公开别名，也可[获取远端列表并保存所选型号](#远端模型保存到来源渠道v1086)。若远端未列出，可在「模型与渠道」完善相应厂商。V1.0.38 起取消模型页手填 ID，曾经手填并保存的 ID 仍可保留或移除。
- [天才搭档](customizations/genius-buddy.md) 根据渠道实际声明识别模型。多个渠道提供同一 ID 不必为 Codex 选一家；前缀命中不同模型仍需选择。
- [小分队导入](hub-external-import.md) 首次导入可建立真正的来源渠道；选择多个普通 Codex 模型只增加相应的可见 ID。同一 ID 从不同渠道加入仍是一条。同一来源分批导入会补充模型，之前通过该渠道使用的其他模型不会因本次未勾选而被移除。
- 仍读取旧列表和旧版本生成的随机别名，不批量迁移、改名或删除历史渠道。天工、WorkBuddy 的显式宿主分享继续保留对应身份，其他客户端的原生模型写入方式不变。回退到旧版可继续读同一配置；旧版本再次添加普通模型可能重新生成副本。

ChatGPT / Codex 的「模型」页已移除批量勾选渠道模型的「同步渠道模型」按钮。仍可在右侧按渠道勾选，也可先点「获取远端模型列表」补充当前渠道的候选，再点「保存模型列表」。原有清单无需迁移；使用旧版可恢复该按钮。

### 空列表直接勾选并保存（V1.0.61）

左侧为空时即可在右侧勾选多个模型，切换渠道后继续勾选，最后点「保存模型列表」。同一模型跨渠道只列一次。保存非空清单会启用 Hub 模型网关。早期版本已经留下清单但网关关闭的，再保存一次即可。清空清单时保留网关原有开关，其他使用该网关的客户端可继续工作。

保存后，Hub 核对当前 ChatGPT / Codex 的模型来源。若已接入本 Hub，但旧配置缺少模型目录地址或发现开关，会备份并补齐缺项。已有自定义目录、CC Switch 目录或手动禁用的发现开关会显示对应提示。首次接入仍从「接入设置」初始化。客户端文件写入失败时，Hub 保留本次已选模型并给出错误详情。处理文件占用或权限后可直接再次保存。

离线回归覆盖空清单跨渠道勾选、重新打开、客户端配置写入失败后重试，以及从临时客户端配置读出目录地址并取得已保存的模型。真实客户端菜单待用户验收。可在已接入 Hub 的电脑上直接从空列表勾选两项并保存，然后打开 ChatGPT 的模型菜单核对两项名称。

### 从 CC Switch 切回 Hub 后，ChatGPT 只显示旧模型

如果 Hub 已提示保存，但增强启动后仍只显示 CC Switch 里的一个模型，不必清空 `.codex`。CC Switch 可在 `config.toml` 顶层设置 `model_catalog_json`，指向它生成的 `cc-switch-model-catalog.json`。早期 Hub 即使已经切换了提供方，也可能留下这个静态目录引用。参见 [CC Switch 官方路由说明](https://github.com/farion1231/cc-switch/blob/main/docs/guides/codex-kimi-routing-guide-en.md)。

1. 如果 CC Switch 仍在接管 Codex，先关闭这项接管，以免它再次写回。完全退出 ChatGPT。
2. 在 Hub 的「ChatGPT / Codex → 接入设置」初始化或更新配置；在「模型」中勾选并保存要显示的模型。已经勾选正确的，无须先删后加。
3. 从 Hub 增强启动，在 ChatGPT 的新对话模型菜单核对结果。不用先普通启动一次。

[初始化逻辑](../src/codex_app_config/cc_switch.rs)仅在激活默认 Hub 网关时解除顶层引用，匹配当前 Codex 目录内该官方文件的路径，即使文件已经丢失也可处理。其他位置的同名文件、自定义目录或 profile 配置不处理。保留 CC Switch 文件、自定义模型设置和原项目／会话；不改 CC Switch 自身的数据库。使用 Hub「恢复配置」时，若仍使用这份 Hub 接入且没有另设目录，按记录放回原引用；用户后来设置的新目录优先。

### 旧版内置选择如何继承

从早期选择器（`4de68d6`）到移除「内置与其他模型」前（`7952c60`），勾选后保存的字段始终是 `[aiGateway].codexVisibleModels`，没有另一张“已勾选的内置模型”表。升级时直接读取这份有序清单，进入客户端列表及网关目录；不需要用户重新勾选或先保存，也不在启动时改写配置。厂商候选只负责添加，不能反过来筛掉已经选的 ID。旧清单缺失或明确为空都不补默认值。

例如，升级前有映射的公开 ID 沿用原上游；没有渠道的旧内置 ID 也保留，等用户配置匹配渠道后就能调用。原内置清单中曾有、如今已无独立模板的 ID（如 `gpt-5.4-mini`）仍按原名展示，其能力按下文的保守配置描述。用户后来移除的选择不会在下次启动时复活。

### 已打开的 ChatGPT / Codex 能否立即选新模型（2026-11-18 评估）

- Hub 的 [模型目录](../src/ai_gateway/handler.rs) 每次请求都读取当前配置并返回对应 ETag。客户端只要重新请求就能取得新目录，无需重启 Hub。
- [模型页保存](../src/gui/codex_tab.rs) 先把有变化的列表写入 Hub；每次点击都会尝试[刷新 Codex](../src/web/codex_app.rs)，未改动时只重试刷新。若 Hub 已是当前提供方，但仍被 CC Switch 的静态目录覆盖，会提示去「接入设置」更新配置；模型页本身不修改第三方配置。否则清理模型缓存，已连接时尝试 App Server 的 `model/list`。未连接、刷新出错和后端已回读分别提示；回读成功不等于桌面选择器已经采用新目录。搭档和批量导入走自己的写入入口。
- 运行端返回完整清单时会核对已保存的 ID，返回空清单而 Hub 已选择模型时也会提示首个缺项。运行端还有下一页或有条目缺少标识时，提示清单不完整，可在客户端模型菜单核对。
- 只读核对 Windows 桌面版 `26.1103.7773.0` 的安装资源：选择器的数据查询设置五分钟新鲜期，允许窗口重新获得焦点时按策略刷新，显示结果还会结合当前客户端的模型配置过滤。五分钟不是刷新倒计时，也不保证重新展开菜单会发送请求。[OpenAI 的 App Server 协议](https://learn.chatgpt.com/docs/app-server#models) 提供查询模型的接口；[OpenAI 关于模型目录的说明](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference) 提醒返回值也可能来自缓存。
- **建议的体验（尚未实现）**：已接入同一 Hub 的增强启动窗口，下次打开模型菜单时，按需同步一次发生变化的目录；按当前窗口实际读到的模型 ID 判断是否完成，不清空当前选项、不替用户换模型、不重载聊天。首次接入或切换运行端需单独验证。普通启动由客户端控制刷新，不能保证点击即更新。
- 验收应在同一个已打开的会话中，分别经 Hub 模型页、搭档及批量导入添加模型，再从原生菜单选择；检查移除的项目也消失、当前回复未中断。网关目录离线验证不等同于这个验收。未启动真实客户端，macOS 尚未核对。

### GPT-6.2 能力模板

旧版沿用 6.0 / 6.1 模板并单独设置上限。V1.0.73 起只为选中的模型生成[协议字段](../src/ai_gateway/catalog/capabilities.rs)，具体差异见上方官方核对表。

## Fast 与 Ultra 的独立界面资源适配（V1.1.1）

Windows 本机样本 `OpenAI.Codex 26.1215.5372.0` 将界面放在单独的 `webview.asar`。原来的数字脚本路径仍能拦截，但 Fast 界面把认证判断移进缓存函数、请求改为直接调用模块成员，Ultra 从查询前的变量移到模型列表筛选中。旧适配器在这批脚本上四类匹配均为零。即使配置里已有 Fast 和 Ultra，菜单也可能缺项。另有一条独立路径负责按模型恢复已选速度。

完全退出客户端，再从 Hub **增强启动**。本次只适配加载进内存的脚本。使用 Hub 受管的本机 `ai-gateway`、`features.fast_mode=true`，并在「接入设置」的多选中保留需要的思考档位。Fast 是速度，Ultra 是思考强度；两者均取决于模型与渠道，不能用某个模型未提供 Fast 证明适配失败。

- Fast 在认证缓存读取之后按本地主机判断，避免同一认证切换主机时沿用错误状态。界面、请求和已保存速度的恢复仍执行原有模型筛选、加载、重试、缓存及 requirements 计算，不代选 Fast，也不向请求补写速度。
- Ultra 同时核对模型列表和主机初始化。新列表按会话指定的 Provider 优先，其次使用默认配置；Hub 分支只对本机自定义 `ai-gateway` 且非团队目录生效。显式关闭查询、用户取消勾选或模型不支持时不补回 Ultra。保留客户端自身的可用性判断，不改账号偏好。

[增强脚本 v27](../src/codex_app_enhanced.rs) 复用[响应拦截](../src/codex_app_enhanced/model_controls.rs)和[适配器](../assets/codex-repair/renderer-adapter.js)，不按版本号白名单选择。新旧布局混合或重复匹配时跳过该项；`fastRestore` 与 `ultraHost` 单独记录，源码标记仍为 v2。退出客户端即可结束本次内存适配，无新增持久配置。独立资源不走[深度修复](customizations/codex-repair-center.md)的安装文件替换。

从 9,594 份数字异步脚本筛出 173 份候选，实际匹配 Fast 界面 6 处、请求 7 处、速度恢复 5 处，Ultra 查询及主机各 1 处。共 14 个不同模块通过内存语法和幂等检查。[本批验证](releases/v1.1.1.md#验证范围)仅覆盖离线行为及构建；是否显示、能否跨会话保留以及[实际请求档位](#fast-实际请求核对)由用户验收。

## 新版原生模型控制适配（2026-11-11）

历史记录：Windows Codex `26.1103.7773.0` 的数字异步资源适配由 V1.0.17 开发，纳入 [V1.0.18 本地测试包](releases/v1.0.18.md)。以下验证归属该版本。

该版前端改为 `webview/assets/async/<数字>.<hash>.js`，同一功能存在多份按需加载副本。原来仅拦截 `app-initial-*`、`use-service-tier-settings-*` 等命名文件，无法覆盖这些资源。现有 CDP 拦截器新增数字异步路径及 `initialize-app-host-services-*`，按实际函数结构适配每份已加载脚本；不依赖资源哈希或版本白名单。取消原先按 16 个同时暂停请求直接放行的限制，避免新版并行加载时漏掉模型控制；单资源大小和 10 秒放行截止点保持。

Fast 界面及请求读取分别适配新的模块成员调用、等价引号和认证比较顺序。例外仍要求当前 Hub 受管增强会话且 `hostId=local`；认证读取、requirements 查询、缓存参数、原速度转换函数、独立 Fast/Ultrafast 禁止项、React 加载和 memo 更新保留。不会把所有请求改为 Fast。

Ultra 同时处理模型查询和主机能力初始化：仅在本机自定义 Provider 范围增加例外，其他 Provider 沿用官方 gate `1186680773`。查询原 `includeUltraReasoningEffort`、已启用强度及真实 `supportedReasoningEfforts` 继续过滤。该版 Power 滑条已是原生实现，保留其模型组合和可用性计算；没有再套旧 `harborEnabled` 补丁或写入旧账号迁移偏好。旧版可识别的 Power 和账号失败 fallback 继续按原范围工作。

增强脚本更新为 **v26**，源码状态标记仍为 v2。`fastUi`、`fastRequest`、`ultraModels` 来自实际改写结果，`ultraHost` 独立记录；基础启动仍不等待可选页面或伪造 ready。“接入设置 → 检查与修复”的深度修复复用同一个新版模型适配器，但属于用户明确选择后的持久安装文件流程；普通“模型与速度选项缺失”只补基础配置、供下次增强启动使用。[修复中心审计](customizations/codex-repair-center.md#2026-11-11-新版检查修复审计) 另列其他专项适用状态。

对本机 `26.1103.7773.0` 原始资源只读提取后，实际命中 **7 份 Fast UI、7 份 Fast 请求、11 份 Ultra 查询、1 份主机能力初始化**，共 26 个前端文件。内存增强与持久候选两种输出分别语法校验，合计 52 次通过；代理和可信路径的实际主程序候选另各 1 次，总计 54 次。28 项 Node 隔离测试通过，覆盖启用范围、非本地主机、官方 Provider、真实能力、requirements、独立速度模式、memo 更新、幂等和歧义保留；Rust 增强 28 项、修复中心 12 项通过，增强另 4 项按既有要求忽略。证据保存在已忽略的 `target/codex-model-experience-20261111/`。这些结果不代表真实窗口、模型调用或修复部署已验收；Windows 实机和 macOS 仍待用户验收。

本机技能 HEAD 为 `ffe47a4f6416b7eb54e6afad6302c83c88809644`；本轮已 fetch 并审阅技能上游 `762c170bf5bf9dce1c15363472cf80cc5e4c3ae5` 的 26.1103 Model Experience profile、Fast/Ultra 行为测试和限制记录。保留技能两个既有本地改动，未执行技能安装入口。采用行为、文件与原内嵌工具来源分别记于 [provenance](../assets/codex-repair/provenance.json)，不将旧工具统一改标成新来源。

以下保留此前版本的模型管理及适配记录；当前脚本版本和新增资源范围以上段为准。

V1.0.16 当时的入口：ChatGPT / Codex → 模型。左侧是准备使用的可见模型清单，右侧始终是同一套按渠道搜索、获取、勾选的候选区；添加只在左侧产生唯一“新建模型”草稿，右侧不再切换到另一套通用表单。获取只把结果加入当前渠道候选，清除旧单模型搜索，不自动全部启用。勾选和“删除模型”均只改待保存清单，**保存模型列表**后生效；删除最后一项允许保存为空，不回退默认模型，不删除来源渠道。原手填输入也随删除清除，避免保存时重新添加；跨端复用仍沿原独立别名复制接口。

获取结果记录来源指纹，保存时核对所选候选的来源及原可见清单；后改则拒绝并保留草稿。列表更新从控件事件延迟到 UI tick，避免销毁正在处理的勾选控件。已有项只切渠道并清搜索，不再用选中模型名称隐藏其他候选。天工分享的 Codex 条目删除后，分享状态取消点亮，再分享恢复原别名。配置仍为原 `codexVisibleModels`，revision/锁/备份和其他专用渠道隔离不变。代码：`src/gui/{codex_tab,codex_models,clients,model_fields}.rs`；验证与新包见 [V1.0.16](releases/v1.0.16.md)。

天工内置来源的窗口、生成参数和 70% 压缩阈值由来源决定，覆盖通用目录默认；unary 压缩兼容及新版 v2 限制见 [天工专题](customizations/tiangong-builtin-models.md#codex-压缩兼容范围)。下面旧版入口和验证保留所属阶段。


2026-11-08 V1.0.2入口：ChatGPT/Codex工作区右上为原“增强启动”，下方“重新读取”强制刷新原状态。增强启动的预检查、等待关闭确认、失败恢复和原服务保持；模型/接入设置不再重复摆放启动。可见模型、初始化、历史和修复仍在本端原入口。布局/控件及验证见 [V1.0.2交付](releases/v1.0.2.md)、[V1指南](v1-desktop-guide.zh-CN.md)，真实客户端待用户验收。下面保留早期功能实现与历史验证归属。

维护日期：2026-10-29。当前开发版本 `v0.4.30-9`、唯一 `main`，关联 TC-006、TC-007。v9 兼容 Fast 认证新增的 `amazonBedrock` 分支，保留旧布尔/访问状态型结构、真实 requirements 与模型能力；增强脚本 v25 增加独立于 Fast 选项的 [历史恢复](customizations/codex-history-recovery.md)。Windows 本地测试包、实际验证与待验收边界见 [v9 交付](releases/v0.4.30-9.md)，本轮未推送或发布；持续 EBADF 写入异常根因仍待排查。v7 及更早源码、Actions 和有限用户反馈保留各原版本归属，版本沿革见 [二开变更记录](customizations/CHANGELOG.md)。

V1.0.73 模型页从已配置渠道勾选，兼容早期手动保存的 ID。

## 历史加载与新版 Fast 兼容

v9 按实际已核对的局部结构支持 Fast UI/请求中的 `amazonBedrock` 认证分支；同一 auth/host/requirements 变量验证、未知/歧义不改写和受管本机范围继续保留。它只恢复入口及既有服务档读取流程，按钮出现不代表上游已使用 Fast。

增强启动同时安装按需历史恢复，与 Fast/Ultra 配置勾选独立。首次打开会话遇到 `execution-config-loading` 时最多等待 15 秒并沿用原恢复；分页失败后显示原重试提示并实际调用原加载器，保留已有消息、游标和锚点。限制、取消、回滚与日志见 [历史恢复专题](customizations/codex-history-recovery.md)，不修改历史数据或 Statsig 身份。

## 初始化与增强启动固定 Codex 对话模式

「无法加载组织设置」可点击本页本地配置区的“检查与修复”，选择“无法加载组织设置 / 启动失败”，见 [状态库检查与修复](customizations/codex-startup-repair.md#hub-内置按钮与使用)。Hub 保持打开，仅要求 ChatGPT/Codex 完全退出后才能应用修复；窗口分别检查/修复内置程序路径与已知状态库迁移冲突，未命中迁移冲突仍可重绑路径；备份和恢复均在窗口完成，无需单独脚本或 Python。Hub 已停止提前创建原生远程控制 schema，增强启动不自动修复旧库；该问题与本节 Work 模式身份检查分开处理，修正对话模式不能替代状态库修复。

2026-10-20：初始化、“更新 Codex 配置”和每次增强启动前，Hub 都确保当前 Codex home 的 `config.toml` 包含以下值。键属于 `[desktop]`，不是 TOML 顶层或 Provider 段：

```toml
[desktop]
conversationDetailMode = "STEPS_COMMANDS"
```

原键缺失、为 `STEPS_PROSE`、`STEPS_EXECUTION` 或其他字符串时，先备份再改成 `STEPS_COMMANDS`。受管配置缺少该值或值不同时，接入页显示可以更新；仅查看状态或升级 Hub 不写配置。增强启动预检查发现值已正确时不重写配置或受管恢复点；需要修改时只处理模式键，不重新初始化认证或模型选项，保留其他字段。

修正在创建 Codex 进程前完成。GUI 沿用先退出已运行 Codex 的流程；直接调用启动接口时，如果 Codex 仍在运行且模式需要修正，提示先完全退出再增强启动，避免只改磁盘却把进程内旧模式当作已修复。配置格式、字段类型、备份或写入失败时返回错误，不继续创建新进程；模式正确的运行实例仍按原 CDP 规则处理。普通直接打开客户端不经过预检查；用户随后在客户端切换 Work 时，原生应用仍可能改回 `STEPS_PROSE`，下一次 Hub 增强启动再修正，不在会话中持续强制模式。

问题依据：本机 Windows Codex `26.1013.4894.0` 的只读资源显示，`STEPS_PROSE` 会使 `requireWorkBrowserIdentity=true`；浏览器运行配置存在、已认证身份为空时，于提交前抛出 `Work browser access requires an authenticated account`。[社区 issue #2539](https://github.com/yetone/magpie/issues/2539) 也报告切回 Commands 后 Codex 可用、切回 Work 会复发。该修改用于恢复 Codex 模式，不提供 Work 浏览器账号身份。实现按 TOML 字段工作，不修改 ASAR、签名或按 Codex 版本号分支；Windows/macOS 共用实现，客户端实机仍待用户验收。

沿用受管 manifest v1/v2，新增可选 `conversation_mode.original_mode`，记录本次修正前的模式字符串或原键缺失，不含秘密。旧 manifest 缺少该项时正常读取，首次确需修改时补记；受管值未变的重复初始化/启动保留恢复点，用户更改或删除后再次修正，以这次修改前的值为新恢复点。“恢复配置”仅在当前模式仍为 Hub 写入的 `STEPS_COMMANDS` 时还原记录；原键缺失则移除，用户后改的模式保留。`config.toml.bak` 和原子写入继续使用，manifest 与 TOML 分步写入，不宣称跨文件事务；回退旧 Hub 前先用新版恢复，旧程序不负责撤回新增字段。

维护入口：[配置、检查与恢复](../src/codex_app_config.rs)（`set_managed_commands_mode`、`prepare_codex_app_conversation_mode`、`managed_gateway_config_is_current`、`restore_conversation_mode`）、[增强启动](../src/codex_app_enhanced.rs)（进程状态检查后、创建进程前）。回归代码覆盖初始化/重复更新、启动修正、正确值不重写、运行中拒绝修正、缺失键恢复及用户后改保护；本轮编译、测试包身份和未执行项见 [本轮交付](releases/v0.4.30-5.md#2026-10-20-初始化与增强启动修正对话模式)。

## 初始化开启 MAX、ULTRA 与 Fast 选项

在“ChatGPT(Codex) 接入”点击“初始化 Codex 配置”或“更新 Codex 配置”时，Hub 同时补齐模型控制选项。已有接入但缺少这些设置时，按钮显示可更新；只升级 Hub、启动或查看接入状态不会自动补写本节的模型控制选项。增强启动另行检查上节的对话模式，并按 V1.0.73 的严格条件迁移旧版默认六档。操作成功后完全退出 Codex App，再从 Hub“增强启动”打开。配置页、按钮说明、悬浮说明和成功弹窗使用通用接入提示，不额外列出 MAX/ULTRA/Fast。

写入目标沿用当前 Codex home（默认 `~/.codex/config.toml`，支持原有 home 覆盖），Windows/macOS 使用同一 TOML 读写流程：

```toml
[desktop]
enabled-reasoning-efforts = ["low", "medium", "high", "xhigh", "max", "ultra", "persistent"]

[features]
fast_mode = true
```

V1.1.1 起，初始化、更新与普通修复在缺少 `enabled-reasoning-efforts` 时填入示例列表，已有数组尊重用户选择，不强行补回取消的 `max` 或 `ultra`，不因此反复提示更新。旧 Hub 的默认六档仅在原有严格条件下迁移。除上节受管对话模式外，其他 desktop/features 设置、当前 `model`、`model_reasoning_effort`、`service_tier` 及 `desktop.default-service-tier` 均保留，不自动切换当前使用的强度或速度。内联表按原有 helper 合并；desktop/features 类型错误、推理列表不是纯文字数组或 Fast 开关不是布尔值时，在写入 config.toml 前提示修正，不清空这些配置来强行初始化。模型控制选项沿用既有字段。

Fast 开关依据 [OpenAI 官方速度配置说明](https://learn.chatgpt.com/docs/agent-configuration/speed)。它不足以独立保证自定义 Provider 的桌面入口显示。只读核对 Codex `26.1013.4894.0` 确认：默认 `requires_openai_auth=false + Actor Authorization` 时，界面没有 ChatGPT 登录态；Fast 的界面和请求辅助函数分别据此返回不可用，ULTRA 的模型列表还受 `1186680773` 控制。前轮 `a68b5a6` 只写配置，用户在同版本、增强启动、多个模型下反馈仅 MAX 显示。

增强启动通过原有本机 CDP 会话，定向适配内存中加载的模型控制脚本：只在当前 Provider 确认为本 Hub 受管 `ai-gateway`、且 `features.fast_mode=true` 时启用，具体例外限定 `hostId=local`。Fast 支持已核对的 `isServiceTierAllowed` 布尔结构和 `serviceTierAccess` 访问状态结构：旧版仅判断 ChatGPT 认证、请求返回 false/布尔 requirements；较新版另支持 PAT、返回 null/访问状态对象。只向各自原认证条件增加受管本机分支，保留原返回类型、认证读取、待加载/空数据保护、真实 requirements、缓存、显式禁止项及失败处理，不强制返回可用，也不改全局账号或 Provider 身份。ULTRA 仅放行本地模型查询的显示过滤，仍须推理列表勾选和模型真实能力，不全局覆盖 Statsig gate。前两份资源的模型配置查询默认 `includeUltraReasoningEffort=true`，Hub 不为此改 ChatGPT 账号设置或额外写入 slider 配置。

适配不按 Codex 版本号、版本白名单或 ASAR 哈希选择分支，而是识别加载模块的关键字段、调用结构并核对局部变量；例如 `teamCatalog` 有无均按实际结构处理。source marker v2 / 增强脚本 v27 是 Hub 自身脚本标记，不是 Codex 版本限制。无法唯一识别的可选结构保持原脚本，不将缺少 Fast 或 Ultra 作为启动错误，也不阻止另一项成功适配。两项都未适配时仍按客户端原有行为启动；已安装的拦截器继续处理后续按需加载的模块。当前不能保证所有历史和未来版本均出现这些选项，成功启动也不代表所有增强选项可用。修复中心内的原生二进制或旧 service 专项另要求完整文件哈希，不套用本段页面匹配规则。

新提供的实际旧机 ASAR 资源元数据为 `26.917.51856`，与此前 `26.1007.71326` 不同；这些值仅表示资源样本，不是适配白名单或桌面显示版本。旧机使用 `isServiceTierAllowed` 布尔 UI 及返回 false 的请求 helper，旧规则只识别较新访问状态结构，故原日志 Fast 两项未加载，而 Ultra 已加载。本轮补齐这两种 Fast 结构的共同认证/host 前缀和已核对结果形态，增加逗号边界，校验所有复用变量和结果，再在整个模块唯一匹配时修改。三份实际资源中 Fast UI/请求与 Ultra 均各唯一匹配，静态等效改写后完整模块语法通过；旧机本轮实机仍待用户验收。[前轮诊断](releases/v0.4.30-5.md#2026-10-19-较旧客户端-fast-适配缺项诊断) 中“尚缺该机资源”属于当时状态，现已补齐。

2026-10-19 按用户要求参考本机 `codex-windows-fast-patch` 的 Model Experience 诊断方法，并只读对照测试机与本机原始资源。测试机资源的推理枚举已接受 `ultra`，模型过滤器也已实现 ULTRA；不能将它未出现解释为旧版没有这项功能，升级客户端不是本轮修复的前提。

| 诊断层 | 已核对资源中的实际条件与 Hub 处理 | 验证边界 |
| --- | --- | --- |
| Fast 界面 | 布尔 `isServiceTierAllowed` 与访问状态 `serviceTierAccess` 两类 helper 原认证分支增加受管本机例外；保留真实 requirements、加载/空值及失败状态 | 源码适配实际加载与 Fast 按钮可用分别核对 |
| Fast 请求 | 布尔型和访问状态型 helper 均有独立认证判断；使用同范围例外，原返回类型、requirements 查询、缓存和结果计算保留 | 显示标志或源码标记不证明请求已使用 Fast；需选择 Fast 后在实际模型请求中核对 `service_tier=priority`，仅模型列表请求或模型口头回复不能证明 |
| Ultra 模型列表 | 普通 Codex 查询默认 `includeUltraReasoningEffort=true`；随后依次应用 `1186680773`、`enabled-reasoning-efforts` 和真实 `supportedReasoningEfforts`，配置页开关写同一推理列表 | 仅适配本地查询的 gate；已勾选且模型真实支持时才提供该档，不改其他调用的 gate 或模型能力 |

v5 阶段两份资源的调查未发现需要同时套用旧 Power 滑块或账户迁移 fallback 的证据，因此当时只补齐 Fast 和 Ultra 查询，不改账户偏好。v6 按修复中心需求新增可选的 Power 与 Ultra 本地偏好适配：保留正常账号 API 成功路径，只有设置查询失败时使用原本地偏好接口；不强制开启 Ultra，不改变真实模型能力。其余 Goal、语言和插件组件同样独立匹配；完整范围与安装文件修复分界见 [修复中心](customizations/codex-repair-center.md#增强启动的衔接)。没有由开发方运行技能安装、重签名或真实请求验证，Windows MSIX 工作流不用于 macOS。Fast 显示、真实 `service_tier=priority` 及各旧机设置入口仍由用户验收，不由静态匹配推导。

同一增强会话还独立适配“设置 → 配置”的“模型功能”和“工作空间依赖项”入口。安装源码中它们分别受 `3693343337`、`3026692602` 控制；仅在原本机受管范围内增加例外，保留 Work 页面排除、local host kind 与真实 `primaryRuntime` 检查，中间 `2106641128` 不改。没有依赖运行时的客户端不会凭空出现可安装内容；Hub 不安装、重置或伪造工作空间依赖。设置模块按访问加载，`settingsSections` 独立合并，不纳入启动 ready；实际旧机资源未提供现有 `configuration-panel` 结构，当前该标记保持 false，不据此伪造新入口或判定客户端没有设置能力。已有任一 v2 适配标记时，不因其他可选项缺失刷新窗口。

该适配使用 Windows/macOS 共用协议，不改 Codex 安装文件、签名或用户套餐。仅拦截已知 `app://.../assets/` 资源家族白名单，原四类模型/配置结构继续要求唯一匹配且局部变量一致；v6 另通过纯函数适配器处理 app、模型选择、用户设置、插件和浏览器组件。未知布局或正文获取失败保留原脚本，最多等待 10 秒后放行。增强会话先启用 Network、禁用该会话资源缓存，再启用 Fetch；改写响应移除旧缓存/长度等元数据并加 `Cache-Control: no-store`。browser/page CDP 的帧和消息上限都设为有限 64 MiB：本机脚本原文 14,403,933 字节，base64 为 19,205,244 字节，可能超过库默认 16 MiB 单帧限制；此前中断可静默转成外层 45 秒超时。该传输边界修正保留。2026-10-19 收到的测试机诊断包明确显示另一处缺口：早期 renderer 自动挂载超时后，原 page 备用路径只安装增强脚本、没有安装 Fetch 拦截器，因此三个模型源码标记无法齐备；不能再将此情况笼统归因于传输大小。自动挂载最初为何错过 renderer，现有日志未能确认。第二次诊断仅有 browser 补装、Fast/设置命中和 ULTRA 未命中的布尔结果；第三次收到测试机原始 ASAR 后确认，其模型查询不含本机较新资源的 `teamCatalog` 字段。原模式要求该字段，测试机 ULTRA 原始模块匹配为零；当前仅将该尾字段设为可选，已在两份原始资源中各唯一匹配，并通过等效改写后完整模块语法核对。其余字段顺序、gate、局部变量及查询/select 校验均保留，未知或歧义结构仍不修改；静态核对不替代用户实机验收。

启动完成条件只检查基础配置：增强脚本已安装且应用、模型列表与预期一致、模型和语言配置可用、必要界面 gate、工具目录及本机配置连接已安装。Fast UI、Fast request、Ultra models 和 settingsSections 分别保留实际加载状态；`modelControlsReady` 仍如实表示前三项是否齐备，允许其为 false 时基础启动成功，不伪造完成标记。普通日志新增 `model_controls_optional_status`（本次状态快照）和 `model_controls_optional_unavailable`（可选连接失败后继续基础配置）；Fast 界面和请求适配不互相冒充，按钮出现不证明实际请求档位。Hub 的正常成功提示与配置弹窗继续使用普通接入说明，不额外提示这些可选功能。

早期挂载未覆盖实际窗口时，仍以真实 targetId 显式挂载 browser 会话并核对安装响应；窗口握手限 10 秒、每次尝试限 15 秒、最多顺序两次，仅重试尚未安装脚本的握手。可选补装总计最多占用 30 秒，包含在原 45 秒同步时限内，为独立 page 基础配置保留至少约 15 秒；失败或超时只写诊断并继续 page 配置。browser 拦截会话中断也不直接中止启动，随后由独立 page 检查基础配置是否确实可用。基础 page 连接或模型、语言等必要配置失败仍返回真实错误，不掩盖成成功。普通 CDP 命令限 5 秒、增强启动整体 80 秒、GUI 等待 90 秒的保护保留，未延长任何截止点。

仅本次新启动首窗、拦截安装确认后，可以在 load 完成后 250ms 单次按需刷新，以补救错过首轮脚本加载的情况；已有 v2 源码标记（包括部分成功）就不刷新，已运行窗口不自动刷新。替换前释放旧 browser 连接，同 session 不重复安装，暂停请求最多 10 秒后放行。普通日志保留固定阶段、唯一匹配/原样放行、连接失败及各项布尔状态，不采集脚本正文、认证信息或私人配置。维护入口：[配置及恢复](../src/codex_app_config.rs)、[增强启动](../src/codex_app_enhanced.rs)、[模型与设置脚本适配](../src/codex_app_enhanced/model_controls.rs)、[启动错误显示](../src/gui/api.rs)。

MAX/ULTRA 的 desktop 键来自安装 schema 和只读配置白名单，官方通用配置页面未列出这些键；不读取或登记完整个人配置、密钥与私有日志。普通启动、CLI 和其他客户端不经过这条桌面适配。可选项仍须模型真实支持：例如当前目录的 `gpt-6-luna` 有 MAX、无 ULTRA；无速度档的模型不制造 Fast 按钮。启用入口不代表已选择 Fast，不强制请求服务档，也不承诺代理或上游实际提速。

### Fast 实际请求核对

Fast 在 OpenAI Responses 请求正文中对应 `service_tier: "priority"`；思考强度位于 `reasoning.effort`，需分别核对。Hub 的原生 Responses HTTP 和 WebSocket 路径保留收到的顶层服务档，不因强度为 MAX 或其他值自动补上 Fast；开启配置或看到 Fast 图标不能代替实际请求证据。

在 Hub“请求日志”页勾选“启用请求日志”和“记录详情”，由用户开启 Fast 发起一条请求，再双击对应记录，对比“Codex 请求”“上游请求”和“响应 / 上游 SSE”中的 `service_tier`。未开启详情的历史正文不能恢复；只检查目标会话与目标模型的对应记录，不以其他并发调用判断当前选择。

| 已记录的值 | 可确认的结论 |
| --- | --- |
| Codex 请求和上游请求均为 `priority` | Hub 已将该次 Fast 参数发给厂商 |
| Codex 请求没有该字段，上游请求也没有 | Codex 此次没有向 Hub 提交 Fast 参数，Hub 没有丢掉它 |
| Codex 请求为 `priority`，上游请求缺失或不同 | 需要定位 Hub 出站处理；不能先归因于厂商 |
| 上游响应回报 `priority` | 该接口回报的实际服务档为 Fast |
| 上游响应没有回报服务档 | 仅凭请求参数不能确认上游实际采用的档位 |

2026-10-20 对用户自行发起的现有本机请求做只读核对：MAX 样本入站、出站及上游回报均为 `priority`；同期另有 `xhigh` 样本入站即无此字段。样本涉及不同会话，不将该差异写成“仅 MAX 支持 Fast”的规则，也没有据此修改网关、强制全部请求使用 Fast。完整归属见 [交付记录](releases/v0.4.30-5.md#2026-10-20-兼容修复源码提交与-fast-参数核对)。

### 备份与恢复

沿用 Hub 受管备份 manifest v2，可选 `model_controls` 记录原推理列表（缺失和空数组区分）、最后写入列表及原 fast_mode，不含账号或秘密；对话模式使用上节独立的可选 `conversation_mode`。旧 v1/v2 在首次显式初始化/更新时补记，不重置原 ChatGPT 登录备份。重复初始化且受管值未变时保留原恢复点；用户手工修改/删除对应项后再显式初始化，分别以本次修改前值为新恢复点。

“恢复配置”仅在当前推理列表仍等于 Hub 最后写入列表、或对应开关仍为 Hub 写入的 true 时，分别还原原值；原键缺失则删除，其他 desktop/features 字段保留。用户后来修改/删除的项不覆盖；没有受管记录时不猜测并删除模型选项。前端适配只在本次增强会话内存中，完全退出 Codex 后结束；不必修复安装包。若需回退旧程序，应先用新程序恢复；旧程序不识别新增备份字段，也不会负责撤回它们。原有逐次 config.toml 备份与原子文件写入继续保留，配置和 manifest 为分步写入，不宣称跨文件事务。布尔型 Fast 兼容没有新增持久配置或备份字段；只回退本轮匹配修改会失去旧布尔型 Fast 适配，但上一轮可选启动策略继续生效，缺项仍可启动。若同时回退上一轮启动策略，才会恢复 Fast/Ultra 必须齐备及可选连接失败阻止启动的旧条件；两者均无需迁移用户数据。

维护入口：[初始化、更新状态与恢复](../src/codex_app_config.rs)（`enable_model_controls`、`desktop_reasoning_efforts`、`managed_gateway_config_is_current`、`restore_model_controls`）、[按钮入口](../src/gui/codex_tab.rs)、[中英文帮助及成功提示](../src/gui/text.rs)。开发方执行必要编译、静态核对与隔离合成测试，不运行真实 Hub/Codex 或模型请求，不改本机正在使用的配置；Windows/macOS 实机分别待用户验收，完整构建身份见 [v6 交付](releases/v0.4.30-6.md)。

## 厂商保存时自动获取模型

“大模型接入”新增或编辑普通厂商时，模型表中没有任何条目，点击“保存”会先在后台获取远端模型；获取到非空模型列表后继续完成这一次保存。ChatGPT 账号类型也支持该流程，但须已完成账号授权；空列表获取成功后默认选中获取到的全部模型再保存。列表已有条目时仍按原有选择、模型映射和校验规则保存；ChatGPT 有模型但一个也未勾选时仍要求选择，不把未勾选当作空列表重新获取。

开始自动获取前会先校验名称、保留名称限制和正整数优先级；普通厂商还校验服务地址、可选模型列表地址为完整 HTTP(S) 地址。缺少这些信息时直接说明需要修正的字段，不先发送发现请求。成功获取后仍使用原有最终保存校验，不略过模型映射或配置保存保护。

获取失败或返回空列表时弹窗说明失败原因，厂商不会保存，编辑窗口保留，可以修正地址、密钥或账号后重试。普通厂商筛选后没有可用模型、ChatGPT 返回空列表或只有空白模型 ID，也按失败处理，不先清掉已有列表及勾选。自动获取期间暂时禁用保存、获取、厂商选择和相关输入，避免把旧输入的结果保存成新配置；“取消”仍可关闭窗口，迟到的获取结果不继续保存。ChatGPT 模型获取还核对本次授权账号，其他事件不会提前解除获取的忙碌状态。该操作只查询模型目录，不发起推理或计费验证调用。

单独点击“获取远端模型列表”仍只是更新编辑窗口中的列表，不自动保存。下面的“ChatGPT(Codex) 接入 → Codex 可见模型”则是另一处可见模型编辑入口，继续按其原有“保存模型列表”流程工作，不能把厂商编辑器的自动保存规则套用到这里。`v0.4.30-13` 另会将该页目录请求确认成功的 `/v1` URL 修正单独保存回同一渠道，保存前核对完整渠道未变；这不自动保存可见模型列表。原地址优先、独立目录例外与运行时修正规则见 [TC-015](customizations/provider-url-recovery.md)。

维护入口：[普通厂商编辑器与远端获取](../src/gui.rs)、[ChatGPT 账号厂商编辑器](../src/gui/chatgpt.rs)。空模型保存流程本身不增加配置字段，已有模型别名或账号凭据保存方式保留；旧配置无需迁移。`v0.4.30-13` URL 修正新增的可选身份来源字段、兼容与回滚见 TC-015；已保存的模型列表仍按旧格式读取。

## 使用方式

1. 在「模型与渠道」添加或选择厂商，设置地址和认证，保存该厂商提供的模型或别名，并启用渠道。
2. 打开「ChatGPT / Codex → 模型」，选择渠道。需要新型号时先点「获取远端模型列表」，再勾选要展示的模型。
3. 点击「保存模型列表」。新勾选的远端型号会追加到来源渠道。移除客户端模型不删除渠道模型。
4. 首次使用时完成 Codex 接入设置，再用增强启动核对模型列表。普通启动的模型显示仍取决于客户端版本。

[已选模型](../src/ai_gateway/catalog.rs)仅来自 `codexVisibleModels`，保留顺序、去空和大小写重复，排除内部审阅 ID。增强启动、兼容启动数据和模型接口共用一份选择；列表空时不给默认模型。仅保存了厂商条目或能力配置不会使模型出现在客户端。

- 先看渠道别名的上游目标。按完整 ID 识别，允许厂商命名空间和大小写差异；例如 `vendor/gpt-6.3-astra` 可识别，`gpt-6.3-astra-preview` 不按相近名称猜测。没有匹配的渠道时仍显示用户保存的 ID，发送需启用对应渠道。
- 同一个 ID 对应多个启用渠道时，只有全都指向 6.3 Astra 且采用原生 OpenAI Responses 或 ChatGPT Responses 才暴露持续模式。旧版 Chat Completions 转换或其他同名路由不宣称支持。
- 保留手动配置的 `capabilityProfile` 和上下文、推理覆盖；指定配置不能给其他模型强行增加持续模式。未知第三方型号按[接入设置](#codex-上下文设置v1070)提供窗口和思考档位，普通厂商的输入类型以多模态开关为准。

高级能力目前通过 Hub 的 `config.toml` 配置。按上游实际支持情况添加条目后重启 Hub；能力配置变化也会改变模型目录 ETag。不要把示例数值当作某个新模型的官方规格。

```toml
[[aiGateway.codexModelProfiles]]
id = "my-new-model"
displayName = "My New Model"
capabilityProfile = "openai_responses"
contextWindow = 64000
maxContextWindow = 128000
supportsImages = true
supportsReasoning = true
```

`supportsReasoning = true` 保留继承模型的完整推理等级；模板没有推理等级时才补充 low/medium/high。`false` 会清空推理等级。高级配置不是路由绑定，模型别名仍使用渠道的模型映射。旧版 `codexVisibleModels` 配置继续兼容。在 Codex 可见模型编辑页，获取失败不会清空列表，获取操作不自动保存可见模型列表（v13 已确认的 URL 修正单独保存），删除可见模型也不会删除已有渠道模型。

## 客户端所选模型未配置

旧版可见列表中的型号可能缺少可用路由。先尝试[重新获取并保存](#远端模型保存到来源渠道v1086)，或在「模型与渠道」检查启用状态和模型映射。网关找不到符合当前入口的候选渠道时会返回以下提示。

> 所选模型「模型ID」不在“大模型接入”的相关模型列表中。请新增大模型厂商，或检查对应厂商的模型列表。

HTTP 状态仍为 `422`，`error.type=invalid_model_error`、`error.code=invalid_model` 不变。网关正文固定中文，不随 GUI 语言切换；Codex 接入帮助也同步中英文配置指引。客户端自己加上的 `unexpected status 422` 或 `Unprocessable Entity` 等外层文字可能继续显示；Hub 改的是返回正文。停用、协议不适用或专用条目模型不匹配也可能导致没有候选，应同时检查对应厂商的启用状态、协议和客户端条目；不跨接入点自动改模型或回退到其他厂商。完整入口隔离与维护位置见 [接入点用途与隔离](customizations/client-channel-scope.md#模型未配置提示)。

## 建议验收

此处为用户验收参考。`0.4.30-1` 已同步目录和未知模型继承的测试期望，Windows 测试代码编译通过，未执行测试或真实模型调用。`v0.4.30-2` 将 WorkBuddy 多条目命名空间一并排除，已通过 Windows/macOS Actions 原生构建及打包并预发布；功能测试、安装升级、实机和真实模型调用仍待用户验收。Windows 未签名、macOS universal/ad-hoc/未公证的安装包信息见 [版本交付](releases/v0.4.30-2.md)。

本轮 `v0.4.30-5` 新增行为另行记录于 [本轮交付](releases/v0.4.30-5.md#2026-10-12-空模型自动获取与模型未配置提示)，不复用上述历史构建作为通过证据。普通/ChatGPT 厂商空列表保存、成功自动保存、失败或空结果留窗、已有列表与未勾选边界、取消和迟到结果、中文错误在各客户端及 Windows/macOS 的显示均待用户验收；开发方不主动运行产品或真实模型调用。

- 从已保存的渠道勾选未知型号，核对原名展示；未勾选的型号不应出现。
- 直接获取厂商列表，删掉不需要的条目后保存；检查手动输入仍保留。
- 已有模型别名继续转发为原上游名称；WorkBuddy 与天工专用渠道继续排除普通 Codex 路由。
- 关闭并重启 Hub，确认模型列表的新增和移除结果保留。
- 使用错误地址或密钥获取列表，确认错误提示及原有列表保留。

## 与网页导入的关系

可见模型编辑页获取失败会保留列表；保存模型列表不会替厂商添加路由。网页导入采用独立预览：先查询模型，失败时允许空列表禁用保存；默认不追加可见模型，只有勾选后才追加，不替换已有列表。导入也不自动初始化 Codex。见 [网页导入](hub-external-import.md)。

代码定位：[网关配置](../src/ai_gateway/config.rs)、[模型目录](../src/ai_gateway/catalog.rs)、[Codex 页签](../src/gui/codex_tab.rs)、[GUI 保存与发现](../src/gui.rs)。旧版 `codexVisibleModels` 仍可读取；回退到不支持动态能力的版本前应备份配置，未知模型能力以实际上游为准。
