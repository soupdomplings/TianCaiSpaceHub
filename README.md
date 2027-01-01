# TianCaiSpaceHub

**V1.2.2** · [下载与更新说明](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.2.2) · [版本记录](docs/releases/v1.2.2.md) · [文档目录](docs/README.md)

V1.2.2 改进[厂商模型列表获取和 Claude、GPT 型号适配](docs/dynamic-codex-models.zh-CN.md)，并在[独立生图与改图失败](docs/ai-gateway-image-generation-5.5-5.6.zh-CN.md)时提示排查方向。

本版也包含 V1.2.0 的[可选预测消息](docs/customizations/codex-predictions.md)、增强启动自动复检、接入设置与小分队加载改进，以及下载重试和续传。切回会话时可恢复已有建议。

## 早期版本记录

2026-10-11 三客户端 MCP 名称统一：Codex、WorkBuddy、天工均使用已保存环境名称（如 `MCP196`）；已有旧 hash 名或前环境名须在对应客户端“预览接入 → 确认”后更新，完成后不保留旧名重复连接。已有名称占用、外部修改、归属歧义和未确认操作继续保护。完整版本仍 `0.4.30-5`、唯一 `main`，本轮源码、编译、打包与用户验收见 [v5 交付](docs/releases/v0.4.30-5.md)，旧包不含此次三端统一修复。 同轮兼容天工刷新工具时重复但相同的会话头；静态代码与工具列表 HTTP 404 现象吻合，具体效果待用户用新包验证。 本轮最终 Windows GUI/测试代码 check 18.86 秒与 GUI build 49.82 秒、EXE 静态身份核对通过；未运行测试或产品，macOS 构建与各端实机待验收。 本轮修复 `b3d704e` 已推送，两平台 Actions 已确认 job 开始；按要求停止等待完成，包结果和实机待确认，链接与源码身份见 v5 交付。

2026-10-11 历史 MCP 接入修复：Hub 留有接入记录、但客户端连接已删除时，现在可“预览接入 → 确认”重新添加；Codex 使用已保存环境名称（如 `MCP196`）。检查只读取配置，检测本机桥才读取工具清单；重新登录后应先预览确认更新客户端。操作错误与拒绝原因直接显示在对应客户端区域。完整版本仍 `0.4.30-5`，本轮源码/构建/验收见 [v5 交付](docs/releases/v0.4.30-5.md)，历史安装包不自动获得此修复。 本轮修复 `eae9b9b` 已推送，Windows/macOS Actions 已开始运行；按要求停止等待，包生成/核验及用户验收待确认，完整运行身份见 v5 交付。

2026-10-11 安装升级修复：用户反馈 v5 MSI 安装后仍运行 v4。已确认旧包语言标识 `0`、新包升级限定 `1033`，漏掉旧产品；两版数字文件版本也都为 `0.4.30.0`。当前修复忽略升级语言限制、写入数字二开修订号并支持同修订重打包覆盖；新装与升级均显示“确认 → 进度 → 成功”，成功后可选“打开 TianCaiSpaceHub”或“完成”。完整版本仍 `0.4.30-5`。修复 `4966b1f` 已推送，[新 Windows Actions](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38121034272) 已开始编译，WiX 安装已通过，按用户要求停止等待；修复包生成/核验和安装升级仍待完成，详见 [v5 交付](docs/releases/v0.4.30-5.md)。下方首次 main 包不含这次升级修复。

2026-10-11 前一轮打包启动记录：`main` 的 `b05b489`（含 NVWA 自动重新认证）已启动 [Windows](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38116693075) 和 [macOS](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38116694993) 手动 Actions 打包，两者核对时均为 `in_progress`。此前 Windows 失败的 WiX 扩展安装参数已修正，并前移到编译前；macOS 原编译/打包已成功，失败于等待 Windows 发布清单，本次手动 `main` 构建跳过该等待。按用户要求停止等待完成；成功后安装包放在对应 Actions 的 Artifacts，既有 v5 标签及 Release 不变，完整身份与验证边界见 [v5 交付](docs/releases/v0.4.30-5.md)。下方旧构建与反馈保留原日期归属。

