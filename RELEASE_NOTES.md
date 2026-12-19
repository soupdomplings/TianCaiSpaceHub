# TianCaiSpaceHub v1.1.0

## 本次更新

- **ChatGPT / Codex 模型接入**：保存远端模型时同步补齐来源渠道，修复已选模型仍报 422 的问题。之前遇到这个问题的用户可从目标渠道重新获取并保存模型列表。
- **长对话**：适用的 Responses 请求达到 80 MB 时，Hub 会在转发前尝试压缩较早的历史，保留最新输入。可在「ChatGPT / Codex → 接入设置」关闭。
- **请求日志**：修复双击无法打开详情的问题。默认超过 1 GB 时自动清理较早的已结束请求，可调整上限或关闭清理。
- **后台更新**：Windows 和 macOS 可在主窗口查看下载进度、取消下载。校验通过后再由你选择安装或打开 DMG。
- **界面精简**：移除内部测试版的 AI 协作工作台。原客户端会话、已有项目数据和成果文件保留。

## 下载安装

| 系统 | 下载 |
| --- | --- |
| Windows x64 | [MSI 安装版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-v1.1.0-windows-x64.msi) · [ZIP 便携版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-v1.1.0-windows-x64.zip) |
| macOS（Apple 芯片和 Intel） | [DMG 通用版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-v1.1.0-macos-universal.dmg) |
| 银河麒麟桌面 V10（试用） | [amd64 DEB](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-amd64.deb) · [arm64 DEB](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-arm64.deb) |
| 统信桌面 UOS V20（试用） | [amd64 DEB](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-amd64.deb) · [arm64 DEB](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-arm64.deb) |

Windows 和 macOS 旧版用户可在「帮助 → 版本与维护 → 检查更新」获取新版。

国产桌面试用版首批提供 AI Gateway、天才小分队、请求日志、基础设置及 Codex 和 WorkBuddy 的模型配置。Codex 面向共用本地配置的 CLI 和编辑器，不含 ChatGPT 桌面客户端或增强启动。请用 `dpkg --print-architecture` 核对架构，选择对应系统的 DEB 手动安装。下方 Assets 提供同名 `.sha256` 校验文件。不提供龙芯和服务器版，实机兼容性待验证。[选包及使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/main/docs/customizations/kylin-uos.md)
