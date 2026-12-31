# TianCaiSpaceHub v1.2.0

## ChatGPT / Codex 预测消息

本机对话回复完成后，输入框可以建议下一条消息。按 **Tab** 填入草稿，编辑后自行发送。打字时建议隐藏，清空草稿可恢复。切回同一会话和回合时，客户端可以复用缓存中的原句，命中后无需再次请求模型。

在「ChatGPT / Codex → 接入设置 → 模型与请求」开启「显示预测消息」，完全退出客户端，再通过 Hub 增强启动。确认客户端「常规 → 编辑器」中的预测开关已打开。默认跟随主对话，也可以指定预测模型、渠道和推理强度。

**Hub 预测默认关闭。** 开启后，所选渠道会收到当前有效会话上下文，可能包含早期消息、工具结果和附件信息，并可能额外计费。[使用说明与数据范围](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.2.0/docs/customizations/codex-predictions.md)

## 增强启动和桌面操作

- 增强启动后自动复检，也可以点击「重新检测」。详情区分已确认、仅识别和异常状态，改善新版客户端的历史会话恢复、分页重试及浏览器识别。
- 重新整理接入设置、模型列表、远程连接及工具页面。优化模型编辑时的草稿保留、同名厂商提示、开关显示和按钮反馈。

## 小分队与下载更新

- 天才小分队优先显示余额和密钥列表，再补齐统计。组织工作台短时复用相同的分页结果，点「刷新」可取最新数据。
- Hub 更新中断后可直接重试；客户端管理重新下载同一安装包时，符合条件的下载可从断点继续。

## 下载安装

| 系统 | 下载 v1.2.0 |
| --- | --- |
| Windows x64 | [MSI 安装版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-v1.2.0-windows-x64.msi) · [ZIP 便携版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-v1.2.0-windows-x64.zip) |
| macOS（Apple 芯片与 Intel） | [通用 DMG](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-v1.2.0-macos-universal.dmg) |
| 银河麒麟桌面 V10（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-1.2.0-Kylin-V10-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-1.2.0-Kylin-V10-arm64.deb) |
| 统信桌面 UOS V20（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-1.2.0-UOS-V20-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.2.0/TianCaiSpaceHub-1.2.0-UOS-V20-arm64.deb) |

Windows 和 macOS 可在 Hub「帮助 → 版本与维护 → 检查更新」获取新版。升级后请完全退出 ChatGPT / Codex，再从 Hub 增强启动以加载新功能。

银河麒麟 V10 和统信 UOS V20 请选择对应系统及架构的 DEB。可使用 `dpkg --print-architecture` 核对架构，校验文件位于下方 Assets。[选包和安装说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.2.0/docs/customizations/kylin-uos.md)
