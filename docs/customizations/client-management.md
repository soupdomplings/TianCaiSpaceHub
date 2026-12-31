# ChatGPT / Codex 客户端管理

TC-030 · [V1.1.1 正式版](../releases/v1.1.1.md) · [V1.1.2 本地测试批次](../releases/v1.1.2.md)新增 Windows 桌面版回退，整合至 [V1.1.5](../releases/v1.1.5.md)。

## 怎么检查

打开「ChatGPT / Codex → 客户端管理」。首次进入在后台读取当前电脑的信息。右上角的「检查更新」会重新读取本机版本，分别与桌面版和独立 CLI 的官方版本比较。结果直接显示在对应行，可切换页面等待。上次检查时间表示本轮查询结束，不表示全部成功。重新打开 Hub 后从本机信息开始。

启动 Hub、使用「增强启动」或反复切换页签不会自动查询客户端新版。Hub 自身检查、商店自动更新和第三方客户端自身更新彼此独立。

- **ChatGPT 桌面版**包含原 Codex 桌面应用。只发现 ChatGPT Classic 时会提示旧版，不拿它与新版比较。
- **Codex CLI**指独立安装的命令行工具。桌面应用内置的 Codex、只有配置目录或已配置模型，都不能证明独立 CLI 已安装。找到了命令但没有可靠版本时显示「版本未知」。
- **桌面版依赖**只在银河麒麟桌面 V10、统信 UOS V20 的 amd64 或 arm64 出现。未安装 ChatGPT 时，点击「检查更新」也能核对依赖。

## 安装和更新

