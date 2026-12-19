# TianCaiSpaceHub v1.1.0

## 本次更新

- **ChatGPT / Codex 模型接入**：保存远端模型时同步补齐来源渠道，修复已选模型仍报 422 的问题。之前遇到这个问题的用户可从目标渠道重新获取并保存模型列表。
- **长对话**：适用的 Responses 请求达到 80 MB 时，Hub 会在转发前尝试压缩较早的历史，保留最新输入。可在「ChatGPT / Codex → 接入设置」关闭。
- **请求日志**：修复双击无法打开详情的问题。默认超过 1 GB 时自动清理较早的已结束请求，可调整上限或关闭清理。
- **后台更新**：Windows 和 macOS 可在主窗口查看下载进度、取消下载。校验通过后再由你选择安装或打开 DMG。
- **界面精简**：移除内部测试版的 AI 协作工作台。原客户端会话、已有项目数据和成果文件保留。

## 下载安装

| 系统 | 在下方 Assets 中选择 |
| --- | --- |
| Windows x64 | `-windows-x64.msi` 安装版，或 `-windows-x64.zip` 便携版 |
| macOS（Apple 芯片和 Intel） | `-macos-universal.dmg` 通用版 |
| 银河麒麟桌面 V10（试用） | `-Kylin-V10-amd64.deb` 或 `-Kylin-V10-arm64.deb` |
| 统信桌面 UOS V20（试用） | `-UOS-V20-amd64.deb` 或 `-UOS-V20-arm64.deb` |

国产桌面版首批提供 AI Gateway、天才小分队、请求日志、基础设置及 Codex 和 WorkBuddy 的模型配置。Codex 面向共用本地配置的 CLI 和编辑器，不含 ChatGPT 桌面客户端或增强启动。用 `dpkg --print-architecture` 核对架构；不提供龙芯和服务器版。DEB 通过独立构建核验后附加到本页，实机兼容性待验证。[选包及使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.0/docs/customizations/kylin-uos.md)