[English](README.en.md)

[文档总入口](docs/README.md) · [二开功能总表](docs/customizations/README.md) · [二开变更记录](docs/customizations/CHANGELOG.md)

当前 MCP 入口为 **Dumpling-MCP**：在“帮助 → 显示 Dumpling-MCP”勾选后显示，默认隐藏并保存选择，使用 Hub 品牌透明线条图标。Codex、WorkBuddy、天工连接都按已保存环境名称显示（如 `MCP196`），各端旧名称可通过预览确认更新接入迁移；五个客户端按钮有悬浮说明，工具目录显示服务返回的中文简介、说明与原始代码，来源为 MCP `tools/list`。用户已反馈通过 Hub 接入 Codex MCP，本轮新行为待验收，产物以 [最新 v5 交付](docs/releases/v0.4.30-5.md) 为准。

Windows 关机/注销明确放行，普通 × 仍隐藏到托盘；MSI 完整交互安装成功页提供“打开 TianCaiSpaceHub”和“完成”，仅点击打开才启动。关机实机效果与 Actions MSI 生成/安装待用户验收，见 [桌面与交付](docs/customizations/desktop-and-packaging.md)。

维护日期：2026-10-10。当前开发基线为 `v0.4.30-5`，只维护唯一 `main`，上游来源仍为 CodexHub `v0.4.30`。[NVWA MCP](docs/customizations/nvwa-mcp.md) 的认证入口为“账号密码”和“认证服务连接”；新环境默认密码，新切到认证服务连接默认勾选共享应用，主区填写代表账号、`ClientID`、`ClientSecret`，取消勾选才使用浏览器页面授权。说明为“在认证服务管理添加应用服务，获取ClientID和ClientSecret”，页面 `?` 原生帮助提供完整配置步骤及共享身份含义。旧已保存认证方式加载不变，下拉保持可切；密码不要求应用 ID，签名算法仅共享模式在高级设置显示，浏览器限定账号为高级可选项。

仍只填一个 NVWA 服务地址，认证地址默认同服务。高级 MCP 输入默认直接显示 `/mcp`，可改路径或完整 HTTP(S) 地址；空值与 `/mcp` 同义，路径跟随部署前缀、完整 URL 独立覆盖。独立认证地址、租户和登录单位仍在高级设置。

密码与 ClientSecret 直接可见。共享开关保留应用资料、主认证下拉清理旧材料，两者仍取消旧授权。服务方式勾选“保存应用密钥”后点击“保存环境”立即系统保护保存 ClientSecret，不依赖登录；载入有引用环境显示已保存并恢复勾选，秘密不从 API 回填。空输入仅复用完全未改环境的现有引用，取消勾选并保存移除；密码记住仍成功后存，普通配置仅引用。

密码登录默认闲置 30 分钟超时，正常认证访问更新会话，Hub 不按登录后 30 分钟硬判到期；换票 token 默认固定 24 小时、调用不延长，应用 `tokenValidTime` 可覆盖。准确固定期限显示 UTC 到期时间和剩余时间，没有服务时间则只说明规则；真实会话由服务决定。默认租户、账号/返回租户展示及易懂预览继续保留。显式登录 HTTP 401 按取票/换票/读取账号租户等步骤说明，仅改善诊断，不代表真实问题已修复。

本轮 Windows locked GUI build 22.88 秒、38 条警告通过，独立 EXE 版本/x64 PE/导入/复制哈希核对通过、未运行，目录 `outputs/dumpling-v0.4.30-5-windows-20261010/`；包含页签、名称迁移、工具说明和关机调整。此前 auth-expiry 等历史 EXE 保持原归属，最新源码与产物身份见 [v5 交付](docs/releases/v0.4.30-5.md)。用户已反馈本机测试版“可以了”并授权发布；完整标签与非草稿 Pre-release 已创建，两平台安装包已开始由 Actions 构建，完成后自动上传；按用户要求不等待构建完成。该反馈不扩大为 Windows MSI、macOS 或全部 MCP 调用验收。

