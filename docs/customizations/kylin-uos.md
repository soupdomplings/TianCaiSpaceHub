# 银河麒麟与统信 UOS 桌面版

TC-029 · V1.1.1 · 2026-12-20。针对银河麒麟桌面 V10、统信桌面 UOS V20 的 amd64 与 arm64。只面向桌面，不为服务器版、龙芯 LoongArch 或其他发行版制包。[首批发布](../releases/v1.1.0.md) · [本批验证与交付](../releases/v1.1.1.md)

## 选择安装包

从系统设置查看系统名称和主版本。终端执行 `dpkg --print-architecture` 可看到架构。文件名末尾的系统、主版本和架构都应相符。Actions 下载的 ZIP 与 DEB 同名，仅扩展名不同，每份包含一个 DEB 和对应的 `.deb.sha256` 校验文件。Release 附件可直接下载匹配的 DEB 及校验文件，实际交付状态见本批记录。

| 系统 | 架构 | [V1.1.0 试用安装包](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v1.1.0) |
| --- | --- | --- |
| 银河麒麟桌面 V10 | amd64 | [TianCaiSpaceHub-1.1.0-Kylin-V10-amd64.deb](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-amd64.deb) · [校验文件](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-amd64.deb.sha256) |
| 银河麒麟桌面 V10 | arm64 | [TianCaiSpaceHub-1.1.0-Kylin-V10-arm64.deb](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-arm64.deb) · [校验文件](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-Kylin-V10-arm64.deb.sha256) |
| 统信桌面 UOS V20 | amd64 | [TianCaiSpaceHub-1.1.0-UOS-V20-amd64.deb](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-amd64.deb) · [校验文件](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-amd64.deb.sha256) |
| 统信桌面 UOS V20 | arm64 | [TianCaiSpaceHub-1.1.0-UOS-V20-arm64.deb](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-arm64.deb) · [校验文件](https://github.com/soupdomplings/TianCaiSpaceHub/releases/download/v1.1.0/TianCaiSpaceHub-1.1.0-UOS-V20-arm64.deb.sha256) |

安装时系统包管理器处理依赖。同一架构的两个 DEB 共用主程序，包内系统标识和安装前检查不同，包名统一为 `tiancaispacehub`。测试包不代表取得商店签名或适配认证。系统或单位可能要求使用正式签名的软件包，参见[统信的签名说明](https://faq.uniontech.com/desktop/app/133f)和[银河麒麟桌面 V10 常见问题](https://www.kylinos.cn/upload/1/kycms/20250617/1934877956515139584.pdf#page=19)。

## 首次使用

1. 在「模型与渠道」添加上游并保存模型，或从「天才小分队」登录自己的账户、选择分组导入。账户会话由桌面 Secret Service 钥匙环保存。若无法使用钥匙环，先检查当前图形会话和 `libsecret-tools`，再重新登录。
2. 从「ChatGPT / Codex → 客户端管理」安装或更新独立 CLI，也可下载或导入官方 ChatGPT DEB。Hub 不内置或重新分发 ChatGPT。[ChatGPT Linux 桌面预览](https://learn.chatgpt.com/docs/linux/linux-app)未列出麒麟、统信，架构匹配和依赖满足后仍需实机验证。国产桌面不提供增强启动、远控和历史修复。在「模型」选择并保存需要的模型，在「接入设置」初始化本机网关或恢复受管配置。重开使用同一配置的 Codex CLI 或编辑器。默认处理 `~/.codex` 下的用户配置。参见 [Codex 配置说明](https://developers.openai.com/zh-Hans/docs/config-file/config-basic)。
3. 使用 WorkBuddy 时，先从系统应用商店安装可用版本。在「WorkBuddy → 模型」添加渠道和模型并保存，重开客户端选择该自定义模型。沿用 [Hub 文件与备份规则](../workbuddy.md#配置文件)，默认 `~/.workbuddy/models.json`。商店版如另设目录，启动 Hub 前可通过 `WORKBUDDY_CONFIG_PATH` 指定实际模型文件。参见[官方模型设置](https://www.workbuddy.cn/docs/workbuddy/From-Beginner-to-Expert-Guide/Function-Description/Model)。
4. 在「请求日志」查看请求记录、详情和自动清理设置。基础设置提供外观、语言、动效、网络和本地配置目录。

## 检查更新

V1.1.1 起有两个入口：

- **检查、安装和更新客户端**：打开「ChatGPT / Codex → [客户端管理](client-management.md)」。点击「检查更新」查看 ChatGPT 桌面版和独立 Codex CLI，再按行选择「安装」或「更新」。DEB 依赖缺失时可点击「检查并修复」，确认列出的软件包后由系统授权补装。检查和预检不写入软件源，实际安装 ChatGPT 官方 DEB 时会配置 OpenAI 签名更新源。
- **检查 Hub 本身**：打开「帮助 → 版本与维护 → 检查更新」。读取本机发行版，核对系统和软件包架构，然后在 GitHub Latest 中查找同系统、主版本和架构的 DEB。找到新版后显示匹配文件名，点击「查看发布页」可自行下载和安装。若对应附件尚未上传，稍后再查。

V1.1.0 的国产桌面版没有上述入口，首次升级仍需手动选包。Hub 自身不自动检查、不后台下载或启动安装器。ChatGPT 在线安装或更新只点一次，下载、校验和 APT 预检后直接请求系统授权，完成后核对本机版本。单独修复依赖及导入本地包仍需确认。实现见 [Hub 更新](../../src/gui/update.rs)、[DEB 筛选](../../src/gui/update/deb.rs) 和[客户端管理](client-management.md)。

## 实现与兼容

[客户端清单](../../src/desktop/clients.rs)只列出 Codex 和 WorkBuddy，合并已有配置时保留其他客户端身份；[侧栏](../../src/gui/shell/rail.rs)和[设置](../../src/gui/preferences.rs)不展示本批范围外的入口。[后台服务](../../src/main.rs)不启动天工监控、IM 桥接、搭档、远程组网或 Dumpling 服务。Windows、macOS 原有平台分支保留。

新用户的 [Linux 配置](../../src/linux_desktop.rs)默认为 `$XDG_CONFIG_HOME/TianCaiSpaceHub/config.toml`，未指定绝对目录时使用 `~/.config/TianCaiSpaceHub/config.toml`。显式 `CODEXHUB_HOME` 优先；新位置不存在且有历史 `~/Library/Application Support/CodexHub/config.toml` 时沿用旧目录。前台、后台及请求日志使用一致的默认目录。小分队凭据通过 [secret-tool](../../src/nvwa/secrets/linux.rs) 的标准输入写入系统钥匙环，依据配置位置隔离，不回退到明文文件。

[独立工作流](../../.github/workflows/test-linux-deb.yml)仅手动在分支执行。原有 Windows、macOS 和历史 Linux 构建流程各自独立。每架构编译一次，在兼容环境中运行定向检查，[生成 DEB](../../scripts/package-linux-deb.sh) 后检查[载荷、架构和运行库依赖](../../scripts/verify-linux-deb.py)。原生构建、桌面登录、厂商商店客户端、首次安装和覆盖升级分开验收。

ARM64 Linux 的 C 字符类型与 x86_64 不同。内置 [wxDragon 绑定](../../vendor/wxdragon/rust/wxdragon/src/ipc.rs)的 IPC 回调、数据对象和控件文本缓冲区使用目标平台的 C 字符类型，沿用系统 ABI。

回退前先在客户端页恢复不再使用的接入，退出 Hub 并备份配置目录、原客户端配置及数据。首批没有同渠道旧 DEB，可移除软件包并按需恢复客户端备份；已有验证版本后再选同系统同架构旧包回装。卸载 DEB 不会替用户退出账户、还原原生客户端配置或清理用户文件。
