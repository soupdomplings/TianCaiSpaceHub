# AI Gateway 请求日志详情补丁说明

## 独立生图与改图的错误（V1.2.2）

受管客户端的独立图片请求失败时，已有「错误」页显示和返回的 `error.message` 一致的说明。缺少匹配或只有停用渠道时无上游请求；已选路后失败的记录可按状态和说明核对权限、额度、型号和接口。可复用「记录详情」查看后续的两个请求体。托管工具仍看对话请求，图片内容的摘要规则及开关默认值不变。无日志结构迁移，不改旧记录。见[判读方法和回退](ai-gateway-image-generation-5.5-5.6.zh-CN.md#真实请求与失败定位)。

## 当前请求列表（V1.1.11 · R02）

[主窗口](../src/gui.rs)在保存日志策略成功后，仅当[请求浏览器](../src/gui/request_browser.rs)处于活动状态时按当前筛选和页码刷新。离开后停止列表轮询，返回时重新读取。手动查询失败反馈一次，定期刷新失败保留原表与分页，不覆盖日期错误。

删除隐藏的 13 列旧表及专用轮询、结果槽、回调和已无调用的 GUI 列表封装。保留记录开关、详情开关、停用说明、共用数据类型、详情 API 和服务端查询。无配置或表结构迁移；程序回退不会恢复已经清理的日志。临时数据查询和离屏检查见[批次记录](releases/v1.1.11.md)。

## 请求日志日期筛选（S01）

「更多条件」中的日期格式错误或开始日期晚于结束日期时，应用筛选会展开日期栏、聚焦出错字段，并在下方说明仍显示上次筛选结果。起止倒置时聚焦开始日期。列表刷新、翻页、切换列不会覆盖这条说明；修正后应用或重置即可清除。

维护入口：`src/gui/request_view.rs`、`src/gui/request_browser.rs`。沿用原查询和日期校验，回退只涉及视图，无需迁移记录。离屏用例 `request_filter_error_survives_result_refreshes` 使用同一组模拟结果重绘两次；实时刷新和键盘焦点待实机验收。

## 分开管理两类日志（V1.1.5）

在「设置 → 日志管理」，**请求日志和运行日志默认分别保留最近 3 天**。两行都能选择「按时间」「按大小」或「关闭」。输入正整数天数或 MB，点击一次「保存」即可。合计大小只供查看。例如请求日志保留 14 天、运行日志上限 256 MB：运行日志超限只整理运行文件，不会删除任何请求来腾空间，反过来也一样。1 MB 为 1,048,576 字节。

[请求日志页](../src/gui.rs)保留记录开关、记录详情、筛选和查看功能，移除原容量选项、清理 3 天前和清理所有按钮。记录开关不决定是否清理历史数据。旧版请求删除接口保留兼容。[设置控件](../src/gui/request_log_limit.rs)核对当前配置，保存后由[本地服务](../src/web.rs)唤醒后台检查。启动也会检查，持续运行时约每分钟更新各项占用并检查按大小的规则，每小时检查按时间的规则。关闭一项仍可查看占用。检查间隔内可能暂时超限。

| 范围 | 按时间 | 按大小 |
| --- | --- | --- |
| [请求日志](../src/ai_gateway/request_log/retention.rs) | 按创建时间计算，清理超过保留天数的已结束请求，包括最后一条。进行中请求保留。 | 统计 SQLite 主文件、WAL 和 SHM。先归并 WAL，排除可回收空页；读者占用时延后复查。确需删除时，已结束请求按创建时间、ID 从早到晚分批处理，目标约为上限的 80%。进行中的请求和最新一条保留，即使因此超限。 |
| [运行日志](../src/ai_gateway/request_log/retention/files.rs) | 按追加顺序识别毫秒时间头或 UTC 时间头，清理过期前缀，保留后续记录及续行。无可识别时间头时按文件修改时间判断。 | 只合计受管运行文件，先清最旧轮转文件，再从最大活动文件的开头裁剪，目标约为该项上限的 80%，活动文件保留少量诊断尾部。 |

运行范围为启动时状态文件旁的 `logs/` 目录，文件名是 `codexhub-daemon-startup.log`、`codexhub-chain.log`、`codexhub-client-restart.log`、`codexhub-update.log`、`codexhub-ai-gateway.log` 及其数字轮转副本。不递归、不处理链接、其他应用文件、安装包或导出的诊断压缩包。启动日志包含后台进程的标准输出和错误；分块原地保留尾部，避免替换已打开的文件。[链路日志](../src/chain_log.rs)保留原单文件轮转，默认 20 MB；客户端重启日志仍有 256 KB 轮转。关闭定期清理不影响这些写入保护。

### 升级与回退

[配置](../src/config.rs)在 `logging.requestCleanup` 与 `logging.runtimeCleanup` 分别记录 `mode`（`days`、`size`、`off`）和适用的 `value`。缺少新字段时，旧请求容量 `aiGateway.requestLogMaxMb` 缺省或为 1024、旧运行天数 `logging.retentionDays` 缺省或为 7，分别视作旧默认值，转为保留 3 天。各自为 0 时保持关闭，其他自定义值只在对应项沿用。新版明确保存的 1024 MB 或 7 天按实际设置执行。旧 `logging.maxMb` 仍是链路单文件轮转值。

**沿用默认值时，首次启动新版就会清理 3 天前的历史。删除请求会减少本机用量统计，不影响站点账单。** 要保留历史，请在升级前完全退出 Hub，备份 `ai-gateway-request-logs.sqlite` 及其 `-wal`、`-shm`（如有）和需要的运行日志。旧库首次回收可能需要临时磁盘空间。保存时只向旧字段同步旧版支持的请求容量和运行天数；不支持的模式在旧字段记为关闭。降级后请核对旧规则；关闭或回退不能恢复已删除内容。[验证与交付](releases/v1.1.5.md)

## 查看详情与自动清理（V1.0.87）

下述清理入口、1 GB 默认值和每日检查仅描述 V1.0.87 当时的请求库，V1.1.5 起见[当前规则](#分开管理两类日志v115)。

在「请求日志」双击一行即可查看请求摘要。以前列表把 `GET /ai-gateway/request-logs/{id}` 返回的 `{"log":{...}}` 当成记录本身，导致 `missing field id`。现在[列表](../src/gui/request_browser.rs)通过[桌面 API](../src/gui/api.rs)取出 `log` 再展示。勾选「记录详情」只决定后续请求是否额外保存正文，无法补录历史。若该条记录已清理，提示后刷新当前页；其他错误仍显示实际原因。

「自动清理」与「启用请求日志」「记录详情」独立。新安装及旧配置缺少这一项时都默认 **超过 1 GB 自动清理**。可在[工具栏](../src/gui/request_log_limit.rs)选择关闭、256 MB、512 MB、1 GB、2 GB、5 GB 或 10 GB。[配置](../src/ai_gateway/config.rs)为 `[aiGateway]` 下的 `requestLogMaxMb`，1 MB = 1,048,576 字节，默认 1024，0 表示关闭，已有其他正整数也会显示。保存失败时恢复原值。

- Hub 后台服务启动时检查一次，连续运行时每 24 小时一次。调低容量在下次检查时生效。打开页面、刷新列表和写入请求不会触发额外检查，检查间隔中容量可以暂时超限。
- [清理任务](../src/ai_gateway/request_log/retention.rs)按 SQLite 已用页计算，不重复计算 WAL，也不把已释放的空页当作记录。超过上限才清理已结束的请求，按创建时间、ID 从早到晚分批删除，目标约为上限的 80%。自动清理保留进行中的请求和最新一条；仅这些记录就超限时仍会保留。更改设置或退出时，后续批次停止。
- [日志库](../src/ai_gateway/request_log.rs)用现有写入队列执行清理。列表、详情和用量统计在维护时读取最近提交的快照。需要回收空间时，旧库首次整理可能需要额外磁盘空间，后续可增量回收。失败会记录事件，下次启动或 24 小时后再查。

**清理永久删除本机请求日志，对应的本地用量统计也会减少。** 需要保留历史时，在首次启动新版前完全退出 Hub，备份 `ai-gateway-request-logs.sqlite` 和同名的 `-wal`、`-shm` 文件（如存在），或提前将容量配置设为 0。关闭清理或回退旧版只能停止后续自动清理，不能恢复已删除的记录。真实环境验收和离线验证范围见 [V1.0.87 交付记录](releases/v1.0.87.md)。

## 转发前压缩（V1.0.85）

启用 [80 MB 自动压缩](dynamic-codex-models.zh-CN.md#大请求自动压缩v1085)后，查看 Hub 事件里的「已在转发前压缩历史」。括号中的「对话接口」表示普通 Responses 已处理触发项，「独立接口」表示使用了单独的压缩端点。事件给出压缩前后体积。后续直接复用结果时不重复写成功事件。

「请求日志 → REQ SIZE」记录本次发给模型的主请求大小。首次压缩时，较早历史仍需单独上传，额外调用的流量和用量不计入这列或主请求的用量。压缩失败时查看跳过事件及主请求的状态码。如果压缩调用本身收到 413，Hub 会沿用压缩前输入，暂停尝试 5 分钟。减少附件或工具输出仍可能是必要的。[本版验证记录](releases/v1.0.85.md)

## 转发前压缩（V1.0.84）

「请求日志 → REQ SIZE」是主请求发往上游时的体积。开启[大请求自动压缩](dynamic-codex-models.zh-CN.md#大请求自动压缩v1084)后，触发条件看压缩前的体积，这一列显示压缩后的实际发送值。第一次取得更小的结果时，Hub 事件中会写入压缩前后的大小。未能压缩时，事件会记录原因。后续复用同一段历史的结果时不额外发送压缩请求。

本版的额外压缩调用不会独立计入请求列表，主请求用量不含这次额外消耗，实际扣费以渠道为准。如果主请求仍收到 413，可减少当次附件、粘贴内容或工具返回量。压缩前后的数值不能用来推断本地历史文件大小。

## 大请求与上游超限（V1.0.83）

「请求日志 → REQ SIZE」显示上游请求体字节数，沿用 1 MB = 1,048,576 字节。普通 [Responses 转发](../src/ai_gateway/providers/openai_responses.rs)复用已生成的 HTTP 请求体读取长度，兼容重试按重新构造的请求计算。关闭请求日志或详情也能运行[大请求自动压缩](dynamic-codex-models.zh-CN.md#大请求自动压缩v1083)，无需保存正文或开启详情。文件大小和输入 Token 数都不能直接替代此值。

普通 Codex Responses 入口收到上游 HTTP 413 或识别到明确的请求过大错误时，保留原状态、错误码和错误原文，并附上减少附件或粘贴内容的建议。该错误不触发[地址修正重发](customizations/provider-url-recovery.md#当前行为)。已开始的 SSE 流内错误按原协议传递，不追加中文内容。若同一会话每次都超限，可尝试原生压缩。压缩也超限时，新建会话，只带上必要的摘要和文件。Hub 不删除本地历史。

## 早期说明

更新时间：2026-10-06。下方 2026-09-20 及更早补丁、命令和测试数量为对应上游历史记录；本地二开产品与程序名为 `TianCaiSpaceHub`。当前改动与验证边界见新增章节。

本文记录请求日志详情弹窗和 JSON 查看器补丁的具体实现。这个补丁的目标是让 AI Gateway 调试链路能直接查看三类关键数据：Codex 原始请求、转换后的上游请求、上游/网关返回内容。

## V1.0.38：WorkBuddy 请求显示哪个模型

WorkBuddy 会以 `tiancaispacehub-…` 标识配置条目。旧版将这个入站 ID 直接作为日志的模型，导致选择 GPT 发起请求后，列表和筛选里只看到条目 ID。

- 对新产生且成功选定路由的 WorkBuddy 请求，列表、模型筛选和按模型统计使用同一名称：优先记录本次条目中已核对的模型 ID，无法确认时使用这次路由的目标型号。两种名称都不靠截取内部 ID 推断。
- 当名称不同时，详情同时列出客户端请求的原始 ID 和上游路由型号；即使关闭详细请求体记录也可核对。这描述网关的路由选择，不代表上游已成功返回。其他客户端、没有选到路由的请求和旧日志沿用原先记录。
- 在[网关处理](../src/ai_gateway/handler.rs)记录请求发生时的信息；[日志库](../src/ai_gateway/request_log.rs)只增加可空的身份字段。之后改渠道不会改变历史。降级后旧程序仍可按原格式读取摘要，新增详情字段不显示。

使用步骤见 [WorkBuddy 专题](workbuddy.md) 和 [V38 验收](releases/v1.0.38.md)。

## 2026-10-06：客户端与上游流式模式

已随 `v0.4.30-3` 的 `main` 源码与 Release 预发布，两平台 Actions 构建打包及附件下载静态核验通过，实际产物和验收边界见 [交付记录](releases/v0.4.30-3.md)，关联 [TC-011 天工模型接入](customizations/gmclaw.md)。天工客户端发送 `stream=false`，Hub 的 OpenAI Responses 出站可能使用 `stream=true` 并将 SSE 聚合为完整 JSON；此前列表只读取客户端模式，显示 `No`，无法识别这段上游流式请求。

- 保留数据库及 API 原 `stream` 的客户端请求语义；新增可空 `upstream_stream INTEGER`，列表/详情 API 对应 `upstreamStream: boolean | null`。出站 provider 在完成转换、准备发送最终请求时记录，Responses、Chat、Anthropic 按实际请求体取值；Responses WebSocket 记录流式传输。搜索与生图未新增上游模式记录，保持未知，不能用其 JSON 读取方式推断实际请求模式。多轮内部请求或兼容重试以最近一次记录为准，不提供每轮轨迹。
- GUI 列表两端流式时显示 `Streaming`；仅上游流式显示 `Streaming (Upstream)`；仅客户端流式显示 `Streaming (Client)`；两端非流式显示 `No`。详情摘要改为同时显示 `client_stream` 和 `upstream_stream`，未记录的上游显示 `unknown`。这不代表天工客户端逐字接收 SSE；它继续接收聚合后的完整 Chat JSON。
- 此字段属于概要，关闭「详细日志」仍记录；关闭整个请求日志功能则不产生日志。后续状态、用量和响应更新使用 `COALESCE` 保留已记录模式，显式 `false` 可覆盖 `true`。
- 初始化自动为旧库补列，历史数据保持 `null`；未发往上游的失败请求也保持未知。缺少字段的旧 API 响应可继续读取，GUI 沿用原客户端模式显示。覆盖索引升级为 `idx_ai_gateway_request_logs_list_cover_v3`，包含新增字段，避免列表为此额外读取详细 JSON。降级程序忽略新增列，继续读写原字段；其新写入日志不会具有上游模式记录。
- 关键代码：[落库/迁移与 API](../src/ai_gateway/request_log.rs)、[Responses 出站](../src/ai_gateway/providers/openai_responses.rs)、[Chat 出站](../src/ai_gateway/workbuddy.rs)、[列表](../src/gui/request_browser.rs)、[详情](../src/gui/request_log_detail.rs)。

源码已实现，新增隔离内存 SQLite 夹具覆盖重复迁移、客户端字段保留、概要更新不依赖详情、后续状态更新保留和显式 `false`、旧 API 兼容。按用户测试分工未执行夹具、未启动应用、未发真实模型请求；本轮编译和产物状态由 [品牌与交付](customizations/desktop-and-packaging.md#当前交付状态) 单独登记，其他平台与异常场景待用户验收；当时开发未单独升版本，现随 `v0.4.30-3` 汇总发布，历史构建不替代本版 Actions 结果。

## 2026-09-20：上游响应头

- 日志详情新增“上游响应头”JSON 页签，支持现有搜索、折叠和复制操作。
  用于查看 `x-codex-turn-state`、`x-request-id`、限额等 HTTP 响应头；
  这些信息不属于 SSE/JSON 正文。
- 数据库新增可空字段 `upstream_response_headers_json`，详情接口对应
  `upstreamResponseHeadersJson`。旧数据库自动补列，历史值保持空；过去没有
  记录的响应头无法恢复，界面显示“没有记录”。列表查询不增加详情数据读取。
- 收到上游 HTTP 响应后、检查错误状态和读取正文之前记录，覆盖 Responses
  （包括 ChatGPT 登录渠道、compact）、Chat Completions、Anthropic、搜索和生图。
  没有收到 HTTP 响应的连接失败没有响应头。内部多次请求或重试时保存最近一次
  由 provider 处理的上游响应头，不表示完整的每次重试历史。
- 遵守“详细日志”开关，通过原有后台写入队列保存。后续 usage、状态及 SSE
  更新不会清空已经保存的响应头。关闭详细日志时不记录此字段。
- 沿用请求头脱敏规则：Authorization、API Key、Cookie、Set-Cookie 等隐藏值；
  保留诊断字段，重复响应头以数组保存。不修改实际发给客户端的响应头。
- 验证涵盖旧库迁移、重复初始化、脱敏、多值头、后续更新保留，以及本地模拟
  上游的 SSE、JSON、400/429 和关闭详细日志场景。

## 背景

请求日志列表已经能展示 `id`、`model id`、`stream`、`channel`、`status`、`tokens`、cache、cost、TTFT、latency、created at 等概要字段，但列表不适合排查协议转换问题。

排查 DeepSeek ChatCompletions 与 OpenAI Responses 相互切换问题时，最需要对比的是：

- Codex 发送给 `/ai-gateway/v1/responses` 的原始 Responses 请求。
- AI Gateway 转换后发给上游渠道的请求。
- 上游返回后，AI Gateway 记录到的最终响应或错误。

因此本补丁增加详情查询接口和 GUI 详情弹窗，并把详情内容做成可折叠的 JSON 查看器。

## 用户可见变化

请求日志列表新增详情入口。点击某条日志的详情后，GUI 会打开一个可调整大小的弹窗。

弹窗结构：

- 顶部显示当前日志概要：`id`、`model`、`channel`、`protocol`、`stream`、`status`、`tokens`、`ttft`、`latency`、`created at`。
- 主体使用 notebook tab 展示：
  - Codex 请求
  - 上游请求
  - 响应
  - 错误信息（仅失败日志有）
- JSON tab 使用 `StyledTextCtrl` 展示，不再保留左侧树形栏。
- JSON 查看器支持语法高亮、行号、折叠 margin、双击折叠行。
- 顶部提供“展开代码 / 折叠代码”按钮，用于批量展开或折叠所有 JSON 子元素。

## 后端落库

请求日志仍使用 SQLite，数据库文件名：

```text
ai-gateway-request-logs.sqlite
```

数据库路径由 `request_log::database_path(config)` 计算，默认放在 `state_path` 同级目录。

核心表：

```sql
CREATE TABLE IF NOT EXISTS ai_gateway_request_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    request_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    stream INTEGER NOT NULL,
    channel TEXT NOT NULL,
    provider_type TEXT NOT NULL,
    status TEXT NOT NULL,
    input_tokens INTEGER,
    output_tokens INTEGER,
    total_tokens INTEGER,
    read_cache_tokens INTEGER,
    read_cache_hit_rate REAL,
    write_cache_tokens INTEGER,
    cost_usd REAL,
    latency_ms INTEGER,
    ttft_ms INTEGER,
    created_at_ms INTEGER NOT NULL,
    error_message TEXT,
    request_json TEXT,
    upstream_request_json TEXT,
    response_json TEXT
);
```

本次补丁新增或强化的详情字段：

- `request_json`：Codex 原始请求体。
- `upstream_request_json`：转换后发给上游 provider 的请求体。
- `response_json`：最终响应或 completed response 对象。
- `ttft_ms`：首个 token 类 SSE 事件出现的耗时。
- `latency_ms`：请求完成或失败的总耗时。

兼容旧库时会尝试执行：

```sql
ALTER TABLE ai_gateway_request_logs ADD COLUMN upstream_request_json TEXT
```

如果列已经存在，会忽略 duplicate column 错误。

## 接口

列表接口：

```http
GET /ai-gateway/request-logs?limit=200
```

详情接口：

```http
GET /ai-gateway/request-logs/{id}
```

详情接口返回结构：

```json
{
  "log": {
    "id": 1,
    "requestId": "...",
    "modelId": "...",
    "stream": true,
    "channel": "...",
    "providerType": "chat_completions",
    "status": "completed",
    "requestJson": "{...}",
    "upstreamRequestJson": "{...}",
    "responseJson": "{...}"
  }
}
```

`requestJson`、`upstreamRequestJson`、`responseJson` 是字符串形式保存的 JSON。GUI 读取后会重新 parse 并 pretty print；如果 parse 失败，则按原始字符串展示。

## Provider 侧记录点

OpenAI Responses provider：

- 上游请求基本透传 Responses 结构。
- 发送前把上游请求体序列化写入 `upstream_request_json`。
- 非流式完成时写入 usage、latency 和 response。
- 流式时通过 SSE 观察器记录 TTFT 和最终 completed response。

DeepSeek ChatCompletions provider：

- 发送前先完成 Responses -> ChatCompletions 转换。
- 转换后的 chat body 写入 `upstream_request_json`。
- 上游响应再转换回 Responses 语义后写入日志。
- DeepSeek cache usage 会映射到请求日志的 read/write cache 字段。

## GUI 实现

详情弹窗实现文件：

```text
src/gui/request_log_detail.rs
```

列表和异步详情加载逻辑在：

```text
src/gui.rs
src/gui/request_browser.rs
src/gui/api.rs
src/gui/text.rs
```

GUI 详情加载流程：

1. 用户在请求日志列表点击详情。
2. GUI 后台线程调用 `ApiClient::ai_gateway_request_log_detail(id)`。
3. 主线程 timer 轮询结果。
4. 成功后调用 `request_log_detail::show(...)` 打开 modal dialog。
5. 弹窗内部为每个 JSON 内容创建一个 `StyledTextCtrl`。

此前曾尝试左侧树 + 右侧代码查看的布局，但左侧树没有实际调试价值，并且会挤压 JSON 内容区域。本补丁移除左侧栏，只保留一个更大的 STC 代码区。

## JSON 高亮和折叠

当前没有引入 WebView，也没有引入 JS/HTML JSON viewer。原因是请求日志详情属于本地调试工具，优先使用 wxDragon 原生控件，保持依赖轻量。

`StyledTextCtrl` 配置：

- 行号 margin：margin `0`。
- 折叠 symbol margin：margin `2`。
- fold marker：使用 STC folder marker `25..31`。
- fold level：按 JSON 的 `{`、`[`、`}`、`]` 逐行计算。
- 只读：内容写入、样式和 fold level 完成后设置 read-only。

折叠逻辑：

- 如果某行最后一个结构字符是 `{` 或 `[`，该行标记为 fold header。
- 如果某行以 `}` 或 `]` 开头，显示层级会先减一。
- 字符串内部的 `{`、`[`、`}`、`]` 会被忽略，避免误判 JSON 字符串内容。
- 点击 fold margin 或双击 header 行会调用 `toggle_fold(line)`。
- “展开代码 / 折叠代码”按钮遍历所有 fold header，并统一设置展开状态。

语法高亮是轻量实现，按字节扫描 JSON：

- object key：蓝色加粗。
- string：绿色。
- number：棕色。
- `true` / `false` / `null`：紫色。
- 标点：灰色。

这不是完整 JSON lexer，但足够覆盖 pretty JSON 的调试查看场景。

## wxDragon Vendor Patch

crates.io 上的 `wxdragon 0.9.16` 已有 STC 基础能力，但缺少本次折叠体验需要的几个 API：

- `SetMarginMask`
- `SetMarginSensitive`
- `SetFoldFlags`
- `SetAutomaticFold`
- `wxStyledTextEvent::GetPosition`
- `wxStyledTextEvent::GetMargin`

如果只依赖本机 `D:/rust_demo/wxDragon`，GitHub CI 无法复现。因此本补丁把 wxDragon 代码 vendored 到：

```text
vendor/wxdragon/
```

并在根 `Cargo.toml` 增加：

```toml
[patch.crates-io]
wxdragon = { path = "vendor/wxdragon/rust/wxdragon" }
wxdragon-sys = { path = "vendor/wxdragon/rust/wxdragon-sys" }
wxdragon-macros = { path = "vendor/wxdragon/rust/wxdragon-macros" }
```

同时 `gui` feature 显式启用 wxDragon 的 STC feature：

```toml
gui = ["dep:image", "dep:wxdragon", "wxdragon/stc", "reqwest/blocking"]
```

本次对 vendor 的实质修改点只在 STC 相关文件：

```text
vendor/wxdragon/rust/wxdragon-sys/cpp/include/widgets/wxd_styledtextctrl.h
vendor/wxdragon/rust/wxdragon-sys/cpp/src/styledtextctrl.cpp
vendor/wxdragon/rust/wxdragon/src/widgets/styledtextctrl.rs
```

其它 vendor 文件是为了让 CI 可以从仓库内完整构建 wxDragon。

## CI 和构建注意事项

由于使用 vendored wxDragon，release workflow 里增加了 wxWidgets / wxDragon CMake build cache 清理，避免 CI 复用旧 CMake cache 后仍指向旧源码路径。

Windows release 构建命令：

```powershell
cargo build --release --features gui --bin codexhub
```

如果本地旧 exe 正在运行，Windows 会拒绝覆盖：

```text
failed to remove file target\release\codexhub.exe
拒绝访问。 (os error 5)
```

测试阶段可以先结束 `codexhub` 进程后重试。

## 验证记录

本补丁完成后已验证：

```powershell
cargo fmt --check
cargo test --bin codexhub
cargo build --release --features gui --bin codexhub
```

其中 `cargo test --bin codexhub` 通过 183 个测试。

## 后续维护规则

- 请求日志详情只展示调试必要字段，不在弹窗里做复杂编辑功能。
- JSON viewer 继续使用原生 `StyledTextCtrl`，不要回退到 WebView。
- 新增 provider 时必须记录转换后的上游请求体，方便与 Codex 原始请求对比。
- 如果未来 wxDragon 发布版本补齐 STC API，可以考虑移除 vendor patch，回到 crates.io 依赖。
- 如果继续保留 vendor，升级 wxDragon 时要重新确认 STC patch 是否仍然存在。