当前 `main` 后续追加 NVWA 自动重新认证修复：账号密码勾选“记住密码”并登录成功，或共享应用勾选“保存应用密钥”并保存环境及登录成功后，认证过期会在下次使用前自动取得新认证，核对同一用户/身份/租户并保留已有客户端连接。身份核验及直接 MCP 检测的真实 HTTP 401 路径已补齐；已发送的工具操作不重放，浏览器个人授权及登录挑战仍需人工。该追加修复未发布，既有 `v0.4.30-5` 标签和包保持原身份；构建及验收状态见 [当前专题](docs/customizations/nvwa-mcp.md)。

既有多模型与专用入口隔离、网页导入、天工自动重连/真实任务/完整历史/局部消息同步继续保留。IM 使用 `/tg` 选择天工、`/gpt` 返回 ChatGPT（Codex），沿用平台会话、目录和模型流程；飞书/企微以按钮审批，微信使用文字选项，`/wb` 仍提示暂不支持外部任务。桌面消息同步按实际安装与运行能力识别，首次从 Hub 启用本机通道，保留身份、原生执行、审批和未保存消息保护。

Windows 优先、macOS 次之；发布包统一由 GitHub Actions 构建，本地不生成发布安装包。此前 [v0.4.30-4 交付](docs/releases/v0.4.30-4.md) 及已发布包保留原身份；旧编译/反馈不等于本轮 NVWA 验收。完整版本通过标签和 Releases 管理，不建立额外开发或版本分支。

## 产品预览

| 功能 | 说明 |
| --- | --- |
| 远程和本地同屏操作 | 支持飞书、微信、Telegram 远程连接本地 Codex App、Codex VS Code 插件和 Codex CLI，同一个 Codex 会话可以在 IM 和本地客户端之间同步操作。 |
| 本地 Codex 接入 | 不修改任何 Codex 前端代码，通过本地 backend 连接 Codex App、VS Code 插件和 Codex CLI。 |
| Codex 会话管理 | 在 GUI 中管理 Codex 历史会话；切换 provider 或接入 AI Gateway 后，可以把旧会话移动到当前入口，让 Codex App 左侧继续看到。 |
| 支持 IM 端管理 Codex 会话 | 利用 Codex 原生 remote-control 协议，在 IM 里创建会话、恢复会话、处理审批。 |
| 内置 AI Gateway | 让 Codex App 继续使用原生 Responses 入口，同时可以在本地 GUI 中接入 OpenAI、DeepSeek、Anthropic/Claude、智谱 Anthropic（API / Coding Plan）等模型渠道。 |
| WorkBuddy 多模型 | 逐条新增、编辑、删除与撤销，独立渠道和地址，保留原生配置中的其他模型；大模型列表显示各渠道的适用接入点。详见 [WorkBuddy](docs/workbuddy.md) 和 [用途与隔离](docs/customizations/client-channel-scope.md)。 |
| 天工 Claw 接入 | 独立页签管理多个模型，适配厂商参数及流式响应，支持撤销配置；保存模型无需重启天工。`v0.4.30-3` 纳入天工复用飞书、微信、企业微信原有会话流程、完整目录/模型设置、同步与审批；`/wb` 外部任务暂不支持，其他平台及异常场景待验收，详见 [模型接入](docs/customizations/gmclaw.md) 和 [外部消息接入](docs/customizations/gmclaw-im.md)。 |

<p align="center">
  <img src="docs/assets/product/main.png" alt="TianCaiSpaceHub GUI 状态和配置界面" width="900">
</p>
<p align="center">
  <img src="docs/assets/product/codex-app-chat.png" alt="Codex App 会话同步和图片结果" width="900">
