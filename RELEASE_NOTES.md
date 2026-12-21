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

Windows 和 macOS 用户可通过「帮助 → 版本与维护 → 检查更新」获取已发布的新版 Hub。Windows x64 选择 MSI 或便携 ZIP，Mac 选择通用 DMG。

银河麒麟桌面 V10 和统信桌面 UOS V20 首次从 1.1.0 升级需在发布页手动选择匹配系统和架构的试用 DEB。请用 `dpkg --print-architecture` 核对 amd64 或 arm64。[选包及使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/main/docs/customizations/kylin-uos.md)

Hub 下载和预检时可以取消。若商店需要登录或接受协议，请在商店完成；macOS 无法直接替换时会在 Finder 选中应用。麒麟和 UOS 即使通过依赖检查，仍需验证运行兼容性。[检查范围与结果说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/main/docs/customizations/client-management.md)
