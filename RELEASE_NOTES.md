# TianCaiSpaceHub v1.2.2

本次更新改进了模型列表获取、Claude 与 GPT 型号识别，以及生图失败时的提示。从 v1.1.5 或更早版本升级，也能直接获得 v1.2.0 的预测消息、增强启动和下载续传功能。

## v1.2.2 本次更新

- **获取模型列表**。厂商提供的完整列表地址现在可以保留查询参数。遇到临时网络故障会限时重试，获取失败时会提示排查方向，诊断信息会省略密钥和查询内容。
- **Claude 模型**。识别 Opus 5.5 和 Sonnet 5 的完整型号，并在没有名称冲突时建议 `opus-5.5` 和 `sonnet-5`。已有的手动映射和旧型号继续可用。
- **GPT 模型**。GPT-6.2 Sol、GPT-6.2 Astra 和 GPT-6.3 Astra 分别使用对应的模型指令、工具配置和推理档位。客户端的全局上下文设置继续生效，实际窗口受型号上限约束。6.3 Astra 在客户端和渠道支持时可使用持续模式。
- **生图与改图**。保存默认生图模型时，如果没有匹配的独立渠道，Hub 会给出提示。独立请求失败时，可在请求日志中区分渠道停用、型号或接口不支持、权限、限流和网络问题。旧默认型号无匹配且渠道支持时，会建议手动选择 Sunburst，保留你的原设置。[生图设置与日志说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.2.2/docs/ai-gateway-image-generation-5.5-5.6.zh-CN.md)

## v1.2.0 功能回顾

**ChatGPT / Codex 预测消息**

本机对话回复完成后，输入框可以建议下一条消息。按 **Tab** 填入草稿，编辑后自行发送。打字时建议隐藏，清空草稿后可以恢复。切回同一会话时，如果这一轮的建议还在客户端缓存中，就能直接恢复，无需再次请求模型。

在 Hub「ChatGPT / Codex → 接入设置 → 模型与请求」开启「显示预测消息」，完全退出客户端，再从 Hub 增强启动。确认客户端「常规 → 编辑器」中的预测开关已开启。预测默认跟随主对话，也可以单独指定模型、渠道和推理强度。

**预测默认关闭。** 开启后，所选渠道会收到当前有效会话上下文，可能包含早期消息、工具结果和附件信息，并可能额外计费。[预测消息使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.2.2/docs/customizations/codex-predictions.md)

**增强启动、桌面操作与下载**

- 增强启动后自动复检，也可以点击「重新检测」。改善了历史会话恢复、分页重试和浏览器识别。
- 重新整理接入设置、模型列表、远程连接和工具页面。编辑模型时会保留草稿，同名厂商提示和操作反馈更清晰。
- 天才小分队优先显示余额和密钥列表，组织工作台切页时可以复用近期结果，点击「刷新」即可获取最新数据。
- Hub 更新中断后可以直接重试。客户端管理重新下载同一安装包时，符合条件的下载可从断点继续。

## 下载安装

| 系统 | v1.2.2 下载 |
| --- | --- |
| Windows x64 | [MSI 安装版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-v1.2.2-windows-x64.msi) · [ZIP 便携版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-v1.2.2-windows-x64.zip) |
| macOS（Apple 芯片与 Intel） | [通用 DMG](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-v1.2.2-macos-universal.dmg) |
| 银河麒麟桌面 V10（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-1.2.2-Kylin-V10-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-1.2.2-Kylin-V10-arm64.deb) |
| 统信桌面 UOS V20（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-1.2.2-UOS-V20-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.2/TianCaiSpaceHub-1.2.2-UOS-V20-arm64.deb) |

Windows 和 macOS 用户可在 Hub「帮助 → 版本与维护 → 检查更新」获取新版。升级后请完全退出 ChatGPT / Codex，再从 Hub 增强启动。

银河麒麟 V10 和统信 UOS V20 用户可运行 `dpkg --print-architecture` 查看架构，选择对应的 DEB。配套 SHA-256 校验文件位于下方 Assets。[选包和安装说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.2.2/docs/customizations/kylin-uos.md)