</p>
<p align="center">
  <img src="docs/assets/product/deepseek.jpg" alt="Codex App 通过 AI Gateway 使用 DeepSeek 模型" width="900">
</p>

AI Gateway 是 `TianCaiSpaceHub` 内置的本地模型入口。Codex App 仍然按它熟悉的方式发送请求，`TianCaiSpaceHub` 在本地把请求转到你配置的模型渠道，并把返回结果整理回 Codex 能消费的格式。渠道、模型列表、模型映射、请求日志和生图工具过滤都可以在 GUI 里完成。

<p align="center">
  <img src="docs/assets/product/feishu-mobile-image.jpg" alt="飞书移动端展示 Codex 图片结果" width="360">
  <img src="docs/assets/product/tg.jpg" alt="Telegram 移动端创建 Codex thread" width="360">
</p>
<p align="center">
  <img src="docs/assets/product/syn.png" alt="飞书 IM 与本地 Codex CLI 同步会话" width="900">
</p>


## 快速使用

Codex App 和 VS Code 插件通常只需要：下载程序 -> 配置 AI Gateway -> 写入 Codex 配置 -> 重启 Codex。只有需要飞书、微信、Telegram 远程控制时，才需要接入 IM。Codex CLI 需要按第 7 步单独启动 app-server。

### 0. 前置条件

- macOS、Windows 或 Linux 设备
- Codex App、Codex VS Code 插件或 Codex CLI
- 不需要 ChatGPT 账号，也不需要“加速网络”
- 至少一个模型服务 API Key：OpenAI Responses、DeepSeek、Anthropic/Claude、智谱 Anthropic（API / Coding Plan）或其它兼容渠道
- 可选 IM 通道：只有需要飞书、微信、Telegram 远程控制时才需要

### 1. 安装

从 GitHub Releases 下载对应版本的 Windows MSI/便携 ZIP 或 macOS DMG/App ZIP。macOS 将 App 拖到 Applications 后打开，系统提示来自互联网时按提示确认；Windows 便携包解压后打开其中的 EXE。当前源码统一使用 `TianCaiSpaceHub.exe` 和 `TianCaiSpaceHub.app`；已发布 `v0.4.30-2` 包仍保留当时的 `TianCaiSpace Hub.exe`、MSI 内 `CodexHub.exe` 及 `TianCaiSpace Hub.app`，更名未回写旧包。这个 App 不安装开机启动项，也不自动常驻后台。

Linux 仅保留历史用法参考：旧包 `TianCaiSpace Hub Linux x86_64.AppImage` 可用 `chmod +x "TianCaiSpace Hub Linux x86_64.AppImage"` 赋予执行权限。当前二开只发布 Windows/macOS，本轮不扩展 Linux。

当前二开版已取消帮助菜单、托盘和启动时的更新检查。升级时使用指定版本的安装包或便携包，先退出旧 Hub 并备份配置；详见 [桌面与交付说明](docs/customizations/desktop-and-packaging.md)。

### 2. 打开应用

打开 `TianCaiSpaceHub`。GUI 会自动启动本地 backend，并在退出时关闭本次启动的 backend。

状态概览显示本地服务运行后继续下一步。

### 3. 接入 IM 通道（可选，远程控制时需要）

切到“聊天工具接入”页面，选择一个通道：

- 飞书：点击“扫码使用新机器人”，按二维码流程完成接入。
- Telegram：填写 BotFather 提供的 Bot Token，点击“保存并接入”。当前支持私聊文本、图片/文件输入、原位菜单与审批状态更新、同一 turn 的命令和子代理协作进度聚合，以及 Agent 回复草稿流式展示；群聊不会接入。
- 微信：点击“扫码连接微信”，使用微信扫码确认。
- 企业微信：点击“添加企业微信机器人”，使用企业微信扫码确认。支持私聊/群聊文本、流式与最终回复、图片文件、初始/历史会话选择卡片和审批模板卡片。

接入成功后，状态概览里的“IM 通道”会显示可用。之后正常使用不需要反复扫码或重新填 token；只有更换机器人时才需要重新接入。