「检查更新」只读本机状态和官方清单。Hub 自身更新仍在[帮助 → 版本与维护](desktop-and-packaging.md#hub-正式版更新)。在客户端行内点一次「安装」或「更新」即开始，Hub 不再弹窗要求再点一次。在线包仍有下载、预检和身份校验；下载与预检时可以取消。导入本地包及单独修复依赖会列出实际变更供确认，系统授权和商店许可由系统处理。

| 平台 | 在线操作 | 「导入本地安装包…」 |
| --- | --- | --- |
| Windows x64 / ARM64 | 直接打开 [Microsoft Store 商品页](https://apps.microsoft.com/detail/9plm9xgg6vks)，通过当前系统可用的商店命令尝试安装或更新指定应用。需要登录、接受条款或命令不可用时在商店完成 | `.msix`、`.msixbundle`。核对有效签名、OpenAI 发布者、包名、架构和版本，再通过 Windows 为当前用户安装并复查 |
| macOS Apple 芯片 / Intel | 下载、挂载并验证官方完整 DMG。可直接写入时自动安装或原位替换；遇到应用仍在运行或目录权限不足时在 Finder 完成 | `.dmg`。只读挂载，核对开发团队、应用标识、签名、处理器和版本；不接受只有引导程序的镜像 |
| 银河麒麟 V10 / 统信 UOS V20 | 下载对应架构的 ChatGPT DEB，经 APT 预检并展示变更，系统授权后直接安装或更新 | `.deb`。核对大小、摘要、包名、维护者、架构和版本。首次离线可识别 `26.1215.41732`，其他包须匹配系统缓存的官方索引或在线清单 |
| 独立 Codex CLI | 新装选用 [OpenAI 完整发行包](https://github.com/openai/codex/releases/latest)；升级沿用独立包、全局 npm 或 Homebrew cask | `codex-package-<target>.tar.gz`。首次离线可识别 [0.179.0](https://github.com/openai/codex/releases/tag/rust-v0.179.0)，其他版本须匹配本次运行已检查的摘要或在线稳定版，不覆盖 npm 或 Homebrew |

Hub 直接查询与下载使用出站网络设置，Store、npm、Homebrew 和 APT 使用各自的网络配置。下载显示字节进度，大小已知时显示百分比。DEB、CLI 包的 SHA-256 必须与可信清单一致，不接受随包提供的自制校验值。交给系统或包管理器执行后，Hub 不再提供取消安装的按钮。

## 下载中断后重试

从 V1.1.6 起，Hub 直接下载的安装包在网络中断后可保留已下载部分。再次点击同一版本的「安装」「更新」，或在 Windows 重新选择同一版本「下载并回退」，无需设置。支持续传时原行显示「正在续传」和合计进度。主动取消正在进行的下载会丢弃当前片段。下载源不支持续传或不能确认是同一文件时从头下载。

Windows 历史 MSIX、独立 Codex CLI 发行包和现有 ChatGPT DEB 都核对整包 SHA-256。macOS ChatGPT 使用内容可能替换的固定 DMG 地址，须有可用的强 ETag，并通过 `If-Range` 和响应 ETag 确认相同文件，完整下载后仍核对应用签名。商店、npm、Homebrew、APT 和外部浏览器自行管理下载。本地导入只核验临时副本。[断点保留规则](desktop-and-packaging.md#hub-正式版更新) · [本批验证](../releases/v1.1.6.md)

## Windows 桌面版回退

从 V1.1.2 起，在「客户端管理」点 **ChatGPT 桌面版的蓝色版本号**（窄窗口为「回退」）。先退出 ChatGPT，选中一个旧版本，再点「下载并回退」。列表默认选中最接近当前版本的较低版本。下载进度在原行显示，交给系统前可以取消。未安装、只有 Classic 或本机版本无法确认时，不显示回退入口。正在执行的商店命令需先结束。

- 历史版本按需读取微软 [WinGet 社区清单目录](https://github.com/microsoft/winget-pkgs/tree/master/manifests/o/OpenAI/ChatGPT)，按 Windows 四段式包版本号排序。目录是候选列表，不能保证每个旧包一直可下载。仅选中后读取该版 [安装清单示例](https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/o/OpenAI/ChatGPT/26.1215.2850.0/OpenAI.ChatGPT.installer.yaml)。GitHub 提供索引，完整 MSIX 来自 OpenAI；不从 Codex CLI 的 GitHub Release、第三方封装或 Hub 自身发行包获取桌面版。
- 按已注册的 x64 或 ARM64 应用选择唯一的安装项。核对下载地址、SHA-256、有效签名、发布者、包家族 `OpenAI.Codex_2p2nqsd0c76g0`、架构和所选版本。当前用户的注册版本或架构在下载期间变动时停止。仅回退流程使用 Windows [MSIX 原位降级](https://learn.microsoft.com/en-us/windows/msix/desktop/managing-your-msix-deployment-enterprise#downgrades)，不先卸载、不强制关闭客户端。普通导入同版或旧版仍会拒绝。
- 完成后只在实际注册版本与目标完全相同时显示「已回退」。回退不还原对话、配置或其他客户端数据，也不会关闭 Microsoft Store 自动更新。要恢复新版，重新「检查更新 → 更新」。独立 CLI、macOS 和国产桌面不走此流程。

## 更新时的状态

- 打开商店、选中镜像中的应用或收到命令成功结果都不等于更新完成。能读取进度时在原行显示；商店没有可用进度时，保留原版本、「可更新至…」及「更新」按钮。商店命令执行期间再点该按钮只重新打开商品页。
- 从商店或 Finder 返回 Hub、重新进入此页时，后台只复查待确认的本机桌面版。商店命令成功后也复查一次。查到旧版、未检测到或读取失败时不提前报成功。检测到目标或更高版本后更新版本号，显示「已更新」并移除按钮。也可随时手动检查。初次安装以检测到应用为准。
- [Windows 商店任务](../../src/gui/client_management/desktop/store.rs)只用 Microsoft 应用包的执行别名，优先 [Store CLI](https://blogs.windows.com/windowsdeveloper/2026/02/11/enhanced-developer-tools-on-the-microsoft-store/)，无法启动时尝试 [WinGet 指定 msstore 来源](https://learn.microsoft.com/en-us/windows/package-manager/winget/upgrade)。只请求 ChatGPT，Hub 不代用户接受协议。WinGet 输出可能包含目录刷新进度，不用于显示应用百分比。
- [macOS 安装](../../src/gui/client_management/desktop/macos.rs)先校验签名、应用标识和架构。首次安装写入 /Applications，更新选用唯一的原位置。复制到同一卷、核验副本和原应用、确认位置和版本仍一致后原子替换；不覆盖同名无关应用、符号链接或多处安装。无法直接替换时交给 Finder，用户自行退出旧版、拖入应用并推出镜像。
- 本地执行的安装和更新在完成后复查对应版本。校验失败或目标已变时保留之前的可操作状态，并给出原因。独立 CLI 操作不触发桌面版扫描。

## 版本从哪里来

| 项目 | 本机判断 | 手动检查 |
| --- | --- | --- |
| Windows 桌面版 | 当前用户注册的 Microsoft Store 包，核对包家族 | [OpenAI 商店清单](https://persistent.oaistatic.com/codex-app-prod/windows-store-update.json)的包版本 `buildVersion`；能否安装以商店为准 |
| macOS 桌面版 | 系统和用户「应用程序」目录中的应用标识和短版本号 | 按架构核对 [Apple 芯片](https://persistent.oaistatic.com/codex-app-prod/appcast.xml)或 [Intel](https://persistent.oaistatic.com/codex-app-prod/appcast-x64.xml) 发布清单 |
| 国产桌面版 | 用 dpkg 核对 chatgpt 包的安装状态、维护者和架构 | 读取 OpenAI 稳定源的 [amd64](https://persistent.oaistatic.com/codex-app-prod/linux/deb/dists/stable/main/binary-amd64/Packages) 或 [arm64](https://persistent.oaistatic.com/codex-app-prod/linux/deb/dists/stable/main/binary-arm64/Packages) 索引，按 Debian 规则比较；安装前模拟变更，禁止移除、降级和未预览的核心库变更 |
| Codex CLI | 按 PATH 和常用目录查找，识别官方独立安装、Homebrew、npm 的版本元数据 | [OpenAI 发布的 npm 稳定版](https://registry.npmjs.org/@openai%2fcodex/latest)、Homebrew 官方 cask 或 OpenAI GitHub 完整包；只按当前来源更新 |

CLI 以首先找到的独立命令为准，检测时不执行 PATH 中的脚本。无法核实安装来源、版本或原包管理器时停止覆盖。npm 限定可核验的全局目录和 Node/npm，使用官方 registry 安装指定稳定版；Homebrew 限定已有的 codex cask。两者均按当前用户权限运行。

独立包默认放在 `~/.codex/packages/standalone/releases`，版本通过 `current` 选择。Windows 在 `%LOCALAPPDATA%\Programs\OpenAI\Codex\bin` 使用目录连接，macOS 和 Linux 在 `~/.local/bin` 中链接对应命令。尊重 `CODEX_HOME` 和 `CODEX_INSTALL_DIR`。如终端找不到命令，按安装反馈将命令目录加入用户 PATH。Hub 不改 shell 配置，不覆盖未受管的命令。切换失败尝试恢复原入口，旧版本目录保留。

## Linux 依赖

首次读取已安装版，手动检查优先使用官方当前包，联网失败时仍可检查已安装版。结果标明目标版本。按包声明的 Depends、Pre-Depends（含最低版本、备选包）运行 APT 模拟，区分已满足、需补装或升级、无法满足和无法核实。点击「检查并修复」后会再次核对同一依赖清单，列出精确的软件包和版本，用户确认后才通过 pkexec 请求系统授权。老 APT 不支持 `satisfy` 时尝试系统的 `dpkg-checkbuilddeps`。阻止移除、降级和升级既有非目标软件包。预检不修改软件源；实际安装 ChatGPT 官方 DEB 会配置 OpenAI 签名更新源。补装依赖可能仍需连接系统软件源。

依赖已满足只说明软件包检查通过。麒麟和 UOS 未列入 [OpenAI 官方 Linux 桌面支持列表](https://learn.chatgpt.com/docs/linux/linux-app)，仍需验证实际启动、登录及使用。详见[国产桌面适配](kylin-uos.md)。

## 维护与回退

入口：[页签](../../src/gui/client_header.rs)、[客户端控制器](../../src/gui/clients.rs)、[页面](../../src/gui/client_management/view.rs)。检查：[公共逻辑](../../src/gui/client_management.rs)、[Windows / macOS](../../src/gui/client_management/desktop.rs)、[DEB](../../src/gui/client_management/linux.rs)、[CLI](../../src/gui/client_management/cli.rs)。

[准备及确认](../../src/gui/client_management/job.rs) · [下载和清理](../../src/gui/client_management/transfer.rs) · [历史版本选择](../../src/gui/client_management/view/history.rs) · [WinGet 清单筛选](../../src/gui/client_management/desktop/history.rs) · [Windows 安装](../../src/gui/client_management/desktop/windows.rs) · [独立包校验](../../src/gui/client_management/cli/archive.rs) · [版本切换](../../src/gui/client_management/cli/activate.rs) · [npm / Homebrew](../../src/gui/client_management/cli/managers.rs)。无 Hub 配置字段和数据迁移。退回旧 Hub 不会卸载已安装的客户端、还原系统依赖或修改接入配置。
