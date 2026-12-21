# TianCaiSpaceHub v1.1.1

## 本次更新

- **Fast 和 Ultra**：修复部分新版 Windows 客户端中 Fast 选项消失、切回模型后没有沿用已选速度，以及 Ultra 思考档位缺失的问题。请完全退出 ChatGPT / Codex，再从 Hub「增强启动」。显示范围取决于接入设置、模型和渠道支持。
- **上下文与思考强度**：「ChatGPT / Codex → 接入设置」可多选思考强度，默认全选，在 ChatGPT 里即可切换模型支持的档位。DeepSeek 等第三方模型使用设置中的上下文大小，修复未识别型号被限制在约 31K 且无法选档的问题。保存后请完全退出并重新打开客户端。可用档位和实际容量以模型及渠道为准。
- **客户端管理**：在「ChatGPT / Codex → 客户端管理」点一次「安装」或「更新」即可开始，也可导入官方本地包。Windows 直接打开 Microsoft Store 并尝试发起更新，macOS 验签后优先直接安装，麒麟/UOS 通过 APT 预检后请求系统授权；独立 Codex CLI 按原渠道更新。
- **进度与结果**：下载进度显示在对应行。商店没有返回进度时仍显示可更新的版本和「更新」按钮，返回后自动复查本机版本，确认成功才显示「已更新」。
- **桌面版依赖**：银河麒麟 V10、统信 UOS V20 用户可以核对 ChatGPT 官方 DEB 的依赖，并在列出确切软件包后通过系统授权修复。不会移除软件、降级或隐式升级核心库。
- **Hub 版本检查**：国产桌面用户可从「帮助 → 版本与维护」检查 Hub 更新。匹配到新版 DEB 后可以查看包名并前往发布页。

**升级前请注意**：「检查与修复」保留启动、项目归类、模型设置、插件缓存、浏览器连接、辅助功能资源和 MCP 路径七项。本版不提供客户端安装文件的深度修复和还原。已有安装文件备份会保留，普通配置仍可恢复。

## 下载安装

| 系统 | 下载 v1.1.1 |
| --- | --- |
| Windows x64 | [MSI 安装版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-v1.1.1-windows-x64.msi) · [ZIP 便携版](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-v1.1.1-windows-x64.zip) |
| macOS（Apple 芯片与 Intel） | [通用 DMG](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-v1.1.1-macos-universal.dmg) |
| 银河麒麟桌面 V10（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-1.1.1-Kylin-V10-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-1.1.1-Kylin-V10-arm64.deb) |
| 统信桌面 UOS V20（试用） | [amd64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-1.1.1-UOS-V20-amd64.deb) · [arm64](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.1/TianCaiSpaceHub-1.1.1-UOS-V20-arm64.deb) |

Windows 和 macOS 用户也可在 Hub「帮助 → 版本与维护 → 检查更新」获取新版。升级后请完全退出 ChatGPT / Codex，再从 Hub「增强启动」。

麒麟和统信从 1.1.0 升级需手动下载对应 DEB。请用 `dpkg --print-architecture` 核对架构；校验文件在下方 Assets 中。仅支持上述桌面系统和架构。DEB 通过构建与依赖检查，实际运行兼容性仍需在目标系统验证。[选包及使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/main/docs/customizations/kylin-uos.md)

更新 ChatGPT 或 Codex CLI 时，下载和预检阶段可以取消。商店需要登录或接受协议时，请在商店完成；macOS 无法直接替换时，会在 Finder 中选中应用。[客户端管理说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/main/docs/customizations/client-management.md)