自 `v0.4.30-3` 起，天工外部消息直接从聊天接入：在已连接的飞书、微信或企业微信中发送 `/tg`，Hub 自动准备授权、检查连接，并在需要时启动天工。天工页只保留模型配置与使用指引，无需填写桥接表单。选择当前平台原有的“新建会话”，或发送 `/tg new` 进入同一设置流程。飞书使用原卡片中的目录下拉、自定义目录和创建按钮；微信、企业微信沿用各自原有交互。选好目录与模型后，按当前界面确认创建；缺失目录仅在创建会话时建立，每个会话固定自己的目录和模型 ID。

模型可选择天工已有配置及 Hub 管理条目。天工表单只开放目录和模型；思考参数沿用所选模型接入配置，工具权限沿用天工策略。默认目录优先使用合法旧配置，否则使用天工数据目录下的 `workspace`；完整默认值、会话隔离与限制见 [外部消息接入](docs/customizations/gmclaw-im.md)。

可先正常打开天工，再发送 `/tg`。接入启用后，Hub 每 5 秒后台检查并自动识别同一用户官方天工的新运行授权；天工重启后等待就绪即可继续，无需重复切换命令。临时运行授权只留在内存，不写回配置或显示在聊天中。后台重连、普通消息和概览不会自行启动桌面或重放任务；需要启动时仍通过显式 `/tg`，最多等待 30 秒处理退出或初始化，不强退程序、不重复启动占用端口的实例。模型保存也不要求重启。

新会话会在天工创建真实场景/任务及会话元数据，用户消息、答复和审批提示保存到该任务。恢复入口展示全部桌面场景的任务，现有允许名单中获准的发送者均可浏览；同一会话一次只能由一个 IM 发送者认领。`/q` 释放认领，`/gpt` 成功切离时保留当前会话但释放认领；`/tg` 返回原会话时重新认领，若被他人占用可用 `/tg new` 新建。恢复沿用原目录、模型和记忆身份；最新一轮事件与保存状态共同判断是否可恢复，避免把天工正常结束后残留的 `processing` 误认为仍在执行。待审批、没有可确认结束记录或 Hub 结果未知的会话仍不能普通恢复。Hub 同时持久保存会话关联与状态，旧版本仅内存中存在且没有桌面消息的历史无法补全。已打开窗口通过局部能力适配同步消息；天工界面或接口缺少所需能力时说明具体原因，已保存正文保留，不强制重载或重启客户端，详见 [外部消息接入](docs/customizations/gmclaw-im.md)。

2026-10-06 用户已确认前阶段新版能自动连接天工；这是自动连接的有限验收，不替代历史恢复、审批、模型调用和桌面显示的验收。本轮历史恢复修复的构建与独立程序身份见 [品牌与交付](docs/customizations/desktop-and-packaging.md#当前交付状态)。

状态概览随 Codex、WorkBuddy、天工接入页签切换，公共页保留最近视角；切页不改变 IM 的 `/tg`、`/gpt` 选择。天工模型“已连接”表示当前 Hub 已收到对应本地入口请求、配置地址匹配且天工仍运行；没有请求时显示等待，退出或重启后重新识别。这个状态与 IM Harness 授权独立，也不代表上游模型调用已经验收。请求日志分别记录客户端与实际上游流式模式，上游流式聚合为完整 JSON 时显示 `Streaming (Upstream)`。WorkBuddy 外部任务、天工 Telegram 继续标明不支持。细节见 [模型接入](docs/customizations/gmclaw.md)、[请求日志](docs/ai-gateway-request-log-detail-patch.zh-CN.md) 与 [外部消息接入](docs/customizations/gmclaw-im.md)。

### 4. 配置 AI Gateway

切到 “Codex 接入” 页面，在 AI Gateway 区域添加模型渠道。GUI 会提供常用服务商模板，也可以手工填写：

- 渠道名称
- 服务商类型
- 第三方 Base URL
- API Key
- 模型列表

如果上游模型名和你希望在 Codex 里看到的名字不一致，可以在“编辑模型映射”里把一个上游模型映射成一个或多个 Codex 可见模型。例如上游要求 `GLM-5.3`，Codex 里可以显示成 `glm-5.3`。

如果渠道不支持 Codex 请求里的生图工具，勾选“过滤生图工具”即可实时移除 `image_generation` 工具，不需要再改 Codex 配置。

### 5. 写入 Codex 配置

在 “Codex 接入” 页面点击“写入 Codex 配置”。这一步会让 Codex App 和 Codex VS Code 插件连接到本机 `TianCaiSpaceHub`，并把模型请求交给本地 AI Gateway。

写入后如果想回到原来的 Codex 连接方式，点击“恢复 Codex 原有配置”即可。GUI 只在已经写入过配置时显示恢复入口，避免第一次使用时误操作。

### 6. 打开 Codex

正常启动 Codex App 或 Codex VS Code 插件，并打开 remote-control / 控制这台电脑。

连接成功后，`TianCaiSpaceHub` 里会看到 Codex 控制通道变为已连接。

不需要在 Codex App 的“连接”设置页里看到远程连接设备列表。这个项目走的是本地 backend + IM bridge，只要 `TianCaiSpaceHub` 的状态概览都正常，就可以直接在已接入的 IM 里使用。

如果 Codex App、Codex VS Code 插件和 Codex CLI 同时连接到 `TianCaiSpaceHub`，IM 端新建或恢复会话时会按固定优先级选择执行端：Codex App > Codex VS Code 插件 > Codex CLI。会话绑定后，后续消息会继续发给当时选中的执行端，直到该 IM 会话退出或重新绑定。

### 7. 使用 Codex CLI

如果希望 Codex CLI 和飞书 / Telegram / 微信交互，不需要替换 `codex` 命令，也不需要安装包装脚本。macOS、Windows 和 Linux 都按下面三步操作。

1. 打开 `TianCaiSpaceHub` 桌面程序，完成 IM 通道和 Codex 接入，并保持程序运行。

2. 在要操作的项目目录打开终端，启动 Codex app-server：

```bash
codex app-server --listen ws://127.0.0.1:3850 --remote-control
```

3. 再在同一个项目目录打开一个终端，连接本地 Codex TUI：

```bash
codex --remote ws://127.0.0.1:3850
```

完成后可以在 IM 里给机器人发消息，也可以在本地 Codex TUI 里继续使用同一个 Codex app-server。NVWA 默认使用 `3849`，此示例的 Codex app-server 使用 `3850`；可换成其它未占用的本机端口，但第 2 步和第 3 步里的地址必须一致。

### 8. 在 IM 里开始使用

在飞书、Telegram 私聊、微信或企业微信里给机器人发消息。

如果当前 IM 会话还没有绑定 Codex thread，机器人会先让你选择新建 thread 或恢复已有 thread。选择后，后续对话就会进入对应的 Codex thread。

微信链路依赖客户端下发的 context token。长任务或手机端长时间不活动时，微信客户端可能让 token 过期，导致本地 backend 暂时无法继续发送消息。遇到这种情况，在微信里发送 `!` 或 `?` 可以刷新 token；这两个激活消息只用于恢复发送链路，不会转发给 Codex。

## 网络与代理

TianCaiSpaceHub 的“网络”菜单提供三种出站模式：跟随系统代理、强制直连、自定义 HTTP/SOCKS5 代理。该设置只影响 TianCaiSpaceHub 访问模型服务、微信、Telegram、飞书 HTTP API 和更新地址，不会修改 macOS `launchctl`、Windows 用户环境变量或其它应用的网络设置。

使用 Clash、V2Ray 等本地代理时，可以选择“自定义 HTTP/SOCKS5 代理”，填写 `http://127.0.0.1:7890` 或 `socks5://127.0.0.1:1080`。daemon 正在运行时设置会立即生效。本地 GUI、Codex App、VS Code 与 TianCaiSpaceHub 之间的回环通信不会使用这个出站代理。

TUN / Network Extension 类型的 VPN 工作在 HTTP 代理层以下。如果它拦截回环流量，仍需要在 VPN 软件中排除 `localhost`、`127.0.0.1` 和 `::1`。

## AI Gateway

AI Gateway 解决的是“Codex 只认原生模型入口，但用户想用更多模型渠道”的问题。你在 GUI 里配置渠道后，Codex App 看到的仍然是普通模型列表；真正的上游请求由 `TianCaiSpaceHub` 负责转发和转换。

当前重点能力：

- OpenAI Responses 渠道：适合原生 Responses 或兼容 Responses 的模型服务。
- DeepSeek Responses 渠道：原生对接 DeepSeek `/v1/responses`，支持官方 hosted web search、function 和 `apply_patch`。
- DeepSeek Chat / Chat Completions 渠道：保留旧接入方式，把 Codex 请求转换成 Chat Completions，再把返回结果转换回 Codex 可消费的格式。
- Anthropic Messages 渠道：用于 Claude / Anthropic 兼容模型，支持文本、图片、工具调用、思考输出和 web search 的协议转换。
- 智谱 Anthropic 渠道：普通智谱 API 与 Coding Plan 统一走 Anthropic Messages；模型列表使用 API Key 从智谱独立目录自动获取，并处理 GLM web search 的返回差异。
- 模型映射：解决上游模型名大小写、别名、第三方转发命名不一致的问题。
- Codex 可见模型：控制 Codex App 模型列表里展示哪些模型。
- 请求日志：记录 Codex 原始请求、发给上游的请求、返回结果、错误、token、缓存、耗时和请求包大小，方便排查首帧慢、超时和协议转换问题。
- 过滤生图工具：默认关闭；打开后 AI Gateway 会从请求中移除 Codex 的 `image_generation` 工具，适合不支持生图工具的渠道。

这些能力都在 GUI 中操作，不需要用户手写配置文件。

## 交流与支持

有问题可以提 GitHub issue，也可以关注公众号后直接发消息给我。

<img src="docs/assets/wechat-public-account.jpg" alt="微信公众号" width="220">

## IM 命令

`v0.4.30-3` 中，飞书、微信和企业微信使用 `/tg` 首次启用或切换到天工、`/gpt` 返回 Codex；启用后的天工重启会自动恢复连接，`/wb` 暂不可用并保持当前模式。天工模式下 `/q` 退出并释放当前会话认领，保留天工模式并回到该平台原有的新建/恢复入口；`/tg new` 直接打开同一会话设置。按当前卡片按钮或文字菜单选择目录、模型并创建真实桌面任务，恢复列表读取全部桌面场景任务，沿用所选任务的会话、目录与记忆身份。`/s` 会明确提示尚未停止任务，需要回天工桌面处理。执行中、待审批、已被其他 IM 发送者认领或状态未知时有保护，详见 [天工外部消息](docs/customizations/gmclaw-im.md)。Telegram 继续使用 Codex 路径。

以下为原 Codex 模式命令，按卡片提示操作：

```text
/q         中断并清除当前绑定
```

审批卡片在选择后会高亮并标记为已处理，避免聊天里堆了很多卡片后分不清哪些已经操作过。

## 恢复 Codex 原有配置

GUI 里点击“恢复 Codex 原有配置”即可恢复写入前的 Codex 连接方式。恢复后，Codex App 不再通过本地 AI Gateway 发模型请求。

这一步不会卸载 Codex，也不会删除 Codex 的会话历史。

## 项目边界

`TianCaiSpaceHub` 只支持干净的 Codex remote-control 路径。

它不会：

- 安装 `codex` 包装命令
- 替换 Codex CLI
- 通过 shim 启动 Codex App
- 安装登录项或开机启动项
- 自动常驻后台
- 替换 Codex App、Codex CLI 或 VS Code 插件的原始可执行文件

本地 backend 只会在用户明确打开 GUI 或主动从开发工具启动时运行。

## 技术说明

主链路：

```text
Codex App / Codex VS Code 插件 / Codex CLI app-server
  |
  | chatgpt_base_url = "http://127.0.0.1:3847/backend-api"
  | 用户打开 remote-control，或启动 codex app-server --remote-control
  v
官方 Codex app-server
  |
  | outbound remote-control websocket
  v
TianCaiSpaceHub 本地 backend
  |
  | 飞书 websocket 事件 / 消息卡片 API
  | Telegram long polling / Bot API
  | 微信 iLink long polling / sendmessage
  | 企业微信 AI Bot WebSocket / aibot_send_msg
  v
IM 通道
```

本项目实现官方 remote-control endpoint：

```text
POST /backend-api/wham/remote/control/server/enroll
GET  /backend-api/wham/remote/control/server
```

Codex remote-control 要求 ChatGPT 兼容的 auth mode。这个项目采用本地 `ChatgptAuthTokens` 形态，用来通过 Codex 客户端的 remote-control 账号检查。API-key-only auth 不能启动 remote-control。

Thread 绑定模型：

- Codex app-server 仍然维护 thread 生命周期和历史
- 一个 IM 会话同一时间只绑定一个 Codex thread
- 如果 IM 会话还没绑定 thread，bridge 会先给出新建或恢复 thread 的入口
- 从 IM 恢复某个 thread 后，会订阅这个 thread 后续的 remote-control 事件
- IM 发起的 turn 会按 turn id 记录来源，避免 userMessage 回显

## 开发

Cargo package 为 `tiancaispacehub`，binary 为 `TianCaiSpaceHub`。当前功能测试由用户负责；以下仅检查编译与生成调试 EXE，不启动应用或执行测试。Windows/macOS 发布安装包统一由 GitHub Actions 生成。

V1.0.34 起，组网核心从仓库内源码编译，开发环境需要 Rust 1.95 及以上和 `protoc`。Windows 可使用官方 Protocol Buffers v29.3，将 `PROTOC` 指向 `bin/protoc.exe`、`PROTOC_INCLUDE` 指向同包的 `include/`；macOS 可用 `brew install cmake protobuf`。这些仅为构建依赖，用户运行 Hub 不需安装组件。来源、裁剪和后续二开入口见 [vendor 说明](vendor/easytier/SOURCE.md)及[组网专题](docs/customizations/remote-network.md)；常规格式检查限于 Hub 自有 package，保留导入源码原有格式。

```powershell
cargo fmt --package tiancaispacehub -- --check
cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub
cargo build --locked --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub
```

daemon 运行时常用状态接口：

```text
GET http://127.0.0.1:3847/api/status
GET http://127.0.0.1:3847/api/remote-control/status
GET http://127.0.0.1:3847/api/remote-control/backend-status
GET http://127.0.0.1:3847/api/events
```

## 安全说明

- daemon 默认只绑定 `127.0.0.1`，不要直接暴露到公网
- 本地保存的 IM token、模型 API Key 和 Codex 认证信息都是 secret，不要提交
- 飞书和 Telegram 附件会分别下载到本地状态目录旁边的 `.im/attachments/feishu/` 与 `.im/attachments/telegram/`
- 真正使用时建议配置 `allowedOpenIds` 和 / 或 `allowedChatIds`
- bridge 可以替 IM 用户向 Codex 提交审批决定，所以飞书 / Telegram / 微信 / 企业微信访问权限应视为等价于本地 Codex 审批权限

## 更多文档

- [架构](docs/architecture.md)
- [WorkBuddy 接入](docs/workbuddy.md)
- [OpenAI Chat Completions 接入](docs/openai-chat-completions.md)
- [微信集成计划](docs/wechat-integration-plan.zh-CN.md)
- [认证说明](docs/auth-notes.zh-CN.md)
- [排障](docs/troubleshooting.md)

## License

Apache-2.0
