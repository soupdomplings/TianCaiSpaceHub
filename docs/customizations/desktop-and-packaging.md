# 天才空间品牌、桌面行为与交付

[V1.2.2 交付记录](../releases/v1.2.2.md)沿用 Windows x64、macOS 通用版的标签构建和麒麟 V10、统信 UOS V20 试用包的分支构建。版本为 `1.2.2`，标签为 `v1.2.2`。发布说明和应用内摘要同时列出本次改动及 V1.2.0 的功能回顾。两个同版 Windows 本地包按原名称与哈希单独记录。

[V1.2.0 交付记录](../releases/v1.2.0.md)：Cargo、桌面版本和更新清单统一使用 `1.2.0`，Git 标签 `v1.2.0`。Windows x64 与 macOS 通用版由标签触发构建，麒麟 V10 / 统信 UOS V20 试用包沿用同一源码的手动 Actions。保留旧测试包身份。

[V1.1.11 · R08](../releases/v1.1.11.md) 核对跨平台源码和示例后，移除[桌面入口](../../src/gui.rs)里已无调用的标签页图标工厂、[位图助手](../../src/gui/widgets.rs)中仅供它使用的装配与缓存，以及[厂商控件](../../src/gui/provider.rs)的两个闲置赋值函数。保留品牌资源、侧栏、托盘、通用绘图和 `strip_nul`。无配置或资源迁移，可随界面回退。仅核对 Windows 构建与离屏界面，其他平台未构建。

V1.1.4 的[主站双入口解析](tiancai-squad-account.md#主站双入口解析v114)覆盖 Windows 与 macOS 的公共 HTTP 客户端。Windows 的 WebView2 私密视图通过 [wxDragon Rust 接口](../../vendor/wxdragon/rust/wxdragon/src/widgets/webview.rs)传入单个域名和 IPv4 地址。[原生实现](../../vendor/wxdragon/rust/wxdragon-sys/cpp/src/webview.cpp)仅为 Edge 后端在创建环境前设置主站 443 映射，保留已有参数，按入口区分 WebView2 环境目录，继续启用 InPrivate。未指定地址时使用原环境，不更改进程级变量。构建沿用 wxWidgets 取得的 WebView2 SDK，[CMake](../../vendor/wxdragon/rust/wxdragon-sys/cpp/CMakeLists.txt)仅为该源文件添加头文件路径。运行时仍以实际 WebView2 支持为准，见 [Microsoft 的环境参数说明](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2environmentoptions#additionalbrowserarguments)和 [Chromium 的主机与端口匹配](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/net/base/host_mapping_rules.cc)。[本地测试与验收范围](../releases/v1.1.4.md)。

[V1.1.1 发布构建](../releases/v1.1.1.md#正式发布)与 Windows 105047 测试包统一采用 `desktop-runtime-only`，包含桌面图形界面与[七项常规检查和修复](codex-repair-center.md#v111--独立界面资源与发布构建)。Windows 与 macOS 走版本标签，国产桌面试用 DEB 走同一提交的独立构建。

[V1.1.0 正式发布](../releases/v1.1.0.md)沿用 Windows x64 与 macOS Universal 的标签构建和更新清单。麒麟 V10 与统信 UOS V20 使用同一版本的手动工作流，四种 DEB 在核验通过后按试用包附加，不进入 Windows 或 macOS 的自动更新清单。

V1.0.89 增加[银河麒麟 V10、统信 UOS V20 桌面试用](kylin-uos.md)。[独立手动工作流](../../.github/workflows/test-linux-deb.yml)按架构构建、按系统分发。下载压缩包、DEB 和独立校验文件都带 `-Kylin-V10-amd64`、`-Kylin-V10-arm64`、`-UOS-V20-amd64` 或 `-UOS-V20-arm64`，不包含龙芯。构建和实机状态见[本批记录](../releases/v1.0.89.md)。

## Hub 正式版更新

V1.1.1 起，银河麒麟桌面 V10、统信 UOS V20 可在「帮助 → 版本与维护」手动检查 Hub 更新。按发行版、系统主版本和架构匹配最新正式 Release 的实际 DEB 附件，只提供发布页入口。详见[国产桌面检查更新](kylin-uos.md#检查更新)。ChatGPT 和 Codex CLI 的检查、安装和升级见[客户端管理](client-management.md)。

Windows x64 和 macOS 的 Hub 每次启动后在后台自动检查一次更新，也可在「帮助 → 版本与维护 → 检查更新」立即检查。V1.0.69 起取消运行期间每 6 小时的定时检查。只查询 [GitHub Latest Release](https://github.com/soupdomplings/TianCaiSpaceHub/releases/latest) 的平台清单。相同或更旧的版本不提示安装，后台无更新或查询失败保持安静。手动操作显示版本或失败原因。窗口隐藏、最小化或不在前台时，新版提示等回到 Hub 再显示，一次运行内同版本自动提示一次。

提示列出当前版本、新版和最多四条更新说明。点「稍后」或关闭可继续工作。V1.0.87 起点「后台下载」，主窗口底部显示进度，仍可切换页面、继续工作或收起到托盘。点「取消」立即收起进度栏，丢弃当前下载，无需等待服务器响应。

V1.1.6 起，网络中断时底栏显示已保留的大小（如果有），点「重试」直接下载同一安装包。服务器确认断点后，从已下载的进度显示「正在续传更新」。中断后点「关闭」只收起提示；日后重新检查更新、重启后再次选择同一包也能使用有效断点。手动重新检查可切到更新的版本。旧版已删除的片段无法恢复。下载时连续 45 秒读不到数据才按读取超时处理，不再限制整包必须在 45 秒内下完。

下载和校验通过后，底栏显示「更新已就绪」，此时仍可取消。Windows 点「退出并安装」后，Hub 按正常流程退出自身后台，再由系统打开有界面的 MSI 安装器。请在操作前保存工作，退出会暂时断开远程连接。安装结果以系统安装器为准，成功页只有点「打开」才启动新版。macOS 点「打开 DMG」后自行退出旧 Hub，拖动新版到「应用程序」覆盖。

更新器只接受本仓库同一正式标签下对应平台的 MSI 或 Universal DMG，要求清单的字节数和 SHA-256 都匹配。续传会把旧片段和新内容合并计算一次整包摘要。校验失败丢弃文件，保留当前 Hub。系统的安装、签名和权限策略仍适用。Windows 和 macOS 工作流都核对发布标签与 Cargo 版本一致。等两端的包及各自清单都齐全后再设为 Latest；测试 Release 应标记为 Pre-release。现有未带更新入口的版本需先手动覆盖安装一次。

[下载逻辑](../../src/gui/download.rs)和[断点缓存](../../src/gui/download/cache.rs)与[客户端管理](client-management.md#下载中断后重试)共用。Hub 应用数据目录的 `download-cache/` 只将网络失败且可复用的前缀保存为 `.part`。按原始下载地址、包类型、清单大小与摘要区分，不保存重定向签名链接。重试使用 `Range`，只拼接起点、终点、总长、编码及响应长度均匹配的 206；返回完整 200 时直接重写。416 或错误分段最多回退一次完整请求。后续开始下载时检查断点，过期 7 天或超出 4 GiB 预算的旧片段会被清理。缓存不可安全使用时可退回普通临时下载。切回旧版不读取断点。[本批验证](../releases/v1.1.6.md)

实现：[更新检查和安装](../../src/gui/update.rs)、[可取消的下载及校验](../../src/gui/update/transfer.rs)、[帮助入口](../../src/gui/preferences.rs)、[主窗口生命周期](../../src/gui.rs)、[Windows 发布](../../.github/workflows/release-windows.yml) 和 [macOS 发布](../../.github/workflows/release-macos.yml)。主窗口复用一个进度计时器，取消时立即分离当前任务，后台中断等待中的请求或数据读取。迟到结果不能触发安装或覆盖下一次下载。真正退出会取消未安装的更新。沿用 Hub 出站代理和脱敏检查日志，更新器无配置迁移；切回旧版应用即恢复原行为。[V1.0.87 验证与交付](../releases/v1.0.87.md)

V1.0.69 已移除周期检查计时器，主窗口启动入口调用一次后台检查。Windows GUI 测试目标离线编译及更新器 12 项定向检查通过，release 和 MSI 核验通过，启动后的实际提示由用户验收。[本批包身份与验收](../releases/v1.0.69.md)

Windows GUI 测试构建的 12 项定向检查和 Windows 工作流版本匹配检查通过。V1.0.67 构建时的 Latest 是 V1.0.61，因此当时检查应显示「没有可用更新」。可用 [V1.0.67 Windows 测试包](../releases/v1.0.67.md) 验收 [V1.0.68 正式版](../releases/v1.0.68.md) 的提示、下载及安装。macOS 原生安装同样由用户验收。

以下为 V1.0.67 至 V1.0.68 的历史验收步骤：

1. 在 V1.0.67 测试版打开「帮助 → 版本与维护 → 检查更新」，核对更新提示显示 V1.0.68。重新打开 Hub 也可以检查前台自动提示。
2. Windows 点「下载并安装」，等安装器完成后打开 Hub，核对版本及原有设置。macOS 点「下载并打开 DMG」，核对打开的 DMG 版本，退出旧 Hub 后替换并重开。

## V1.0.60 Windows 开机启动

V1.1.10（M02）在「启动与集成」为开机启动单列开关、状态和就地说明，独立于[网页导入](../hub-external-import.md#协议关联升级与回退)。未改变登录启动命令或默认值。

在 Hub「设置 → 启动与集成」勾选「开机启动 Hub」，当前 Windows 账户下次登录时会打开桌面主界面。初次安装默认关闭。开关立即写入并重新读取当前用户的 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\TianCaiSpaceHub`。命令使用带双引号的完整程序路径和 `gui` 参数，可识别路径中的中文与空格。Hub 直接从 Windows 读取状态，设置文件无需迁移。[Microsoft 登录启动项说明](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys)

按原路径升级后开关沿用原状态。移动程序后，设置页提示启动项仍指向旧位置，勾选可更新路径。用户在 Windows 启动应用中禁用 Hub 后，回到 Hub 会看到系统停用提示。可在 Windows「设置 → 应用 → 启动」重新开启。读取或写入失败时，界面显示具体原因。[注册及范围核对](../../src/windows_startup.rs) · [设置控件](../../src/gui/preferences/startup.rs)

取消勾选可撤销此用户的选项。正式卸载时，MSI 在移除 EXE 前清理卸载账户中指向该 EXE 的同名项。升级跳过这一步。其他 Windows 账户管理各自的登录启动项。测试在临时注册表子键模拟默认状态、路径变更、系统停用及卸载归属。Windows 实际注销登录和安装卸载由用户验收。

## V1.0.59 Windows 升级时关闭 Hub

2026-11-20（北京时间），用户反馈安装器的“关闭应用程序，然后尝试将其重新启动”始终不能关闭 Hub。该文字来自 WiX 默认的 `MsiRMFilesInUse`，本身不能证明出现了重启循环；原包未设置退出超时兜底或禁止重启属性。Hub 的 GUI 和通过同一 EXE 启动的无窗口 `daemon` 都会占用安装文件，单纯隐藏主窗口不能释放占用。

当前 Windows MSI 使用 `MSIRMSHUTDOWN=1`：Restart Manager 先发正常退出通知，超时后可以结束仍不响应的文件占用进程；`MSIDISABLERMRESTART=1` 禁止安装后由 Restart Manager 自动重开。作用范围由 Windows 按实际安装文件占用判断，不新增按同名进程扫描／批量 taskkill。保留 Hub 已有的系统结束会话处理：允许 query，确认结束时设置 closing、停止自有后台；普通 × 仍隐藏到托盘。

文件占用页明确写“关闭应用程序并继续安装”，默认选中关闭，保留“暂不关闭”和取消；暂不关闭时仍可能需要重启电脑。开始页提醒先保存尚未保存的编辑；安装成功页的“完成”只结束安装，只有主动点击“打开 TianCaiSpaceHub”才打开新版。Restart Manager 不可用、被系统策略禁用、权限不足或跨 Windows 登录会话时仍由系统报告未释放占用，不能把静态检查当作所有现场条件已验证。

关键入口：[WXS](../../packaging/windows/TianCaiSpaceHub.wxs)、[中文文案](../../packaging/windows/installer.zh-CN.wxl)、[MSI 表核验](../../scripts/verify-windows-msi.ps1)、[GUI 结束会话](../../src/gui.rs)、[自有后台退出](../../src/gui/daemon.rs)。复用 WiX 标准文件占用窗口，通过 `-loc` 覆盖文案；本地脚本和正式 Windows Actions 共用该 WXS、本地化文件与核验脚本。本批实际 MSI 的关闭属性、中文选项、进程列表绑定、默认选择及按钮事件检查已通过；既有升级、版本及五项载荷检查同样通过，真实升级仍待用户验收。

本次不改用户配置、配对或客户端状态。回退安装器源码会恢复旧的关闭与重启策略；若用旧包安装，先从托盘“退出”旧 Hub。官方语义参考：[MSIRMSHUTDOWN](https://learn.microsoft.com/en-us/windows/win32/msi/msirmshutdown)、[MSIDISABLERMRESTART](https://learn.microsoft.com/en-us/windows/win32/msi/msidisablermrestart)、[RM_APP_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/restartmanager/ne-restartmanager-rm_app_type)。本批 release、唯一新 MSI 及用户实际升级结果分别见 [V1.0.59 交付](../releases/v1.0.59.md)；macOS 不涉及 Windows Installer，本轮未构建或验收。

## V1.0.36 ChatGPT / Codex 模型测试

Windows 数字文件版本为 1.0.36.0，沿用原安装目录与 UpgradeCode，支持从 V1.0.35 覆盖升级。该批只有一个本地 x64 MSI，未发布到自动更新渠道。包身份和测试清单见 [V36 交付](../releases/v1.0.36.md)。

## V1.0.35 Dumpling-MCP 诊断测试交付

2026-11-17（北京时间），按用户要求递增 1.0.35，由管理兼唯一打包会话统一集成已知 MCP 修正及默认阶段日志，生成一份本地 Windows x64 release MSI；Windows 数字版本为 1.0.35.0，原 UpgradeCode、配置路径和凭据格式保留。包身份、必要验证及转给现场用户的取日志步骤集中见[V35 交付](../releases/v1.0.35.md)。不运行实际安装器或产品，不触发 Actions、标签或 Release；现场与 macOS 待验，旧包保持原文件名及身份。

## V1.0.16 本批统一测试交付

2026-11-10（北京时间），两开发会话就绪后从唯一main共同工作区统一构建，继续1.0.16。本批只交付一份新Windows x64 release MSI，文件名时间220951，20,094,976字节、本地未签名；EXE数字版本1.0.16.0、原UpgradeCode、同版本/旧语言升级及原海豚图标保持。907项最终输入、回归复用边界、MSI/EXE完整哈希和一次静态核验见 [V16统一交付](../releases/v1.0.16.md)。五份历史V16包保留；真实安装、CLI/天工/MCP管理、账户及macOS待用户验收，当前未提交、推送或发布，源码整理/提交由管理会话后续处理。

## V1.0.12 本地测试交付

维护：2026-11-10（UTC）。本轮客户端路径与原生格式修正递增 `1.0.12`，Windows 数字版本 `1.0.12.0`、MSI ProductVersion `1.0.12`，原 UpgradeCode/协议/配置身份保持。实际构建、离线验证和本地测试包身份见 [V1.0.12 交付](../releases/v1.0.12.md)；本地 MSI 放 target，由用户安装，不覆盖 V1.0.11 等旧包。未提交、推送、Actions 或正式发布，真实客户端与 macOS 待用户验收。既有账户及站点不改动。

## V1.0.10 本地测试交付

维护：2026-11-09。按本轮反馈递增 1.0.10：金额只换人民币标识，完整模型草稿直接进入已有列表；成员一体编辑、批量选择、组织功能精简及额度/挂账修正。Windows 数字版本 `1.0.10.0`、MSI ProductVersion `1.0.10`，原 UpgradeCode、协议及配置身份保持。源码、离线/隐藏组件验证及包哈希见 [V1.0.10交付](../releases/v1.0.10.md)。本地 release 测试包放 target，由用户安装；不覆盖 V1.0.9 等旧包，不提交、推送、Actions 或发布，真实客户端、组织/账户/付款及 macOS 待用户验收。不修改站点源码或部署。

## V1.0.9 本地测试交付

维护：2026-11-09。按账户人民币、充值/订阅、二级界面和客户端反馈递增1.0.9；修复添加模型空白、统一七端接入设置，个人资料移除编辑/安全入口，退出移入资料页。Windows数字版本1.0.9.0、MSI ProductVersion1.0.9，原UpgradeCode、协议及配置身份保持。源码输入、回归、隐藏组件和包哈希见 [V1.0.9交付](../releases/v1.0.9.md)。本地release测试MSI在target/由用户安装，不覆盖V1.0.8等旧包，不提交、推送、Actions或发布。真实客户端、账户、付款、组织及macOS待验收；没有修改站点源码或部署。

## V1.0.8 本地测试交付

维护：2026-11-09。按账户页面速度、菜单精简与密钥导入反馈递增1.0.8，Windows数字版本1.0.8.0、MSI ProductVersion1.0.8，原UpgradeCode/协议/配置身份保持。本地release测试MSI放target/由用户安装，源码输入、离线回归、隐藏组件与包内哈希统一见 [V1.0.8交付](../releases/v1.0.8.md)。不覆盖V1.0.7等旧包，不提交、推送、Actions或发布；真实站点速度、账户/导入、客户端及macOS待验收。

## V1.0.7 本地测试交付

维护：2026-11-09。按V1.0.6实机反馈递增1.0.7，重排天才小分队原生账户工作区、探测可选浏览器授权能力，运行图只按实际工具调用显示MCP。Windows数字版本1.0.7.0、MSI ProductVersion1.0.7，原UpgradeCode/协议/配置身份保持；本地release测试MSI放target/由用户安装，864项产品输入、1187个不同离线用例、隐藏组件和包内哈希核验见 [V1.0.7交付](../releases/v1.0.7.md)。旧包保留，未提交、推送、Actions或发布；真实账户/界面、实际客户端及macOS待验收。

Hub仍是原生桌面程序，不需部署新网站。当前线上可选浏览器授权能力接口返回404，内置登录可继续；双向默认浏览器接续需现有主站启用配套协议，本轮未修改或部署站点。账户布局使用同一生产组件进行隐藏合成检查，不用原型图冒充实机效果。

## V1.0.6 本地测试交付（历史）

维护：2026-11-08。根据 V1.0.5 用户反馈递增 1.0.6；Windows数字版本1.0.6.0、MSI ProductVersion1.0.6，原UpgradeCode、配置与协议身份保持。本地release测试MSI放target/，由用户安装；源码输入、验证及EXE/MSI哈希集中见 [V1.0.6交付](../releases/v1.0.6.md)。旧包保留，不提交、推送、Actions或发布，真实GUI及macOS待验收。

七端模型页和Codex渠道勾选使用正式原生组件；Skill广场通过Hub已有HTTP代理读取公共GitHub，无额外部署或运行包脚本。Windows登录注入改为当前Edge后端支持的DocumentStart；会话确认后使用Hub原生账户，网页只承担原认证、安全及支付流程。此处构建/合成核对不能替代用户网页登录与实际客户端验收。

## V1.0.4 交付沿革（历史）

维护：2026-11-08。按V1.0.3九项反馈递增1.0.4；Windows数字版本1.0.4.0、MSI ProductVersion1.0.4，原UpgradeCode/协议/配置身份保持。本地release测试MSI放target/由用户安装，结果和哈希见[V1.0.4交付](../releases/v1.0.4.md)。旧V1.0.3/V1.0.2/V1.0.1/V1.0.0/v13包保留；不提交、推送、Actions或发布，真实GUI及macOS待验收。启动改普通窗口，初始1180×760 DIP和工作区约束保留，不修改用户配置来实现窗口调整。

原生 GUI 启用 vendor wxDragon WebView，Windows 用 Edge/WebView2（MSVC静态loader）；仅官方登录/安全/支付窗口使用。缺运行时给恢复提示，不静默改用旧 IE。主界面仍为 wxWidgets。WebStorm Java 辅助插件作为嵌入资源导出，测试桩不打进JAR；OpenCode ACP组件由用户显式安装，不预运行。

THIRD_PARTY_NOTICES.md已纳入Windows ZIP/MSI与macOS bundle源码打包步骤；变更工作流不等于执行Actions。源码哈希、EXE/MSI、PE版本和升级静态核验见 [V1.0.2交付](../releases/v1.0.2.md)；[V1.0.1](../releases/v1.0.1.md)、[V1.0.0](../releases/v1.0.0.md)保留旧包身份。macOS无本机构建/实机结论，正式双平台包后续按授权由Actions生成。界面与升级验收见 [指南](../v1-desktop-guide.zh-CN.md)。

2026-10-20 当前交付：`v0.4.30-7` 在统一 [检查与修复](codex-repair-center.md) 窗口补齐程序路径分支，Windows 当前用户与 Mac 登录会话分别更新 `CODEX_CLI_PATH`、备份及恢复，数据库没有迁移冲突也可修复路径，Hub 保持运行。完整修复中心与路径修复源码已推送到 `main`（`3b96fa6`）；Windows x64、macOS universal Actions 均已确认 job 开始并停止等待，准确运行及本地包身份见 [v7 交付](../releases/v0.4.30-7.md)。本轮生成 Actions artifacts，包结果与实机待确认；[v6 交付](../releases/v0.4.30-6.md) 及下文 v5 产物保持原身份。

2026-10-20 最新交付：按用户要求，组织设置修复按钮、原生迁移保护及 Commands 对话模式修复已提交到 GitHub 唯一 `main`（`500574c`），版本仍 `0.4.30-5`。Windows x64 与 macOS universal Actions 均已确认 job 开始，按既有要求停止等待；运行链接和准确源码身份见 [本轮打包](../releases/v0.4.30-5.md#2026-10-20-启动修复源码提交与两平台打包已启动)。Hub 内置按钮保持 Hub 打开，仅要求关闭 ChatGPT/Codex，自动定位、备份和验证已知冲突，无需解压、终端或 Python；用法与恢复见 [启动修复](codex-startup-repair.md)。本轮只生成 Actions artifacts，构建结果/正式新包及实机尚待确认；此前本地包、独立脚本和未推送记录保留当时身份，不代表已发布或验收。

2026-10-20 后续打包已启动：用户明确要求从最新 `main` 打包，源码 `645f6fd` 的 Windows 和 macOS universal Actions 均已开始运行，按要求确认开始后停止等待。完整运行身份、历史失败保护复核及产物范围见 [本轮打包](../releases/v0.4.30-5.md#2026-10-20-最新-main-两平台-actions-打包已启动)；两平台包结果与实机待确认，既有标签、Release 和本地测试 MSI 保持原身份。

2026-10-20 源码提交：用户本次要求将此前本地测试阶段的 Codex 增强启动及 Fast/Ultra 兼容修复提交 GitHub，统一进入 `main`，版本保持 `0.4.30-5`。提交与推送身份见 [最新交付](../releases/v0.4.30-5.md#2026-10-20-兼容修复源码提交与-fast-参数核对)；本次复用源码一致的既有编译结果，没有生成新包、启动 Actions 或改动已有标签 / Release。下方本地包、未提交 / 未推送等描述保留对应日期的事实。

2026-10-19 旧版 Fast 追加兼容：实际旧机资源已补齐，布尔型 Fast 界面/请求与较新访问状态型均按关键结构处理，三份资源静态核对通过；上一轮可选项缺失不阻塞基础启动的规则保留。源码、必要编译与独立本地测试 MSI 身份见 [本轮交付](../releases/v0.4.30-5.md#2026-10-19-旧版布尔型-fast-结构兼容)，安装与启动效果由用户验收，未推送发布。版本保持 `0.4.30-5`，只回退本轮匹配不会撤销上一轮可选启动策略。

2026-10-19 测试交付安排：Windows 测试 MSI 按用户要求在本地生成，产物放 `target/`，记录未提交源码、构建 profile、EXE/MSI 哈希及静态升级核验，由用户安装；测试完毕再推送和发布，正式 Windows/macOS 发布仍走 Actions。本轮将 Fast、Ultra 与设置入口改为可选独立适配：缺项保留原行为，已成功项保留，不阻塞基础启动；可选 browser 补装在原 45 秒同步预算中最多占 30 秒，失败或其会话中断后继续独立 page 基础配置。模型/语言等必要配置实际校验、窗口握手有限重连及整体 80/GUI 90 秒保护保留。只有新启动首窗未有 v2 标记时可能单次刷新，不因部分缺项刷新，已运行窗口不自动刷新；普通成功提示不增加专项内容。源码与本地包身份见 [本轮交付](../releases/v0.4.30-5.md#2026-10-19-模型增强按能力启用且不阻塞启动)，本轮两平台实机待用户验收。客户端官方版本检查/协助更新仅为评估方案，尚无更新入口，不修改 Codex 安装资源或用户运行配置。

2026-10-12 保存流程追加优化：普通/ChatGPT 厂商编辑窗口的模型列表没有任何条目时，“保存”先后台获取远端模型，非空结果成功后继续保存；失败或空结果弹窗并留在编辑窗口。ChatGPT 须已授权，有条目但未勾选仍要求选择；手动获取不自动保存。网关模型未配置正文改为中文配置指引，HTTP 状态与机器字段不变。当前行为见 [动态模型](../dynamic-codex-models.zh-CN.md#厂商保存时自动获取模型)、[入口与错误](client-channel-scope.md#模型未配置提示)，本轮源码、必要编译、两平台 Actions 及待用户验收状态见 [v5 交付](../releases/v0.4.30-5.md#2026-10-12-空模型自动获取与模型未配置提示)。基线 `eeb0352285af39b14a5cec85d334702b59d39efa`、唯一 `main`、版本仍 `0.4.30-5`；下方前轮窗口和打包记录保留原范围。

2026-10-12 当前调整：Dumpling-MCP 同环境、同真实身份重新登录可保留已接入客户端，客户端区改为默认 ChatGPT(Codex) 的单一下拉；完整认证、挂起和撤销规则见 [Dumpling-MCP](nvwa-mcp.md)。大模型新增/编辑窗口改为可滚动表单与固定保存/取消按钮，按 Hub 当前可见大小适配，窄窗改为上下布局。基于唯一 `main` 的 `069ed14a11606ec9a71702878e274cf0397a6533`，版本仍 `0.4.30-5`；本轮编译、源码、Actions 与待用户验收状态见 [v5 交付](../releases/v0.4.30-5.md#2026-10-12-重新登录保留接入客户端选择与编辑窗口滚动)。下方旧阶段构建与安装记录保持原归属。

当前页签排列与图标调整（2026-10-11）：前三项依次为“ChatGPT(Codex) 接入”“WorkBuddy 接入”“天工Claw 接入”，其后三个公共页和可选 Dumpling-MCP 保持相对顺序。仅这三个客户端的页签小图标改为各自应用标识的透明线条版，内嵌程序并跟随当前主题文字色；配置兼容和回退见 [客户端页签顺序与图标](#客户端页签顺序与图标)，本轮源码、编译、云端包与验收状态见 [v5 交付](../releases/v0.4.30-5.md#2026-10-11-客户端页签排序与应用线条图标)。版本仍 `0.4.30-5`、唯一 `main`；下方安装升级、关机及旧产物记录保留前轮范围。

维护日期：2026-10-11。当前完整版本保持 `0.4.30-5`，源码只维护 `main`。用户反馈此前 Actions 的 v5 MSI 安装后仍运行 v4；已确认旧 MSI 语言 `0` 被新包的 `1033` 升级条件漏检，且旧新 EXE 固定数字版本都为 `0.4.30.0`，同组件文件可能按相同版本跳过替换。本次实现跨语言识别、同数字版本重建覆盖和 Windows 数字第四字段保留二开 revision，并为新装和升级补齐确认、进度及成功后的“打开 / 完成”流程；公开版本、MSI 三段版本和 macOS 产品版本不变。修复 `4966b1f` 已推送，新 Windows Actions 已开始；最终 Windows locked GUI debug build 1 分 43 秒、38 条既有警告通过，资源只读核对显示字符串 `0.4.30-5`、数字 `0.4.30.5`，程序未运行。修复包生成/核验与安装升级验收待完成，macOS 前轮成功包保留，见 [当前交付状态](#当前交付状态)。

当前 [Dumpling-MCP 页签与 NVWA 后台桥](nvwa-mcp.md) 按帮助菜单勾选显示，默认隐藏并保存偏好，采用透明线条品牌图标；Codex 使用环境名接入并兼容旧名。系统会话结束不再触发普通关闭的托盘阻止，Windows MSI 成功页提供显式打开/完成按钮；密钥保存、期限、身份隔离与按需自动续认证继续保留。此前 Windows 本机测试版“可以了”仅属该次有限反馈，不覆盖本次 WiX 修复、新 MSI、macOS 或全部 MCP 调用。[v0.4.30-5 Release](https://github.com/soupdomplings/TianCaiSpaceHub/releases/tag/v0.4.30-5) 已创建，但此前 Windows run `38052269127` 失败于 WiX 扩展安装；macOS run `38052269076` 已完成双架构编译、ad-hoc 签名、DMG 校验及 Actions artifact 上传，随后因等不到 Windows 更新清单失败，Release 发布跳过。这些历史结果不能写成两平台 Release 成功，详细身份见 [v5 交付](../releases/v0.4.30-5.md)。TC-001、TC-007、TC-011、TC-012 的既有桌面能力和此前 [v4](../releases/v0.4.30-4.md) 发布事实保持原归属。

`v0.4.30-4` 产品源码 `7b5dd6e…`、注释标签与非草稿 Pre-release 已公开。Windows Actions 与 Mac 修复后同标签重建均成功，八项附件下载静态核验通过；Windows 未签名，Mac universal ad-hoc 且未公证。首次 DMG 失败、工作流修复 `1bd8ffd6…` 与产品源码分开记录，运行程序和升级/同步效果仍待用户验收。旧版与调试 EXE 保持原身份，发布后核验文档使用单独提交进入 `main`，不移动产品标签或改变安装包。

## 名称与兼容身份

当前源码的产品名称统一为 **TianCaiSpaceHub**，不含空格，覆盖窗口、托盘、CLI 帮助、程序资源、Windows 安装与快捷方式、macOS App 及包内程序。本轮按用户要求同时更改编译输出名；原先只更改显示名、保留 `codexhub` 可执行文件的约定已被替代。首次品牌二开见提交 `76e58f3`；已发布包的旧文件名和历史哈希保留原样，不能据当前源码更名推断已下载包也已变化。

| 内容 | 当前值或位置 | 维护规则 |
| --- | --- | --- |
| Cargo package / binary | `tiancaispacehub` / `TianCaiSpaceHub` | `Cargo.toml`、锁文件、构建命令和工作流同步；Windows 输出 `TianCaiSpaceHub.exe` |
| Windows MSI 程序 | `TianCaiSpaceHub\TianCaiSpaceHub.exe` | 安装目录及文件改名，保留产品升级身份；路径改变的文件组件使用新的稳定 GUID |
| Windows 便携程序 | `TianCaiSpaceHub.exe` | 所在父目录仍可含空格，协议注册命令继续正确引用 |
| Windows UpgradeCode | `42B4BF3C-E660-4C83-96AA-56A4426B96A2` | 保持升级连续性，不随版本生成新值 |
| macOS App / 内部程序 | `TianCaiSpaceHub.app` / `Contents/MacOS/TianCaiSpaceHub` | `Info.plist`、DMG/App ZIP 内容与实际程序一致 |
| macOS Bundle Identifier | `com.codexhub.app` | 保留既有安装身份 |
| 图标资源 | [Windows 图标](../../packaging/icons/AppIcon.ico)、[macOS 图标](../../packaging/macos/AppIcon.icns)、[品牌原图](../../assets/tci-hub-icon.png) | 变更时同步各平台所需尺寸及资源引用 |
| Dumpling-MCP 页签图标 | [品牌线条 SVG](../../packaging/brand/dumpling-mcp.svg) | 饺子、轨道及箭头意象；透明背景，随浅/深主题使用文字颜色，内嵌程序，无新增运行期资源依赖 |
| 三客户端页签图标 | [ChatGPT(Codex)](../../packaging/brand/chatgpt-codex-line.svg)、[WorkBuddy](../../packaging/brand/workbuddy-line.svg)、[天工Claw](../../packaging/brand/tiangong-claw-line.svg) | 各自应用标识的透明线条版，内嵌程序、随主题文字色显示；仅页签小图标 |
| 厂商图标 | [来源说明](../provider-logo-assets.zh-CN.md) | 保留来源和许可证 |

配置目录、`CODEXHUB_*` 环境变量、provider/actor/account 等协议标识、日志分类及单实例/网页导入通信身份继续沿用兼容值，不做数据迁移。它们与产品名称、二进制文件名的用途不同。旧版本 `codexhub`/`CodexHub.exe` 进程仍需被已有后台管理正确识别，以便升级过渡；保留识别不表示新构建继续输出旧文件。

打包资源入口：[Windows WiX](../../packaging/windows/TianCaiSpaceHub.wxs)、[Windows RC](../../packaging/windows/TianCaiSpaceHub.rc)、[Windows manifest](../../packaging/windows/TianCaiSpaceHub.exe.manifest)、[macOS plist](../../packaging/macos/Info.plist)、[构建脚本](../../build.rs)。历史 Linux 手动工作流仅同步二进制与资源路径，不增加本轮 Linux 支持或验收。

早期上游曾由 `codex-remote` 改名为 CodexHub。该迁移已经结束，不再执行旧分支合并、远端仓库改名或目录迁移步骤；原始记录可从 Git 历史追溯。

## 当前桌面行为

### Codex 组织设置错误的修复入口

当前在“ChatGPT(Codex) 接入”的本地配置区提供“检查与修复”分类窗口，选择启动失败分别检查程序路径与状态库：可重绑当前内置程序，已知迁移冲突另由原生状态库引擎处理；打开只检查，确认后才修复；仅要求 ChatGPT/Codex 完全退出，Hub 保持打开，通过文件锁协调相关配置/偏好/增强启动/会话迁移。确认已知冲突后先备份、验证副本，再替换；支持查看结果、重试、打开备份及受保护恢复，无需解压、终端或 Python。增强启动只保留防复发保护，不自动修复数据库；此前独立脚本仍供手动排障。Windows 本地测试 MSI 已构建和静态核验，两平台实机待用户验收；兼容路径、恢复、限制与源码入口见 [当前专题](codex-startup-repair.md)。

### 客户端页签顺序与图标

主窗口从左到右为“ChatGPT(Codex) 接入” → “WorkBuddy 接入” → “天工Claw 接入” → “大模型接入” → “聊天工具接入” → “请求日志” → 可选“Dumpling-MCP”。Codex 英文页签同步为 `ChatGPT(Codex) Integration`，其他页签保留既有英文名称。Dumpling-MCP 继续由帮助菜单勾选显示，默认隐藏；勾选显示后追加在末尾，取消隐藏不停止已授权的后台连接。

前三个页签的小图标分别采用 [ChatGPT(Codex)](../../packaging/brand/chatgpt-codex-line.svg)、[WorkBuddy](../../packaging/brand/workbuddy-line.svg) 和 [天工Claw](../../packaging/brand/tiangong-claw-line.svg) 的应用标识线条版；透明背景，以主题文字色描绘，浅/深色主题均使用同一轮廓。SVG 编译时内嵌，不依赖客户端安装、用户目录或运行期外部资源；主题变更沿用已有重启提示流程。此次只调整页签图标，不改变状态栏图标的含义。

标识来源已静态核对：ChatGPT(Codex) 复用仓库 [codex.svg](../../packaging/brand/codex.svg) 的六瓣应用标识，去除底板与渐变后描线；WorkBuddy 来自官方 5.7.7 安装包 `asar` 的 `renderer/assets/logo-workbuddy-BUNGQxi-.svg`，保留斜向猫耳头像和双眼；天工来自官方 1.1.1 安装包 `asar` 的 `public/logo.png`，保留五片首尾相接的旋转箭头。来源核对只读取资源，没有启动应用；版本号只说明本次取样，不作为运行期版本限制。

维护入口：[页签创建与事件](../../src/gui.rs)、[页签文字](../../src/gui/text.rs)、[SVG 图标缓存](../../src/gui/widgets.rs) 中的 `ClientTabIconKind` / `client_tab_icon_bitmap`、[概览客户端对应](../../src/gui/client_overview.rs)。前三端索引为 `0`、`1`、`2`，请求日志为 `5`；客户端概览与日志定时刷新同步新顺序，公共页继续保留最近接入端视角。既有配置无需迁移，不新增字段；回退还原 GUI 和对应资源后重新打包，无需修改用户配置。静态核对、Windows 编译、Actions 与 Windows/macOS 待用户验收项集中记录于 [本轮交付](../releases/v0.4.30-5.md#2026-10-11-客户端页签排序与应用线条图标)。

### 大模型接入编辑窗口

V1.1.3 在普通厂商的[模型列表](../../src/gui/provider_form.rs)右侧增加[多模态开关](../dynamic-codex-models.zh-CN.md#厂商模型的多模态输入v113)。右列预留固定宽度，窗口缩放时调整上游名与映射名的列宽。使用原有的保存和取消操作，点击开关不打开映射对话框。Windows 的[表格控件](../../vendor/wxdragon/rust/wxdragon-sys/cpp/src/dataview.cpp)按命中的行切换，不改变选中行；键盘沿用原生表格的空格激活。原有保存流程见下。

“大模型接入”普通渠道的新增、编辑窗口使用原生 `VScroll` 表单，底部“保存 / 取消”位于独立固定区域；字段较多或可见高度较小时，滚动表单即可访问全部设置和操作按钮。窗口可调整大小，初始尺寸按当前 Hub 可见 client size 限制，Windows 再受系统工作区限制；宽度不足时，表单与原侧栏改为上下排列。ChatGPT 账号类型原已有滚动表单，本轮复用同一尺寸计算，避免另设大于当前 Hub 的初始窗口。

滚动内容高度按实际表单计算，保留全部字段的滚动范围；帮助说明按最小窗口宽度换行，降低收窄或高度受限时的裁切风险。

普通/ChatGPT 窗口在模型列表完全没有条目时点击“保存”，会先异步获取远端列表，获取到非空结果后继续本次保存。ChatGPT 账号须已授权，获取到的模型默认全选；已有列表按原选择与模型映射校验，已有模型但未选中不触发自动获取。自动获取失败或空结果弹窗说明原因，解锁输入并保留编辑窗口；请求中保存、获取、厂商选择及相关字段暂停操作，取消仍可关闭，迟到结果不继续保存。单独“获取远端模型列表”仍只填入列表；完整模型目录与可见列表作用域见 [动态模型](../dynamic-codex-models.zh-CN.md#厂商保存时自动获取模型)。

维护入口：[主 GUI](../../src/gui.rs) 的 `ai_gw_channel_dialog_size` / `show_ai_gw_channel_dialog` 与 [ChatGPT 渠道窗口](../../src/gui/chatgpt.rs)。macOS 采用现有 wxWidgets 的父窗口尺寸，不新增系统显示器 ABI 或混用原生像素与逻辑坐标；小屏、DPI、多显示器及两平台实机布局仍待用户验收。不改模型配置字段、渠道身份或凭据保存格式；自动获取后仍执行原有保存校验。回退还原窗口与保存流程并重新构建，旧配置无需迁移；本轮编译、源码、Actions 与实机边界集中于 [交付](../releases/v0.4.30-5.md#2026-10-12-空模型自动获取与模型未配置提示)。

### 其他桌面行为

- `0.4.30-5` 的“Dumpling-MCP”认证下拉为“账号密码”和“认证服务连接”，新环境仍默认密码。新切到认证服务连接默认勾选共享应用，主区直接显示共享选项、代表账号、`ClientID`、`ClientSecret` 和“在认证服务管理添加应用服务，获取ClientID和ClientSecret”；取消勾选才使用原浏览器页面授权。加载旧密码/应用/浏览器环境保持各自原值，下拉继续可切换，密码模式隐藏并忽略共享选项。签名算法仅应用模式在高级设置显示，浏览器限定账号仍为高级可选项。
- 页面 `?` 打开原生帮助对话框，提供完整配置步骤与共享应用身份说明；认证切换、旧检测“重新检查”等常驻文案及应用身份横幅移除，后台取消旧事务、清空材料和撤销授权照常执行。只填一个服务地址，认证地址默认同服务；高级 MCP 默认直接显示 `/mcp`，可改路径或完整 HTTP(S) URL，空值与 `/mcp` 同义，路径跟随部署前缀、完整 URL 独立覆盖。独立认证地址、租户和登录单位仍在高级设置。多环境、直接可见的密码/ClientSecret、真实身份/两 token expiry、只读工具检测和三端预览保留；后台默认 `127.0.0.1:3849`，仅改 NVWA 受管项，原生刷新/信任保留，见 [TC-014](nvwa-mcp.md)。
- NVWA 密码和 ClientSecret 按用户要求直接可见；主认证下拉切换清理旧材料，共享复选框切换保留 ClientID/ClientSecret/保存密钥选项，两者都取消旧授权并拒绝迟到结果。默认租户 `__default_tenant__` 正常接受、显示服务返回租户与当前账号；不从表单补上下文。GUI 常见登录/检测提示、身份/有效期、确认主内容及帮助有中英，适配器提示仍中文，未知后端错误保留固定安全文本。预览说明环境/目标/文件/后果；未登录接入先提示登录，移除/恢复仍可执行。工具清单与配置保存不承诺真实调用通过。
- 服务方式勾选“保存应用密钥”后点击“保存环境”立即使用 DPAPI/Keychain 保护保存 ClientSecret，不依赖登录成功；密码“记住密码”仍成功后保存。页面显示已保存状态，加载有引用的环境恢复勾选但不从 API 回填秘密。非空输入保存/替换，空输入仅复用完全未改环境中可读取的原引用；改字段或没有可用引用须重新填写，取消勾选并保存移除原密钥。旧 API 不带保存选项保留原语义；普通配置仅持引用，用户保存环境时的字段或引用变化撤销旧授权，保存密钥不自动登录。
- 双因子只在服务端挑战时显示，无手填 captcha ID，Hub 尚不显示验证码图片。保存后的刷新只在完整 profile 一致时保留当前 GUI 内存秘密；环境切换或不一致时清空。内存保留与用户显式系统保护保存分别处理。旧环境未改的空 MCP 值、`loginUnit:null`、`mcpAuthHeader:null` 保留原表示，避免等价默认显示触发环境变化。登录加密与日志规则保持；HTTP 401 分步骤说明失败，只改善诊断，真实根因待联调。
- NVWA 期限显示与中英帮助按认证方式区分：密码默认闲置 30 分钟、正常认证访问延长，Hub 不按初次登录硬判或本机推算 touch；换票 token 默认固定 24 小时、调用不延长，应用 `tokenValidTime` 可覆盖。准确固定期限来自 token 自身返回的服务时间，显示 UTC 到期+剩余时间；缺时间只说明默认规则，不从本机换票/恢复时间补造。旧密码快照清旧非零期限、保留真实 401 标记，服务方式保留原期限；真实身份核验、代次和不重放保护保持，实机期限待用户验收。

- 主窗口每次启动最大化到系统工作区；不要求用户手动拖大。
- 关闭窗口隐藏到托盘/菜单栏；需要结束程序时使用“退出”。退出流程停止 GUI 定时器并处理本次启动的后台进程。
- v0.4.30-5：Windows/macOS 注册专门的系统会话结束事件。关机/注销查询直接允许并消费，避免 wxWidgets 默认关闭主窗口触发普通 × 的 veto/托盘提示；查询不隐藏、弹框、退出或清理资源，系统取消关机后继续运行。真正会话结束设置关闭标志，以不等待的借用/锁尽力停止计时器、移除托盘、终止 GUI 持有的当前/启动中自有 Child，不调用 HTTP 停止、不扫描外部 PID，也不等待后台线程或子进程退出。启动线程发布 Child 后先释放锁再复查关闭标志，负责清理会话结束时因锁被占用而错过的晚到 Child；这项线程内收尾不使 GUI 等待。原生系统终止继续处理，独立的天工/WorkBuddy 桌面进程不被结束。不可 veto 的强制 close 真正退出；主动菜单退出保持原流程。窄事件绑定与回退见 [GUI 维护](../gui-runtime-maintenance.zh-CN.md)，实际关机/注销、取消和后台隔离待用户验收。此前 v5 标签源码和包含按需续认证的 `b05b489` 均已在 macOS Actions 完成双架构原生编译；本次安装升级修复只改变 Windows 打包和资源版本，macOS 实机退出尚未验收。
- GUI 保持单实例。Windows 网页导入通过命名管道交给现有实例；macOS 使用系统 URL 事件，CLI/重复 App 通过同用户 Unix socket 转交，失败给出脱敏提示。macOS 重复 App 会短时维持隐藏事件循环接收初始 URL，随后退出。
- 自 `0.4.28-2` 起曾停用帮助、托盘和启动更新检查；`0.4.30-1` 只保留更新诊断回归。现已恢复「帮助 → 检查更新」及后台正式版检查，见 [Hub 正式版更新](#hub-正式版更新)。
- 主题和语言沿用现有设置；主题实现见 [GUI 主题](../gui-theme.zh-CN.md)。
- v0.4.30-5：帮助菜单“显示 Dumpling-MCP”勾选后立即显示/选中页签，取消勾选隐藏；主配置 `showDumplingMcp` 默认 false，旧配置缺字段默认隐藏。隐藏通过 Notebook RemovePage 分离但不销毁控件，保留表单及在途结果处理，不撤销后台 MCP/登录/客户端连接；再显示恢复该页，隐藏时不主动刷新页面状态。首次显示自动读取，已有快照时重显保留内容，可用“刷新”更新状态。偏好保存使用已有主配置 revision/锁，失败还原勾选与显示状态，不覆盖旧交付 EXE。
- v0.4.30-3：状态概览随 Codex、WorkBuddy、天工接入页签切换，公共页保留最近接入端视角，不改变 IM 实际选择。模型配置与外部执行状态分开显示，WorkBuddy 外部消息和天工 Telegram 明确不支持；连线以执行端与通道均就绪为依据。
- v0.4.30-3：天工接入页不再提供 IM 桥接配置框。已连接的飞书、微信或企业微信中首次发送 `/tg` 即由 Hub 自动准备授权、检查连接并按需启动天工；也可先手动打开天工，再直接发送 `/tg`，由 Hub 核验同用户的运行实例并在内存使用临时授权。启用后后台每 5 秒检查，天工重启后自动核验新运行授权并恢复连接，无需重复 `/tg`；普通消息和概览可推动恢复，但只有显式接入可按需启动桌面。天工复用 Codex 在各平台原有的会话交互：飞书直接在卡片选择或填写目录、选择模型后提交，微信与企业微信沿用各自原有菜单或卡片。仅最终创建动作才创建目录与真实桌面任务，各会话固定目录和模型；恢复列表读取全部桌面场景任务，沿用原会话身份和记忆，外部正文保存到官方桌面消息接口。旧授权、地址与安装路径配置兼容，运行中、审批中及执行状态未知的会话继续保护。普通消息不额外发送固定等待句；已核对 1.1.1 资源提供受控局部刷新，首次从 Hub 启动开启本机同步通道，保留草稿、模型和当前会话，原生未保存/执行/审批时延后。常规启动且无通道的旧实例仍能接入，但不能即时更新已打开窗口。详见 [天工自动连接与共用会话流程](gmclaw-im.md)。
- v0.4.30-3：天工模型概览在桌面运行、保存条目指向当前 Hub、当前 Hub 已收到对应本地模型请求时显示绿色“已连接”，不以厂商调用成功作为门槛。请求日志同时记录客户端和上游流式模式，天工非流式请求经上游流式聚合时显示 `Streaming (Upstream)`；历史未知模式不回填。详见 [模型接入](gmclaw.md) 与 [请求日志](../ai-gateway-request-log-detail-patch.zh-CN.md)。

- v0.4.30-3：天工与 WorkBuddy 接入页分别提供「启动天工 Claw」「启动 WorkBuddy」。按钮在线程内调用本地服务、暂时禁用同页操作，识别已有实例并防重复启动，不改变 IM 执行端或会话、不发任务；无需先保存模型。天工自动准备启用接入与空口令，保存及启动前后核对配置版本，复用 `/tg` 的启动/授权检查；Windows 通过 App Paths/卸载元数据定位正式程序，图标或卸载程序路径仅用于确定父目录，兼容非系统盘安装，不执行注册表命令。WorkBuddy 仅打开桌面，`/wb` 外部任务仍暂不支持。路径发现、接口及回滚见 [天工](gmclaw-im.md#直接从聊天接入) 和 [WorkBuddy](../workbuddy.md#启动-workbuddy-桌面)。

维护入口：[GUI](../../src/gui.rs)、[托盘](../../src/gui/tray.rs)、[自有后台生命周期](../../src/gui/daemon.rs)、[浏览器打开](../../src/gui/browser.rs)、[天工启动 API](../../src/web/gmclaw_bridge.rs)、[WorkBuddy 启动 API](../../src/web/workbuddy_launch.rs)。OAuth 仍需打开浏览器，不能在清理更新模块时一起删除。

`0.4.30-1` 合入上游 Windows 增强启动预检修复：主检测和备用检测共同核对官方安装包身份与桌面主程序路径，兼容 `Codex.exe`、`ChatGPT.exe`，避免把 npm Codex CLI、后台 app-server 或第三方客户端误认作官方桌面进程。该变化不恢复更新入口；当前新增界面文字使用 TianCaiSpaceHub 品牌。上游曾报告增强启动及插件列表恢复，该反馈属于上游历史，本地新版行为仍待用户验收。Chrome 认证兼容仍是独立未解决事项，详见 [认证说明](../auth-notes.zh-CN.md)。

## 平台与产物

2026-10-20 用户明确后续版本按 `v0.4.30-6`、`v0.4.30-7` 等递增，下一次功能/修复构建交付不再沿用已交付的 `v0.4.30-5`。Windows/macOS 包、源码显示版本、Windows 数字修订号及发布记录需统一；历史包保持原名与身份，开发前纯评估没有提升版本；用户后续授权的本轮实现已递增为 v0.4.30-6。现行范围见 [修复中心](codex-repair-center.md)，开发前取舍见 [评估专题](codex-repair-integration-assessment.md)。

Windows MSI 完整交互的新装、major upgrade，以及使用新 ProductCode 的同修订重打包升级，都先显示“安装 / 升级 TianCaiSpaceHub”确认页，再显示安装进度，成功后显示“安装 / 升级成功”。确认页说明检测到旧版后替换本次版本并保留已有配置，提醒先从托盘菜单“退出”Hub；默认按钮为“开始安装 / 升级”，“取消”或 Esc 在安装执行前退出，不写入安装文件。进度与执行继续复用官方 `ProgressDlg` → `ExecuteAction` 顺序，不增加许可页或安装目录选择。

成功页提供“打开 TianCaiSpaceHub”和“完成”两个明确按钮，默认按钮为“完成”，关闭/Esc 只完成；只有用户点击打开才调用 `WixUnelevatedShellExec`，以安装用户的非提升权限启动已安装文件，然后关闭安装程序。可选打开失败不把已成功安装改为安装失败，用户可从快捷方式再打开。

确认页通过 `Before="ProgressDlg"` 排在进度前，条件为 `UILevel = 5 AND NOT Installed AND NOT REMOVE AND NOT REINSTALL AND NOT UPGRADINGPRODUCTCODE`。成功页只在安装成功退出且同一条件加 `&MainFeature = 3` 时显示，打开动作再次使用成功页条件。major upgrade 的新 ProductCode 满足 `NOT Installed`；同一个 MSI 再次打开属于维护/修复，本轮不为它增加上述确认和成功页。静默/基本 UI、失败、取消、修复、卸载和 major upgrade 旧产品清理不启动程序。UI/Util 扩展固定 `7.0.0` 与 WiX 工具一致，Actions 安装扩展并传入 build，普通进度/错误/取消对话框复用 `WixUI_Common`。2026-10-11 两个扩展安装命令补齐 `-acceptEula wix7`，与原有 MSI build 的接受参数一致；整个 `Install WiX Toolset` 步骤移到 .NET SDK 安装后、Rust release 编译前，先检查工具/扩展，避免缺少打包前置条件时耗费完整 Rust 编译。Package 保留 `Language=1033`，`Codepage=936` 与 `zh-CN` UI 资源显示中文；它不匹配旧 v4 的 `ProductLanguage=0`。此前“1033 保持旧 MSI 升级语言匹配”的说明有误，本次用 `MajorUpgrade IgnoreLanguage=yes` 兼容旧中性语言包。UpgradeCode、组件 GUID、安装目录及协议关联不变。

实现入口：[Windows WXS](../../packaging/windows/TianCaiSpaceHub.wxs)、[Windows Actions](../../.github/workflows/release-windows.yml)、[资源版本构建脚本](../../build.rs)、[MSI 元数据核验](../../scripts/verify-windows-msi.ps1)。本地测试包复用相同 WXS 与只读 MSI 元数据核验，不作为正式发布渠道；下面保留 2026-10-11 的历史验证边界。此前 v5 标签构建在 WiX 扩展安装报 `WIX7015`；补 EULA 后的 `b05b489` 两平台 Actions 已成功，Windows MSI/ZIP 已取得并静态核对，但用户从旧 v4 升级仍未通过。当时 WXS/资源修复的必要 Windows 编译与 EXE 数字资源核对通过，最终 WXS 的显示条件、默认/取消按钮及控件边界静态核对通过，新 Actions MSI 尚待生成；当时开发方没有本地打包、安装 MSI 或启动程序。确认/进度/成功页的中文显示、DPI、取消及非提升启动，升级/修复/卸载与静默流程仍待用户验收。独立 EXE 不含安装向导，不能用它证明界面已运行。回退本轮确认页恢复此前直接进入进度的流程；回退此前成功页恢复原安装结束界面，升级身份不变；回退 WiX EULA 修复可能重新触发扩展安装拒绝。

当前 Windows 升级使用同一 UpgradeCode 和 `perMachine` scope，保留 `AllowSameVersionUpgrades=yes`、`Schedule=afterInstallInitialize`，识别到旧产品后在事务内先卸载旧布局。`IgnoreLanguage=yes` 让升级关系不再因旧包语言 `0` 与新包 `1033` 不同而漏检；不通过换 UpgradeCode 或安装 scope 绕过旧注册。`REINSTALLMODE=emus` 让参与重新安装的文件在缺失、同数字版本或较旧时重新复制，保留更高数字文件版本，并重写相应机器/用户注册表与快捷方式；用于同完整版本、不同 ProductCode 重建的安装时，参与安装或重新安装的文件仍按该规则复制；再次打开同一个 MSI 不会因此自动升级或重装。

[build.rs](../../build.rs) 只在 Windows 分支将 Cargo 二开后缀写入资源数字第四字段：`0.4.30-5` 的固定 FileVersion/ProductVersion 从 `0.4.30.0` 改为 `0.4.30.5`，显示字符串仍 `0.4.30-5`；无后缀仍使用第四字段 `0`，有后缀须为 `0..65535` 的整数。MSI `ProductVersion` 仍为三段 `0.4.30`，文件名和公开完整版本不变，macOS 版本/资源不变。数字资源用于文件覆盖判断，不能仅凭它宣称 MSI 安装成功或自动完成跨二开版本降级。

Windows Actions 在 `Build MSI` 后、`Sign MSI` 前新增 `Verify MSI Upgrade Metadata`，只读查询实际 MSI 的 Property/File/Upgrade 表及待打包 EXE，核对 `REINSTALLMODE=emus`、Upgrade 不含语言过滤、三段版本、文件大小和数字/显示版本；同时核对 Dialog/Control/InstallUISequence/ControlEvent/InstallExecuteSequence 表，检查确认→进度→执行顺序、成功退出条件、默认/取消按钮及按钮事件，确保打开动作只来自成功页按钮而未加入自动执行序列。未通过时阻止后续签名/上传，核验脚本不执行安装。用用户反馈对应的前一轮包只读校验，按预期因数字版本 `.0`、缺少 emus 和 Upgrade 语言 `1033` 而失败，证明升级元数据检查能识别该问题，不是安装或新增界面测试。修复包仍需在 Actions 生成后通过实际表校验与用户升级验收。

常规开发以 Windows 为先，macOS 为后续优先级。自 `0.4.30-2` 起，版本标签只自动构建 Windows 和 macOS；Linux 历史工作流保留手动入口，macOS 发布不等待 Linux 清单。V1.0.89 的国产系统专项另走手动 DEB 测试流程，支持范围以 [TC-029](kylin-uos.md) 为准。

- [Windows 工作流](../../.github/workflows/release-windows.yml)：使用 Cargo 锁文件构建 MSI、便携 ZIP，ZIP 包含导入说明；有签名凭据时签名。
- [macOS 工作流](../../.github/workflows/release-macos.yml)：DMG、App ZIP；包含 `tiancaispacehub` 协议声明和导入说明，签名前检查 plist 和双架构程序。保留签名/公证流程和无 Developer ID 凭据时的测试包路径。ad-hoc 签名不等于 Developer ID 签名或公证。普通手动分支构建只上传 Actions artifact；标签触发或显式 `workflow_dispatch.release_tag` 对既有完整标签重建可上传对应 Release，重建使用更新后工作流、原标签产品源码，并校验两者身份。
- 标签带 `-` 的二开版本沿用 Pre-release 标记，不自动设为 Latest；macOS 仅在标签发布或显式指定 `release_tag` 时，发布前最多等待 30 分钟确认同版 Windows 清单。普通 `main` 分支手动构建且 `release_tag` 留空时，跳过该等待和 Release 发布，产物通过 Actions artifact 交付。
- [Windows 本地打包](../../scripts/package-hub-import.ps1)：基于已构建的程序生成导入测试包，拒绝覆盖同名产物，并记录版本、构建 profile、基线提交、本地变更、签名状态和 SHA-256。

正式发布通过 GitHub Actions 生成安装包；Windows 和 macOS 分别运行对应工作流，手动对分支构建时从 artifact 获取安装包。2026-10-19 起按用户要求允许本地生成 Windows 测试 MSI，存放 `target/`，由用户安装，测试完毕再推送。必要本地编译示例：

```powershell
cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub
cargo build --locked --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub
```

以下旧命令保留当时打包记录，不适用于当前已更名的 binary，也不用于本次及后续发布：

```powershell
cargo build --locked --release --features gui --bin codexhub
./scripts/package-hub-import.ps1
```

`0.4.29-2` MSI 的三段 ProductVersion 为 `0.4.29`，二开后缀由程序版本和分发文件名标识；现有 WiX 配置允许同 ProductVersion 升级。安装升级结果必须单独验收，不能只依据构建成功判断。

## 更新与回滚

升级通过取得指定版本安装包或替换便携程序完成。先正常退出旧 Hub 并备份配置，避免两个版本同时写入同一配置。恢复旧程序时同时检查配置兼容，按需恢复备份。

本轮系统会话事件修复不增加配置字段、启动项或协议迁移。回退这次 GUI/wxDragon 窄扩展可能恢复关机被普通关闭处理阻止的行为，回退后可在关机前从托盘“退出”；回退 MSI 成功页及扩展参数只恢复原安装结束界面，不改变升级身份。已有系统会话结束属于尽力收尾，不能保证紧急终止前所有后台任务都完成，也不会因此重放业务请求。

2026-10-11 WiX 修复只改变 CI 扩展安装参数和前置检查顺序，不改变产品版本、普通配置/秘密存储格式、MSI 升级身份或已交付包。回退该工作流修复可能恢复 `WIX7015` 和长编译后才发现打包前置条件失败；本次从 `main` 生成 artifact 不移动既有 `v0.4.30-5` 标签，也不把包含自动续认证的后续源码替换为该标签源码。macOS 工作流本次不修改，既有 DMG 逻辑容量计算、校验和清理步骤继续保留。

本次安装升级修复不新增普通配置或秘密存储字段，不修改用户运行配置、系统关联或已交付包；旧 MSI/EXE 的元数据和哈希保留原身份。回退 `IgnoreLanguage` 会恢复对旧语言 `0` 包的漏检；回退 `REINSTALLMODE` 或 Windows 资源 revision 会恢复同数字版本重建可能跳过文件的行为；回退本轮确认页会恢复此前直接进入进度的流程，维护/修复仍按对应包处理。回退产品须正常退出、备份并核对配置兼容，按所选包明确处理已有安装；同三段 MSI 版本与第四字段文件版本分别比较，不能承诺直接覆盖安装旧包即完成降级。本机已发生的新旧产品同时注册属于待用户验证的升级修复场景，本轮不由开发方执行卸载、注册表清理或关联重置。

本轮 MSI 仍使用同一 UpgradeCode，安排在安装新文件前卸载旧布局；文件和快捷方式路径发生变化的组件使用新 GUID，网页导入注册表组件保持原身份。安装、升级、回滚和卸载必须使用实际交付包分别验收，源码和编译核对不能替代 MSI 实机结果；本地测试包与正式 Actions 包分别记录。便携旧文件不被源码更名自动删除；拿到新包后应退出旧进程，并从新程序位置重新注册用户级网页导入。回退同样需要使用旧包及对应路径重新注册。

网页导入 MSI 使用系统级关联，便携版使用当前用户关联；用户级关联可能优先，移动便携程序后需重新注册。只解除当前程序拥有的关联，详见 [网页导入](../hub-external-import.md)。

macOS 保持 `com.codexhub.app` 的安装身份，完整 App 声明导入协议；菜单重新注册只更新 Launch Services，不改写签名内容。关联随 App 由系统管理，移除旧副本或从保留副本重新注册，不提供 Windows 式解除注册。

由于 `.app` 文件名由 `TianCaiSpace Hub.app` 变为 `TianCaiSpaceHub.app`，Finder 不保证自动覆盖旧名称副本。后续更新时先退出旧版，保留一个所需版本的 App，再从该 App 重新注册；回退时采用相同方式，避免系统关联仍选到另一副本。当前未改动用户实际安装、配置或系统关联。

根目录 `RELEASE_NOTES.md` 和 `UPDATE_NOTES.md` 仍被发布工作流读取，不能当作旧残留删除；后者保持最多四条。新包必须记录实际构建来源和是否签名，不自动发布或覆盖已交付文件。

## 当前交付状态

最新为 [2026-10-20 两平台 Actions 已启动](../releases/v0.4.30-5.md#2026-10-20-最新-main-两平台-actions-打包已启动)，基于已推送的 `645f6fd`，Windows / macOS job 均已开始；新包生成和结果尚未确认。2026-10-19 的本地 debug MSI 继续保留原文件与哈希；下方为安装机制及较早 Actions 交付历史，不作为此次构建结果。

### 本轮：2026-10-11 Windows MSI 升级识别、文件版本与安装流程修复

用户反馈前轮 v5 MSI 安装后界面仍为 v4。只读元数据证据确认：旧 v4 cached MSI 的 `ProductLanguage=0`、Upgrade 表 Language 为空；`b05b489` 新 MSI 的 `ProductLanguage=1033`、Upgrade 表 Language 为 `1033`，相同 UpgradeCode/scope 的旧产品未被升级关系识别，旧新产品同时注册。旧新 EXE 的固定数字版本都为 `0.4.30.0`，即使显示版本分别为 `0.4.30-4`/`0.4.30-5`，相同文件组件仍可能跳过覆盖。前轮 Windows ZIP 的新程序静态包含 Dumpling-MCP 菜单/功能字符串，说明构建输入包含新功能；这不证明 MSI 已替换本机旧文件。记录仅保存公开产品元数据及产物身份，不写本机 ProductCode、注册表条目或私有路径。

本轮基于唯一 `main` 的 `20475a9e8582a7f3259afcc9c222485583a39e2e`，修复与准备文档已提交/推送为 `4966b1fc2bceaf9586c841adac12fc607d939a5e`，已实现 `MajorUpgrade IgnoreLanguage=yes`、`REINSTALLMODE=emus`、Windows 数字第四字段 revision、安装/升级确认→进度→成功双按钮与签名前 MSI 元数据核验，公开版本仍 `0.4.30-5`。最终 Windows locked GUI debug build 1 分 43 秒、38 条既有警告通过，只读资源核对为显示 `0.4.30-5`、数字 `0.4.30.5`，未运行程序。两份 workflow 解析通过；最终 WXS XML、升级属性、确认/成功页条件、默认/取消按钮及控件边界静态核对通过。Windows 当前 16 步，10 个内联 `pwsh` 块加核验脚本共 11 项 AST 语法解析已通过；新增实际 UI 表核验后的最终脚本 AST 也已通过，均只解析、不执行安装。最终脚本对前轮问题 MSI 再次只读核验，按预期拒绝数字 `.0`、缺 emus、Upgrade 语言 `1033` 及缺少新增确认页；不能作为修复包正向验证或实际界面测试。新 Windows [Actions 38121034272](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38121034272) 已开始（run `16`、job `114415633955`），源码 `4966b1f…`、北京时间 15:20:28 启动，job 15:20:31 开始；核对时 run/job 均为 `in_progress`，WiX 安装已成功，Build Release 自 15:21:08 执行中。按用户要求确认开始后停止等待，不安排自动监控；修复包生成、升级/UI 实际表正向核验与包哈希待完成；本轮仅重打 Windows，macOS 前轮成功包保留。安装包只由 Actions 生成，既有 v5 标签/Release 不变。本轮未运行应用、安装器、产品测试或真实认证/模型调用，未本地打包或主动改动用户安装；旧语言包升级、同完整版本新 ProductCode 重建、旧新同时注册的收尾、确认/进度/成功页中文与 DPI、取消/打开、同 MSI 维护及静默/修复/卸载与回退分别待用户验收。

### 前轮：2026-10-11 main 两平台 Actions 打包成功，Windows 升级未通过

前轮完整版本为 `0.4.30-5`，`b05b489` 已包含 NVWA 按需自动续认证实现 `06c8524` 及后续文档交付 `207357b`，并保留此前 Dumpling-MCP、关机和 MSI 成功页改动。该轮 Windows 工作流修复两个 WiX 7 扩展的 EULA 参数，将安装前置到 .NET SDK 后、Rust 编译前；两平台 Actions 已成功，确认原扩展安装失败已解除。Mac 工作流未修改，继续保留 v4 已修复的 DMG 逻辑容量计算、`hdiutil verify` 和清理流程。该轮两份 workflow 经 PyYAML `BaseLoader` 解析、WXS 经 XML 解析通过；已核对唯一 WiX 安装步骤顺序、两个扩展及 MSI build 的 EULA 参数和固定 `7.0.0` 版本。9 个 Windows `pwsh` inline 块用静态占位替代 GitHub 表达式后 AST 解析通过，只解析、不执行工作流命令。这些核对属于该轮输入，不作为本次升级修复的构建证据。

该轮使用 Windows/macOS 的 `workflow_dispatch`，ref 均为 `main`，macOS 的可选 `release_tag` 留空。Windows 的更新元数据生成和 Release 发布要求标签 ref；macOS 的更新元数据生成、Windows 清单等待和 Release 发布均要求非空 `RELEASE_TAG`。因此仅上传 Actions artifacts：Windows MSI/便携 ZIP，macOS DMG/App ZIP，不生成两平台更新 manifest/appcast。不创建 Release、不新建或移动既有标签、不覆盖历史 Release 资产。实际构建提交为 `b05b489003a5710108b1b479ebe4230ba4fe0f7c`，[Windows 38116693075](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38116693075)（run 15、job `114402866456`）和 [macOS 38116694993](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38116694993)（run 19、job `114402872843`）最终均为 `success`。初次核对时两者仍 `in_progress`、按用户要求停止等待，后续本次排障才核对最终结果。

该轮 Windows artifact ID `11694121126` 已下载静态核对：MSI 为 `15,966,208` 字节，便携 ZIP 中 EXE 为 `44,639,232` 字节，完整 SHA-256 与包/程序版本集中登记在 [v5 交付](../releases/v0.4.30-5.md)。这些新功能字符串和元数据证明包的来源，用户从 v4 升级后仍运行 v4，安装升级未通过；Mac 构建成功不代表实机安装或退出/认证已验收。本轮开发方未运行产品或安装测试、不本地打包；同完整版本的 `b05b489` 产物与本次升级修复后的新包必须按 run/提交/哈希区分，不当作旧 v5 标签包。

### 此前：0.4.30-5 Release 已创建，两平台流程失败于不同阶段

基线为唯一 `main` 的 `8d1ccea7…`，包含上一版产品、CI 修复与交付核验文档。原混合工作区先完整快照，逐项比对并确认主线包含后安全对齐，见 [整理记录](../development/repository-cleanup.md)。本版新增 TC-014、普通引用配置、系统保护恢复、各端定向备份及 GUI 操作，不本地生成发布安装包，不覆盖已交付程序或包。

2026-10-10 此前发布阶段新增 Dumpling-MCP 显示偏好、透明图标、工具详情与 Codex 环境名迁移，系统会话查询/结束的独立处理和 Windows MSI 成功页。代码及静态复核已完成；会话结束包含启动线程发布后释放锁再复查关闭标志的并发收尾。**该阶段最终 Windows locked GUI build 通过（22.88 秒、38 条警告），包含该启动握手；独立 EXE 的版本、x64 PE、DLL 导入及复制前后哈希静态核对通过，未运行**。该阶段文件为 `outputs/dumpling-v0.4.30-5-windows-20261010/TianCaiSpaceHub.exe`，61,454,848 字节，SHA-256 `471e14cca4f756e30534661f2768a80a162cc2659e10174242691f6bf3ceb291`；287 个源码文件摘要及完整身份按 [v5 交付](../releases/v0.4.30-5.md) 登记，不复用下一段 auth-expiry 或后续自动续认证结果。MSI 已完成 XML、条件与官方 WiX 源码静态核对，本地未生成或运行新安装包；该次 Windows Actions 随后在 WiX 扩展安装失败，MSI 未生成。普通 ×、系统关机/取消、安装成功页及非提升打开、静默/修复/卸载等实际行为待各自范围验收。全部产品功能以 Windows/macOS 兼容为目标，Mac 标签源码已完成原生双架构编译及包构建，具体成功步骤与最终失败边界见下文，实机验收另行进行。

2026-10-10 此前应用密钥/期限阶段实现保存环境立即保护保存应用密钥、保存状态/引用恢复、替换/空输入复用/取消移除及分步骤 HTTP 401 说明；密码仍登录成功后记住。新增密码闲置/换票固定期限策略、准确 UTC 到期显示与旧保护快照兼容。**该阶段最终 Windows locked GUI build 通过（16.59 秒、38 条警告），auth-expiry EXE 版本/x64 PE/DLL 导入/复制前后哈希静态核对通过、未运行**，独立目录 `outputs/nvwa-v0.4.30-5-windows-auth-expiry-20261010/`，61,003,264 字节，SHA-256 `a9abeb4fe11a7408eea8d1a525cfabcc32472a738f6c7d15452a869fc2c8e2be`。真实验收待用户；未运行测试、Hub/Codex/WorkBuddy/天工/NVWA 或真实认证/MCP/模型/业务，实际期限和 401 根因尚未联调验证，源码/产物身份见 [v5 交付](../releases/v0.4.30-5.md)。

此前默认租户误拒、可理解的登录/检测/预览说明、共享开关保留应用资料及密码/ClientSecret 可见性阶段，最终 Windows locked GUI build 通过（25.52 秒、38 条警告），readable EXE 构建及静态核对通过、未运行，独立目录 `outputs/nvwa-v0.4.30-5-windows-readable-20261010/`。该阶段源码及产物身份保持，不作为本轮应用密钥保存修改的编译或验收证据。

此前认证服务连接名称、新切换默认共享、主区字段及 `?` 帮助阶段，Windows locked GUI build 通过（13.85 秒、38 条既有警告），`outputs/nvwa-v0.4.30-5-windows-auth-service-20261010/` 测试程序静态身份核对通过、未运行；保持原阶段归属，不覆盖之后默认租户/提示/输入及本轮保存修改。

上一阶段已实现单服务地址、个人认证简化、折叠高级、切认证清理、挑战式双因子、一致 profile 刷新保留 GUI 内存秘密及可编辑 MCP `/mcp`；当时 Windows locked GUI 编译及 debug EXE 构建通过（17.55 秒、38 条既有警告），产物静态身份已核对。该构建与 `outputs/nvwa-v0.4.30-5-windows-ui-20261010/` 测试 EXE 保留原阶段归属，不代表本轮名称、共享默认和帮助已编译或验收。

此前 NVWA 首版第二轮 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub` 已通过，27.61 秒、38 条警告；它和后续历史复核/测试 EXE 只属于各自当时源码，不是 2026-10-10 最终修正的编译或验收证据。macOS Keychain 源码/API 已静态核对，原 v5 标签源码和后续 `b05b489` 的 Mac 原生编译、打包均已由各自 Actions 完成；此处旧标签 Mac 包未下载静态核验，安装运行、签名实机效果和功能仍待用户验收，不复用为本次 Windows 升级修复证据。

用户对此前 Windows 本机测试版反馈“可以了”，并明确授权发布 `v0.4.30-5`；这是该次本机试用与可交付的有限反馈，不扩称关机全部场景、Windows MSI/macOS 安装升级或全部 MCP 工具调用均已通过。Release 已创建，ID `408945546`、`draft=false/prerelease=true/Latest=false`，发布时间 `2026-10-10T12:41:18Z`；注释标签 `ee8f03bffa85d25b4fec3c25b54d41e345560c51` 指向源码 `3ea7e003c94b6e3a74606fd2ef9fe3159db15418`。当时按用户要求在开始构建后停止等待，两个 run 仍 `in_progress`、Release 为 0 个附件；这只是当时的核对边界。2026-10-11 已确认最终流程如下，使用同一标签源码，不把后续 `main` 改动回写到该标签：

- [Windows Actions 38052269127](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38052269127)（run 14）：Rust release build 成功，耗时 14 分 31 秒；随后 `Install WiX Toolset` 的扩展安装缺少接受 WiX 7 EULA 参数，报 `WIX7015` 失败。MSI build 未运行，不能记为 Windows 安装包成功。
- [macOS Actions 38052269076](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/38052269076)（run 18）：arm64/x86_64 编译、ad-hoc 签名、DMG 创建、`hdiutil verify` checksum `VALID` 和 `Upload Artifact` 成功；Actions artifact ID `11669903495`，大小 `81,368,459` 字节。唯一失败步骤为 `Verify Windows Update Manifest`，90 次等待仍未取得同版 `latest-windows.json`，随后 `Publish GitHub Release` 跳过；原 Mac DMG 容量修复仍有效，不能将等待失败当作 Mac 编译或 DMG 失败，也不能写成 Release 发布成功。

上述旧 artifact 未下载、产物/签名本机静态核验未执行；此次不会覆盖或冒用它们。安装包仍统一由 Actions 生成，不本地打包，也不创建版本/release 分支；完整身份见 [v5 交付](../releases/v0.4.30-5.md)。macOS 实机、普通/高级界面全部异常、模式清理、保存后继续认证、图形验证码限制/双因子、回调注册、两 token 真实 TTL、原生刷新/信任、目录加载、并发写入、移除/恢复及未知工具结果仍需各自范围的验收。下节保留历史 `v0.4.30-4` 已发布身份和结果。

### 已发布：v0.4.30-4 预发布，两平台包已核验

基线为唯一 `main` 的 `8cfebe6`，产品源码 `7b5dd6e02d135bf1109cab9c5632853728f6a487`（20 个变更文件）已推送；注释标签对象 `e020eda…` 指向该源码，非草稿 Pre-release `Latest=false`，不建版本分支。Windows [37485845155](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/37485845155) 成功；Mac 首次 [37485845411](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/37485845411) 失败于 DMG，工作流修复 `1bd8ffd6…` 后按原标签重建 [37492460126](https://github.com/soupdomplings/TianCaiSpaceHub/actions/runs/37492460126) 成功，运行号 `17`、31 分 4 秒，产品源码仍 `7b5dd6e…`。八项附件已上传/下载并静态核验，Windows EXE/MSI 未签名，Mac universal ad-hoc 且未公证；安装运行与功能验收另列，完整哈希/身份见 [交付记录](../releases/v0.4.30-4.md)。

本版承接此前去除同步 `version == 1.1.1`、固定 renderer JS 文件名与 SHA-256 门槛的修改，改核对已安装天工应用身份、renderer HTML 声明的本地脚本入口和 App/ChatPanel 运行时字段能力；版本变化或重新打包但结构兼容时不再被版本白名单阻止。保留同用户/监听归属、唯一准确页面、精确任务/会话、原生执行/审批/未保存状态和自有回复行来源保护。没有稳定接口且运行时结构不兼容时仍停止页面修改，不能推定所有未来版本均已验收。

组件名称与 Closure/Block 编译布局不再单独决定兼容，完整字段/只读 setup schema 的有效候选仍须唯一；实际写入的 `scenarios`、`messages`、`showWelcome`、`hasOlderMessages` Ref 与实例缓存须可写，纯读 Ref 不额外限制，异步读取后再次核对。这些能力保护阻止未知或只读结构被部分写入，不改变消息保存与执行结果。常规路径尝试显式释放 CDP 对象组；`display` 函数整体超时取消 future 时通过断开 CDP 会话结束本次检查，不宣称显式释放已获确认。

不新增 TOML 或关联文件字段，不迁移天工数据库，不修改安装资源、运行配置、系统环境或持久启动项。回退已发布 `v0.4.30-3` 会恢复固定版本和资源门槛，已经保存的模型、任务和消息保留；退出或回退 Hub 不会取消天工任务。初次使用同步通道仍需从 Hub 启动天工，既有运行中实例不强制重启。

#### 本版 macOS 打包修复与成功重建

首次 DMG 失败时宿主仍有约 43 GiB 空闲，报错来自新镜像内卷容量不足。CI 改按 staging 中常规文件逻辑字节数生成明确 HFS+ 大小：`max(256, ceil(逻辑字节数 × 2 / MiB) + 128)` MiB，忽略 `/Applications` 符号链接，Developer ID 和 ad-hoc 路径复用 builder；创建 UDZO 后执行 `hdiutil verify`。新增可选 `workflow_dispatch.release_tag`，从更新后 `main` 工作流 checkout 既有完整标签源码，核对 Cargo/标签与实际提交；清单和上传绑定该标签，不移标签或替换 Windows 资产。修复提交 `1bd8ffd6a5bae243a3513325fcf23bb4d2c48bce` 已推送，重建 `37492460126` 使用产品源码 `7b5dd6e…`；实际逻辑文件 `88,148,046` 字节、明确容量 `297 MiB`，Actions `hdiutil verify` 的 checksum 为 `VALID`，打包/清单/上传均成功。输入留空的普通分支构建仍只上传 artifact。

回退该 CI 修改可撤销工作流修复，不能重写产品标签或已交付包；再次使用原容量估算可能重现 DMG 失败。发布包仍全部由 Actions 生成，本机不打包、挂载或运行 Mac App。该修复不修改运行配置、桌面安装资源或天工同步协议。

修复前本地 YAML 解析、10 个 run 块 `bash -n` 和 3 个内嵌 Python 语法编译通过，未本地执行工作流命令；实际 Mac 打包/镜像验证来自上述成功 Actions。下载的 App ZIP CRC/结构、plist 品牌与短版本 `0.4.30`/build `17`、完整 `0.4.30-4`、arm64/x86_64 两切片和 ad-hoc 签名结构均通过；实际 codesign 校验来自 Actions，Developer ID/公证跳过。Mac 程序 `84,799,456` 字节、SHA-256 `e90b3ade…`，DMG 本机只核 UDIF 不挂载/解包。八项附件与旧版包核验见交付记录；这些结果不替代实机同步或安装验收。

#### 发布前实现阶段核对（0.4.30-3 调试身份）

发布前实现阶段的 Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-version-independent-sync-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 36 条警告、测试代码 59 条，其中 20 条重复）；同目录/目标 GUI `cargo build --locked` 通过（36 条警告）。四份 renderer 脚本已作语法编译，不执行函数；Rust 格式和 Git 差异空白核对通过。该阶段 272 个指定源码/资源文件的内容指纹为 `ba460beb31e4b8c187e5d0d637e432fe4e2fecc67504e419ff6cdb25bd25a207`，最终编译前后保持一致。独立构建缓存准备时曾因未复制原生品牌库出现 `LNK1181`，补生成库后重建及该阶段最终构建通过，原失败日志保留，不把该缓存问题算作功能验收。

该阶段独立 Windows 调试程序为 `target/tg-version-independent-sync-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,543,616` 字节，SHA-256 `e7b3fba8bfae44da0d5d5ad4bce0bf81fca36f408d2d7931558e97c7d969268d`。PE 身份为 AMD64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，品牌为 `TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-3`。这是发布前功能核对的本地调试 EXE，既不是已发布 `v0.4.30-3` 的 Actions 安装包，也不是本版 `0.4.30-4` 程序；同版号不能代替来源与哈希核对。忽略目录记录为 `.build-tools/tg-version-independent-check-final.log`、`tg-version-independent-build-final.log` 与 `tg-version-independent-build-manifest.json`；此前 `c0952f61…` 调试 EXE 和已下载的 8 个前版 Release 附件均保持不变。

功能已实现，发布前实现阶段完成上述 Windows 必要编译与静态产物核对；本版候选 Windows locked GUI/测试代码编译已通过（31.28 秒，程序 36 条警告、测试代码 59 条，其中 20 条重复），日志 `.build-tools/release-v0.4.30-4-check.log`，只执行 check、不生成或覆盖 debug EXE。本版 272 个指定源码/资源文件指纹为 `46d4b650efd4f6dd158def2f1722243ab4f09315fefb62794a276e584065cec2`，源码提交前 12 份文档 607 个本地文件链接有效；Windows Actions 与 Mac 修复重建的八项包/附件核验通过，不复用旧源码或产物身份。测试夹具和 renderer 函数不执行，未启动应用或真实业务，没有读取用户私有数据库/日志/运行口令或修改运行配置、安装资源、系统环境/关联。两平台实机同步、天工升级/重新打包兼容及未知结构、执行/审批/草稿保护仍待用户验收；不本地生成安装包，不覆盖此前交付 EXE 或旧版 Actions 产物。

### 已发布：v0.4.30-3 预发布

已按用户授权将全部后续本地二开保存于 `90868fa`，推送唯一 `main` 与注释标签 `v0.4.30-3`，并发布非草稿 Pre-release（`Latest=false`），未新建版本分支。Windows/macOS Actions 均成功，4 个安装包及 4 份更新附件已上传、下载并静态核验；完整提交、运行记录、文件大小与哈希见 [发布交付记录](../releases/v0.4.30-3.md)。

Windows EXE/MSI 均为 `NotSigned`，程序、资源和安装显示名称为 `TianCaiSpaceHub`。macOS App 的名称/显示名称/可执行文件均为 `TianCaiSpaceHub`，短版本 `0.4.30`、build `15`，Mach-O 包含 arm64 与 x86_64；ad-hoc 签名及 Actions `codesign` 校验通过，Developer ID 和公证步骤跳过，包未公证。DMG 仅核对下载哈希和 UDIF 尾部，不在本机挂载或解包；包静态核验不等同于安装或运行验证。

本版 Windows locked GUI/测试代码编译通过（普通程序 36 条警告、测试代码 59 条，其中 20 条重复），测试夹具未执行。提交前 271 个指定源码/资源文件指纹及 14 份文档的 598 个有效本地链接见交付记录。用户最后一轮本机测试反馈“目前看着没什么了”并授权发布，仅覆盖实际操作，不推定两平台安装升级、全部交互、异常或隔离均通过。此前 `c0952f61…` EXE 仍为 `0.4.30-2`，下节保留原构建身份，不覆盖或冒充本版包。

升级前核对任务/审批并正常退出旧 Hub。旧天工若已继承 `3847`，需正常退出旧实例一次，再由新版 Hub 启动；后续退出 Hub 只关闭自有后台，不终止天工任务。桌面即时同步仍限定官方 1.1.1 已核验 renderer 与本机通道，微信没有可撤回等待卡，`/wb` 暂不支持外部执行。配置/安装升级身份保持兼容，降级前备份客户端配置、Hub 配置及关联；详见交付记录。

以下为各开发阶段交付时的构建、诊断和用户反馈，原“未发布”/版号保留历史事实，代码已纳入本次预发布。发布安装包全部来自 Actions，开发方未主动启动应用、执行交互测试或真实业务，不扩展 Linux。

### 前阶段：天工退出端口、完整项目目录与临时回复状态

用户已确认前阶段 `tg-approval-ui-fix-20261006`（SHA-256 `71c3043d…`）的审批测试通过，只登记该次实际操作，其他平台及异常、重启、旧卡隔离仍待验收。本轮继续修复三个后续需求：退出 Hub 后保留天工时的监听继承、创建会话目录遗漏桌面手动项目，以及天工准备回复时的临时窗口。

Windows 静态核对发现默认监听及子进程启动存在句柄继承路径，尚未实机确认用户报告时 `3847` 的实际持有者。当前主/兼容回环监听通过不可继承的标准库 socket 创建并清除继承位；天工用 `CreateProcessW(bInheritHandles=FALSE)` 启动，Unicode 环境中替换子进程口令、移除 `ELECTRON_RUN_AS_NODE`，不把口令放进命令行或更改系统环境。GUI 退出先请求自有后台正常关闭、最多等待约 1.5 秒，再只终止该 Hub；恢复流程不再用 `/T` 结束天工进程树。天工任务继续独立运行，不自动抢占或杀死其他端口持有者。入口：[监听](../../src/main.rs)、[专用启动](../../src/gmclaw_runtime/windows_start.rs)、[GUI 生命周期](../../src/gui/daemon.rs)。

新建目录按默认、官方场景 `work_dir`、当前发送者同配置的当前/历史目录合并，包含没有任务的桌面手动项目；菜单读取不创建目录或任务。Windows 路径去重覆盖大小写/分隔符/verbatim/UNC，macOS 保留大小写，实际显示保留原值。完整读取失败明确提示列表不完整并提供本地候选及自定义输入，权限或配置失效不显示旧列表。飞书每页 20 个目录，默认/自定义及跨页已选目录保留；表单使用实际选项 `initial_index` 与输入 `default_value` 恢复草稿，校验表单对象与来源页。企微最多 10 项，完整列表通过共用 8 项文字分页；已有自定义路径不反复提示重输。限制、身份复核和配置兼容见 [项目目录](gmclaw-im.md#在-im-中选择项目目录)，代码：[目录后端](../../src/gmclaw_im/sessions.rs)、[原生项目](../../src/gmclaw_desktop.rs)、[飞书表单](../../src/im/feishu/renderer/threads/create.rs)、[企微卡片](../../src/im/wecom/adapter.rs)。

天工回合独立于 Codex runtime，排队前发送准备状态，执行时更新处理中，完成后同卡替换正式答复并结束生成态。飞书沿用原回复卡片；企微仅有效普通消息回调使用同一 stream 的 `finish=true` 收尾。微信接口没有同卡更新/撤回能力，继续直接发送最终文字，不增加永久等待句。审批、拒绝排队、预检失败、错误、超时或取消均有终态；未知执行不重放。长回复先投递当前可展示全文，再结束原控件；既有 16000 字截断和桌面全文规则保留。展示状态/API 时限、有限原控件收尾更新、微信身份复核及平台不可用边界详见 [临时回复状态](gmclaw-im.md)，代码：[回合展示](../../src/im/core/executor_turn.rs)、[执行](../../src/gmclaw_im.rs)、[出站](../../src/im/core/outbound.rs)。

本轮仍基于唯一 `main` 的 `2e6de88` 后托管 detached 工作区，保留全部前阶段未提交二开，产品 `0.4.30-2` 不提升。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-lifecycle-project-turn-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 已通过（普通程序 36 条警告、测试代码 59 条，其中 20 条重复）；同目录/目标的 GUI `cargo build --locked` 已通过（36 条警告）。新增监听、启动环境、项目目录、分页/草稿和回合收尾夹具只编译，不执行；实机行为待用户验收，macOS 原生构建待 Actions。Rust 格式、Git 差异空白及 EXE 静态身份核对通过，11 份相关文档的 580 个本地文件链接有效。本轮没有启动 Hub/天工/Codex、执行交互测试、真实 IM/模型/Harness/DataServer/CDP 调用，未读取用户会话数据库、记忆、私有日志或真实口令，未改运行配置/安装资源/系统关联，未提交、推送或发布。发布安装包继续由 Windows/macOS Actions 生成。

本轮独立 Windows 调试程序为 `target/tg-lifecycle-project-turn-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,491,904` 字节，SHA-256 `c0952f6132df8a9e51cf0d0cef83291f3d98687de8635a08984bab8cd95468f8`。PE 身份 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略目录记录为 `.build-tools/tg-lifecycle-project-turn-check.log`、`tg-lifecycle-project-turn-build.log`、`tg-lifecycle-project-turn-build-manifest.json`、`tg-lifecycle-project-turn-exe-identity.json` 与 `tg-lifecycle-project-turn-source-inventory.txt`；271 个指定源码/资源文件内容指纹为 `42bc4e43094c1ee3d96c528086a9b8e8371324aa50ded179b563f1cadc29b10c`，编译前快照与最终核对一致。前阶段审批 EXE 不停止或覆盖，哈希仍为 `71c3043d5289b73534dc38bf9e248545eda22202112fdd864530fd9037741d3d`。

升级时先处理或核对当前任务/审批，再正常退出旧 Hub（含托盘）。**旧天工若已继承监听，正常退出该旧天工一次，再打开本轮 Hub 并用按钮启动天工；新代码无法撤销旧进程已有的句柄。** 此后是否能保留天工反复退出/重开 Hub 是本轮待用户验收的行为。回退程序会恢复旧目录来源/等待交互并可能再次出现句柄继承；不删除原生项目、消息或模型，不通过重启声称任务已结束。本轮无新增持久配置或关联字段，临时卡片记录不跨 Hub 重启恢复。

### 前阶段：天工平台审批交互

用户确认前阶段 `fe48829e…` 程序中的天工桌面消息可以更新；这仅登记该次桌面显示操作的有限验收，不扩大为所有平台、历史分页或工具审批验收。本轮按用户要求让天工审批复用各平台现有交互：飞书与企业微信使用批准/拒绝按钮，微信沿用 Codex 的 `/1`、`/2` 选项回复。工具参数完整展示，大卡片先分段全文再发按钮；卡片失败保留旧 `/tg approve/reject <确认码>` 备用操作。天工独立请求与提交路径不进入 Codex 待审批记录；保留发起者、会话、配置、运行身份、15 分钟和未知状态保护。消费前在桌面准备之后再次核对身份与有效期；回执只说明选择并提交处理，不宣称工具已成功。详见 [审批专题](gmclaw-im.md#按当前平台处理审批)。

源码仍是唯一 `main` 基线 `2e6de88` 后的托管 detached 工作区，保留全部前阶段未提交二开，版本仍为 `0.4.30-2`。本轮未提交/推送/发布，不生成本地发布安装包，未修改用户配置、安装资源或系统关联。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-approval-ui-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；同目录/目标 GUI `cargo build --locked` 通过（33 条警告）。Rust 格式、Git 差异空白及 EXE 静态身份核对通过，11 份相关文档的 533 个本地文件链接有效。macOS 原生编译待 GitHub Actions，审批行为待用户验收。新增回调隔离、非法选项、旧卡和全文参数夹具只编译，不执行；本轮没有启动 Hub/天工/Codex、运行交互测试或真实 IM/模型/Harness/DataServer/CDP 调用，也没有读取私有日志、用户会话数据库、记忆或真实运行口令。前阶段只读结构诊断归属下节，不计为本轮执行。

本轮独立调试程序位于 C 盘工作区的 `target/tg-approval-ui-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,186,752` 字节，SHA-256 `71c3043d5289b73534dc38bf9e248545eda22202112fdd864530fd9037741d3d`。PE 身份为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略目录中的记录为 `.build-tools/tg-approval-ui-check.log`、`.build-tools/tg-approval-ui-build.log`、`.build-tools/tg-approval-ui-build-manifest.json`、`.build-tools/tg-approval-ui-exe-identity.json`；269 个指定源码/资源文件的内容指纹为 `f9c5a5dd8ff13d0d7b851720cebf7501d123816a672a22eb5fc14f4c8e785c19`。前阶段 EXE 未停止或覆盖，哈希仍为 `fe48829e66eaca5864153c0dd05e99ac43f4aaafda28624414e431fe629f978f`。

已有待审批任务应先在当前程序处理，再正常退出旧 Hub（含托盘）切到本轮独立程序；天工可保持运行。新触发的审批才产生本轮卡片，Hub 内存中的旧卡/确认码不会随程序升级迁移，不自动续执行。回退 Hub 不修改天工已有消息或权限策略，但恢复旧手动审批交互；切换程序前同样先处理当前待审批任务。所有发布安装包仍通过 Windows/macOS Actions 生成。

### 前阶段：天工会话消息引用作用域修复

用户测试 `9cdc7398…` 前阶段程序，飞书可回答，但天工窗口仍没有消息，状态为“原生视图或闭包字段未通过核对”；该阶段实时同步未通过用户验收。本轮核对官方安装源码并对当前运行窗口进行只读结构诊断，确认 App 的 4 个引用在 `Closure`，ChatPanel 因解构参数而把 11 个消息/状态值放在 `Block`；旧白名单只查 Closure 会漏掉全部会话值。修复分别限定两种视图的真实类别，各最多 8 个候选且完整所需字段必须来自同一作用域，Module/Global/Script 不枚举，null 和原生状态保护不放宽。固定诊断另区分 App/Panel 引用、IPC、缓存/任务身份及数据结构，不输出原始错误或私有内容。默认值和兼容/回退见 [局部同步](gmclaw-im.md#已打开窗口的局部消息同步)。

诊断仅在已核对唯一 `127.0.0.1:18769` 监听、正式天工 EXE、同用户 SID、官方 `1.1.1` 和 renderer 指纹后，读取本机页面列表并使用 CDP Runtime 获取引用与字段类型；未读取消息正文或调用官方 DataServer。实际结果为 App Closure 4 个引用齐全、Panel Closure 缺少 11 个值，Panel Block 包含全部句柄/合法 null，schema 返回 `ready`。该结果证明本机引用能力检查通过，不能替代消息实际更新。没有主动启动 Hub/天工/Codex、执行交互测试/测试夹具、`display-sync.js` 或窗口更新，也没有发起 IM/模型/Harness/DataServer 业务调用；scope 枚举可能让未选择的基础类型授权暂入本机内存，不输出、记录或持久保存，正文/草稿引用不展开。未读取私有日志、数据库或记忆，未改用户运行配置、安装资源或系统关联。

本轮继续使用 C 盘临时 detached checkout，基于唯一 `main` 的 `2e6de88` 并保留全部前阶段二开，产品仍 `0.4.30-2`，没有本轮源码提交/推送、发版或本地发布安装包。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-panel-scope-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；同目录/目标 GUI `cargo build --locked` 通过（33 条警告）。Rust 格式、Git 差异空白、三份脚本语法编译及 EXE 静态身份核对通过，11 份相关文档的 517 个本地文件链接有效。新增两份作用域/固定错误夹具仅编译、未执行；实际运行的只读 schema 核对另如上记录，`display-sync.js` 未执行。macOS 待 GitHub Actions；连续多轮消息即时更新仍待用户验收。

本轮独立调试程序为 C 盘工作区的 `target/tg-panel-scope-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,051,072` 字节，SHA-256 `fe48829e66eaca5864153c0dd05e99ac43f4aaafda28624414e431fe629f978f`。PE 静态身份为 x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`；资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略的本地记录为 `.build-tools/tg-panel-scope-check.log`、`.build-tools/tg-panel-scope-build.log`、`.build-tools/tg-panel-scope-build-manifest.json`、`.build-tools/tg-panel-scope-exe-identity.json`；268 个指定源码/资源文件的内容指纹为 `186233ec75e5d0b46f30a6cb0587b239493bb35948e9c67d4fe4e2481c1c39cb`。只读结构证据 `.build-tools/tg-panel-scope-readonly-diagnosis.json` 仅保存固定检查项、计数和 schema 结果，不保存实际页面 URL、任务/会话 ID、口令、正文或草稿。

原 `tg-window-path-fix-20261006` 程序不停止或覆盖，SHA-256 核对仍为 `9cdc739879d40a2d8611a3b46e8641f9d7dfaeb6bd4fc9e1595698c2ca164edd`；已经从 Hub 启用通道的天工可保持运行。用户正常退出旧 Hub（含托盘），打开本轮新目录程序并恢复原天工会话后继续测试，不需为本次作用域修复再退出天工。回退旧 Hub 不删除已保存消息，但会再次遗漏 Block 中的会话引用；无通道或更早无来源占位的限制保留原阶段归属。

### 前阶段：Windows 天工页面路径误判

用户测试前阶段 `e407305f…` 程序，从 Hub 启动天工后，飞书回复正常，但持续状态为“上次未完成，天工会话窗口尚未就绪”，桌面消息仍不更新。该阶段同步未通过用户验收。已静态核对确定原因：预期 ASAR 页面路径混合使用正/反斜杠，而 Windows URL 转路径使用反斜杠，按字符串比较会拒绝同一页面。当前逐段构造路径，并比较完整 Windows 路径组件，保留 ASCII 大小写兼容；页面未出现、地址不匹配、多匹配及标识异常分别显示固定脱敏原因。限定安装资源/页面、监听归属、Vue schema、原生未保存/运行/审批和 Hub 来源保护继续生效。实现、兼容及回退见 [局部同步](gmclaw-im.md#已打开窗口的局部消息同步)。

本轮继续在同一 C 盘临时 detached checkout 开发，基线为 `main` 的 `2e6de88`，承接全部未提交二开。产品仍 `0.4.30-2`，不新增版本分支，没有本轮源码提交/推送、发版或本地发布安装包。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-window-path-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；同目录/目标 GUI `cargo build --locked` 通过（33 条警告）。Rust 格式、Git 差异空白、三份展示脚本语法编译及 EXE 静态身份核对通过，相关 11 份文档的 511 个本地文件链接有效。两个 Windows 路径回归夹具仅编译、不执行；macOS 待 GitHub Actions，实际 CDP 页面连接及连续多轮即时更新仍待用户验收。没有运行应用、测试夹具或真实 HTTP/IM/模型/Harness/DataServer/CDP 调用，没有读取真实运行口令、私有日志、会话数据库或记忆，没有修改运行配置、安装资源或系统关联。

本轮独立调试程序为 C 盘工作区的 `target/tg-window-path-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,042,368` 字节，SHA-256 `9cdc739879d40a2d8611a3b46e8641f9d7dfaeb6bd4fc9e1595698c2ca164edd`。PE 静态身份为 x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`；资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略目录的记录为 `.build-tools/tg-window-path-check.log`、`.build-tools/tg-window-path-build.log`、`.build-tools/tg-window-path-build-manifest.json`、`.build-tools/tg-window-path-exe-identity.json`；268 个指定源码/资源文件的内容指纹为 `a581ddf6d8a9a285b3da209159a168c2bd939091c148c511cf836d5ad960d967`，不包含用户数据。

前阶段 `tg-live-sync-fix-20261006` 程序不停止或覆盖，核对 SHA-256 仍为 `e407305fd362cb52a52b54a002dbd7f62dc83e6842beb67fbefd15021da28437`。已经从 Hub 启用同步通道的天工可保持运行；用户正常退出旧 Hub（含托盘），打开本轮新目录程序后，恢复原天工会话或新保存消息即可重新排队展示，本次路径修复不要求再次退出天工。未带通道的手动实例首次仍需正常退出后从 Hub 启动；更早无来源占位需正常重新读取的规则保留原阶段边界。回退到前阶段 Hub 不修改官方消息，但 Windows 页面误判可能重新出现，不自动关闭桌面或重放任务。

### 前阶段：占位消息持续卡住与同步状态

用户在 `8b3c8a30…` 前阶段程序中从 Hub 启动天工，飞书连续收到完整回复，但天工窗口仅保留第一轮占位，只有重启后显示新内容。该反馈确认本次 Hub 启动操作可完成，不表示前阶段窗口同步通过。此次修复在途刷新与新消息覆盖时丢失 Hub 回复行来源的确定路径，独立 128 键/每键 128 个 ID 缓存保留来源，会话关联按精确任务、会话与记忆身份持久记录这些 ID；旧缓存不猜来源，实际原生未保存/执行/审批仍保护，执行与展示重试分开。

启动检查加入只读 ref/schema 能力核对，限定同一已核对版本资源和本机身份；不再仅依据可列出 CDP 页面宣称能够刷新，闭包枚举按所需字段而非唯一名称查找。启动按钮下方新增持续“桌面对话同步”状态，概览同时带最近结果，30 秒内区分准备与实际更新、暂缓原因和失败，过期不把历史成功当作当前状态。没有 GUI 主线程新增网络操作或模型重放。默认限制、关联兼容和回退见 [局部同步](gmclaw-im.md#已打开窗口的局部消息同步)。

本轮在同一 C 盘临时 detached checkout 开发，基于唯一 `main` 的 `2e6de88` 并保留全部前阶段未提交二开。版本仍 `0.4.30-2`，没有本轮源码提交/推送、版本发布或本地发布安装包。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-live-sync-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；同目录/目标 GUI `cargo build --locked` 通过（33 条警告）。Rust 格式、Git 差异空白、三份展示脚本的语法编译及 EXE 静态身份核对通过；脚本函数和测试夹具未执行。macOS 原生构建待 GitHub Actions，实际连续多轮窗口同步待用户验收。

本轮独立调试程序位于 C 盘工作区的 `target/tg-live-sync-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `58,031,616` 字节，SHA-256 `e407305fd362cb52a52b54a002dbd7f62dc83e6842beb67fbefd15021da28437`。PE 静态身份为 x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`；资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略目录中的构建与核对记录为 `.build-tools/tg-live-sync-check.log`、`.build-tools/tg-live-sync-build.log`、`.build-tools/tg-live-sync-build-manifest.json`、`.build-tools/tg-live-sync-exe-identity.json`；268 个指定源码/资源文件的内容指纹为 `58b6657be2ec6021b0c3dee4f6df335d23cd4b66512aa5576046f76121e0d660`，不包含用户配置或私有数据。相关 11 份文档的本地文件链接均有效，最终数量见该清单。

未运行应用、测试夹具或真实 HTTP/IM/模型/Harness/DataServer/CDP 请求，不读用户真实运行口令、私有日志、会话数据库或记忆，不改运行配置、安装资源或系统关联。前阶段 C 盘 `tg-launch-display-fix-20261006` 程序不停止或覆盖，SHA-256 仍为 `8b3c8a309b24c7356ac510afc4dc12b4199f8b36314a004d9df026ef6e7f2ad4`；其窗口同步用户反馈失败，不能作为本轮通过证据。本次更换后需正常退出旧 Hub（含托盘）和天工一次，清除旧版未登记来源的占位，再从新版 Hub 打开天工测试连续对话，后续每轮对话不要求重启。

### 前阶段：安装发现、IM 提示与局部桌面同步

2026-10-06 用户确认 WorkBuddy 启动按钮可用，飞书可选择天工历史并继续对话；这些反馈只覆盖当次操作。同时报告天工启动误报未安装、每轮额外发送固定等待句以及桌面已打开窗口不显示后续 IM 消息。本轮修复卸载注册表只有图标路径时的安装发现，继续保留正式程序及资源检查；删除普通消息无条件等待回复，队列满、超时、审批及错误仍明确反馈。此前原生 `1000` 步、残留 `processing`、后台重连、真实任务/消息及全部本地二开保留。

天工 1.1.1 原生窗口缓存不会因持久保存自动重新读取。新增限定版本/完整 renderer 资源指纹的局部展示适配，显式新启动附加固定 `127.0.0.1:18769` 通道，并核对监听的正式程序、同用户与精确页面。首次手动启动实例需要用户正常退出后从 Hub 打开一次，以后不需逐轮重启；已有实例不会被强行关闭。成功恢复或消息保存后只排队真实任务/会话及少量 Hub 回复行身份，展示失败独立于执行；原生执行、审批、历史加载、未保存及读取期间变动延后，不重放任务。局部更新保留输入草稿、附件、模型、当前选择及已加载历史；不改天工安装资源或持久启动配置。实现、临时内存凭据边界、默认限制与回滚见 [局部同步](gmclaw-im.md#已打开窗口的局部消息同步)。

本轮源码位于 Codex 托管的临时 detached checkout `C:\Users\Administrator\.codex\worktrees\c71f\tiancaispace-hub`，来自唯一主分支 `main` 的 `2e6de88`，承接原 `D:\traeworkspace\tiancaispace-hub` 全部此前未提交二开；该临时工作树不是产品版本分支。产品仍 `0.4.30-2`，本轮没有提交/推送/发布或本地发布安装包。Windows GUI/测试代码 `cargo check --locked --target-dir target/tg-launch-display-fix-20261006 --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；同目标/目录 GUI `cargo build --locked` 通过（33 条警告）。Rust 格式、Git 差异空白、两个展示脚本的语法编译及程序静态身份通过，11 份相关文档的 491 个本地文件链接有效。没有执行测试夹具或脚本函数，实机显示和启动修复待用户验收，macOS 原生构建及相同 renderer 指纹适配待 GitHub Actions/实机。开发方未启动应用、执行测试或真实 HTTP/IM/模型/Harness/DataServer/CDP 调用，未读取用户真实授权、私有日志、会话数据库或记忆，不改运行配置、安装资源或系统关联。

本轮独立程序位于此 C 盘工作区的 `target/tg-launch-display-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `57,947,136` 字节，SHA-256 `8b3c8a309b24c7356ac510afc4dc12b4199f8b36314a004d9df026ef6e7f2ad4`。PE 静态身份为 x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，资源 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。忽略的本地核对记录为 `.build-tools/tg-launch-display-check.log`、`.build-tools/tg-launch-display-build.log`、`.build-tools/tg-launch-display-build-manifest.json`；清单记录 267 个指定源码/资源文件的内容指纹 `8bc2dfbfa81e7c50077358206f8a0c2960ed795d87a19eb015e61c45350c9c10`。原 D 盘前阶段 `tg-steps-launch-fix-20261006` 程序未停止或覆盖，哈希仍为下段 `045b4b3e…`。测试时先正常退出旧 Hub（含托盘），打开本轮程序；首次要即时同步窗口，正常退出已有天工，再从 Hub 点击启动，后续每轮对话不要求重启。

### 前阶段：原生步数兼容与桌面启动入口

2026-10-06 用户反馈飞书恢复仍提示“原会话执行步数无效，未恢复”。只读核对天工 1.1.1 安装源码确认桌面正常请求提交 `max_steps=1000`，旧 Hub 把新建配置上限 `200` 套用于原生历史；恢复、元数据登记及实际请求现共用 `1–1000` 兼容边界并保留原值。Hub 新建默认 `30`、范围 `1–200` 不变。Codex 归到 AI Gateway 的会话管理只改其 `model_provider`，与天工恢复无关。所有原状态/审批、模型、目录、记忆和发送者保护保留，既有自动重连、桌面正文、上下游流式日志和其他本地二开保持；实现与回退见 [步数兼容](gmclaw-im.md#原生会话执行步数兼容)。

本轮两个显式启动按钮已实现；天工仅准备连接配置并启动/复用，WorkBuddy 仅启动桌面，两者不改 IM 选择或执行任务。源码为唯一 `main` 提交 `2e6de88` 后未提交工作区，版本仍 `0.4.30-2`；无本轮推送/发布或本地发布安装包。Windows GUI/测试代码编译检查通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；现有夹具补充 `1000` 步元数据/请求原值与无效步数拒绝，仅编译未执行。Windows 独立调试构建通过（33 条警告），格式/差异和 EXE 静态身份核对通过，11 份相关文档的 469 个本地文件链接有效；macOS 原生构建待 GitHub Actions，恢复、继续对话及两个启动按钮待用户验收。

本轮调试程序为 `target/tg-steps-launch-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `57,590,272` 字节，SHA-256 `045b4b3e875e333b495d885eb72c4d4b7c385fbeb597aedb85595f85838069f5`。PE 为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，实际资源为 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。必要编译使用 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 和 `cargo build --locked --target-dir target/tg-steps-launch-fix-20261006 --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub`。忽略目录中的记录为 `.build-tools/tg-steps-launch-check.log`、`.build-tools/tg-steps-launch-build.log`、`.build-tools/tg-steps-launch-build-manifest.json`，清单包含 264 个源码/资源文件的内容指纹。前阶段程序仍为下文 `d0ab334b…` 哈希，未停止或覆盖；用户正常退出旧 Hub（含托盘）后可从新目录打开，天工可以保持运行。

本轮仅静态阅读源码、安装元数据与文件属性，执行必要编译和文档核对；未启动应用、执行测试、读取真实运行口令/私有日志/用户会话数据库或记忆，也未发起实际 HTTP/IM/模型/Harness/DataServer 请求。新编译目录为 `target/tg-steps-launch-fix-20261006`，不停止或覆盖用户正在使用的前阶段程序，不改运行配置/安装资源或系统关联。上一阶段用户只确认自动连接成功，随后两次历史恢复报错，不登记本次恢复为已验收。

### 前阶段：历史状态修复

2026-10-06 本轮修复点击历史会话误报“天工会话正在执行或等待审批”。静态核对官方 1.1.1 安装源码确认：桌面收到 `over` 主动中止流，可能让 Harness 的持久状态残留 `processing`。恢复和普通执行前共用最新轮次结束判断：核对真实行 ID、完整 `harness_sidecar user→over`、无本轮未处理确认、明确事件数量，残留 `processing` 另核对时间、轮次身份和至少间隔 1 秒的稳定元数据/事件双读。实际运行、待审批、没有完整终态或 Hub 已标记未知的会话仍拒绝；不回写天工状态或重放任务。官方没有原子的每会话执行查询，双读核对不能锁住用户后续在桌面发起的任务。实现、兼容和回滚见 [恢复状态判断](gmclaw-im.md#恢复时的状态判断)。

用户本次确认前阶段程序确实自动连接；仅登记这一场景的有限验收，历史恢复修复、工具审批、模型调用及桌面显示仍待用户验收。本轮保留自动重连、真实任务/对话、完整历史、精确模型、原生记忆、占用保护和全部此前本地二开。源码为唯一 `main` 提交 `2e6de88` 后未提交工作区，版本仍为 `0.4.30-2`。Windows x64 GUI/测试代码编译检查通过（普通程序 33 条警告、测试代码 57 条，其中 18 条重复）；五个新的恢复边界夹具仅编译，未运行。同目标独立 GUI 调试构建通过（33 条警告），EXE 静态身份核对通过；macOS 原生构建待 Actions，本轮未提交/推送/发布或生成本地发布安装包。

本轮开发只读取官方安装源码和项目文件，未启动应用、执行测试或发起实际 HTTP/IM/模型/Harness/DataServer 请求；未读取真实运行口令、私有日志、用户会话数据库或记忆文件，不改用户运行配置和天工安装资源。新编译目录为 `target/tg-history-recovery-fix-20261006`，不停止或覆盖用户当前运行的前阶段 EXE。

本轮独立调试程序为 `target/tg-history-recovery-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `57,408,000` 字节，SHA-256 `d0ab334b3c60034fb03a55157f94c47834333e60d839365f0484b74c68ad030e`。PE 静态核对为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，实际版本资源为 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。使用 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 与 `cargo build --locked --target-dir target/tg-history-recovery-fix-20261006 --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub` 完成必要编译。格式与差异空白核对通过，11 份相关文档的 446 个本地文件链接有效。忽略目录中的核对记录为 `.build-tools/tg-history-recovery-check.log`、`.build-tools/tg-history-recovery-build.log`、`.build-tools/tg-history-recovery-build-manifest.json`；清单记录 263 个源码/资源文件的内容指纹。旧版 EXE 的 SHA-256 仍为下段 `c89da7c0…`，没有被本轮编译覆盖。用户正常退出旧 Hub 后可从本轮目录打开新版，天工可以保持运行；程序未由开发方启动或安装。

以下 2026-10-06“自动重连、真实桌面任务与全场景恢复”记录属于前阶段，不替代本轮历史状态修复验证。该阶段修复天工重启后自动连接、IM 真实桌面任务与消息保存，以及恢复全部桌面场景任务。启用后每 5 秒后台检查并核验同用户官方天工的新运行授权，不需再次 `/tg` 授权；后台不启动桌面或重放任务。新建/恢复沿用原平台会话界面，使用天工原生记忆身份，并将用户文字、答复和审批提示保存到真实任务。恢复保留目录与模型，运行/审批/未知状态继续保护；`/gpt` 释放占用、保留当前会话，再 `/tg` 返回时重新核对占用。此前手动实例直连、模型概览绿色状态、上下游流式日志和全部本地二开保留。实现细节、默认值、持久关联及回滚见 [天工外部消息](gmclaw-im.md)。

该阶段源码为唯一 `main` 提交 `2e6de88` 后包含全部前轮二开的未提交工作区，版本仍为 `0.4.30-2`。Windows x64 GUI/测试代码 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 34 条警告、测试代码 58 条，其中 19 条重复），同目标 GUI 调试 `cargo build --locked --target-dir target/tg-desktop-sessions-20261006 --target x86_64-pc-windows-msvc --features gui --bin TianCaiSpaceHub` 通过（34 条警告）。测试夹具仅编译未执行；未启动应用、发起实际 HTTP/IM/模型/Harness/DataServer 调用或读取用户真实口令/会话正文；不改用户运行配置和天工安装资源。macOS 原生构建待 GitHub Actions，该阶段尚未提交、推送、发布或生成本地发布安装包；后续有限用户验收如本节前文。

本轮独立调试程序为 `target/tg-desktop-sessions-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `57,395,200` 字节，SHA-256 `c89da7c0d46ab198d723a4f46dd08ec19e5f94e9463cd5776d44227125b454b5`。PE 静态核对为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，实际资源为 `ProductName=TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。格式与差异空白检查通过，11 份相关文档的 436 个本地文件链接有效。日志与源码/产物身份清单为 `.build-tools/tg-desktop-sessions-check.log`、`.build-tools/tg-desktop-sessions-build.log`、`.build-tools/tg-desktop-sessions-build-manifest.json`；清单记录 263 个源码/资源文件的内容指纹，均为忽略的本地记录。前阶段正在使用的 EXE 未停止或覆盖，其 SHA-256 仍与下段一致。新版未安装或运行；用户测试时正常退出旧 Hub 后从本轮目录打开，天工可保持运行。

天工 1.1.1 官方接口支持任务/正文持久保存，但没有外部 renderer 热刷新接口；已打开的天工窗口可能要自身刷新或重新打开后才显示新增内容，不能将数据保存宣称为即时显示。旧版只在 Hub 内存中的会话及没有 `task_messages` 的旧正文无法本轮补造。本轮未改写天工安装包来强制刷新，也不扫描用户私有日志拼接旧历史。

以下 2026-10-06“已有实例接入、连接等待与模型状态修复”记录属于前阶段，不替代本轮自动重连与桌面会话验证。该阶段修复手动打开天工后 `/tg` 接入、启动/退出等待、上下游流式日志及天工模型绿色连接状态。显式接入仅在核验同用户、安装、进程与参数身份后使用临时运行授权，授权不写配置；保留共用会话流程、逐会话目录/模型及此前二开。源码基于 `main` 提交 `2e6de88` 后未提交工作区，产品版本仍为 `0.4.30-2`。Windows GUI/测试代码编译、调试构建与 EXE 静态核对通过。测试夹具仅编译未执行；未启动客户端或发起真实模型、IM、Harness 调用，不读取真实运行口令、不改用户运行配置。macOS 待 Actions 原生构建；不生成本地发布安装包，不发布，功能待用户验收。

该阶段 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub` 通过（普通程序 29 条警告、测试代码 54 条，其中 15 条重复），同目标 GUI 调试 `cargo build --target-dir target/tg-connection-fix-20261006` 通过（29 条警告）；未执行测试。该阶段调试程序为 `target/tg-connection-fix-20261006/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `56,657,408` 字节，SHA-256 `69ba2043fed9f3faa723f745c802d4ac8b635ad13ed8c54e3538e8155c13cc32`。PE 静态核对为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，产品名 `TianCaiSpaceHub`、原始文件名 `TianCaiSpaceHub.exe`、版本 `0.4.30-2`。该阶段使用独立构建目录，未停止或覆盖当时运行的旧调试 EXE；新程序未安装或运行。日志与源码/产物身份清单为 `.build-tools/tg-connection-fix-check.log`、`.build-tools/tg-connection-fix-build.log`、`.build-tools/tg-connection-fix-build-manifest.json`，保留原阶段归属。格式、差异空白与文档本地链接的核对结果见该阶段清单；已发布包未被替换。

以下 2026-10-04 共用会话流程记录属于上一阶段，不能替代本轮连接修复验证。该阶段将天工改为复用 Codex 的各平台会话流程、卡片与菜单，由共用后端提供各执行端的目录、模型、新建和恢复操作；移除天工专有文字目录菜单及额外确认规则。基于同一 `main` 提交后的未提交工作区，产品版本 `0.4.30-2`；Windows 编译与静态核对通过，功能待用户验收。测试夹具未执行，也未主动启动客户端、真实模型或 IM 调用。

该阶段最终编译包含恢复/提交前模型存在性复核及企业微信共用多模型分页选择回显修复。GUI/测试代码 `cargo check` 通过（53 条警告），GUI 调试 `cargo build` 通过（28 条警告）；未执行测试。当时程序为 `target/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `56,412,160` 字节，SHA-256 `fc7e6843b4e9bf5192c7ae40cdf99c717fe700d467b0e9c776c36e7e538c037a`。PE 静态核对为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，产品名 `TianCaiSpaceHub`、原始文件名 `TianCaiSpaceHub.exe`、版本 `0.4.30-2`。格式和差异空白检查通过，9 份相关文档的 363 个本地文件链接无失效。日志与源码/产物身份清单为 `.build-tools/shared-session-flow-check.log`、`.build-tools/shared-session-flow-build.log`、`.build-tools/shared-session-flow-build-manifest.json`，保留历史归属。

以下“IM 直接接入、移除桥接表单、天工独立文字目录菜单”记录属于上一阶段。独立菜单已由本轮共有流程替换，旧 `/y` 操作与产物哈希不作为本轮操作或验证。

上一阶段移除天工 IM 桥接表单，新增 `/tg` 自动接入与 IM 逐会话项目目录选择/确认创建，承接 `main` 提交 `2e6de88` 后未提交二开。该阶段 Windows GUI/测试代码编译、调试构建及 EXE 静态核对通过，功能未验收；未执行测试、真实客户端、模型或 IM 调用，不改用户运行配置。

该阶段必要编译使用 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub`（53 条警告）以及同目标 GUI 调试 `cargo build`（28 条警告），均通过；测试夹具只编译未执行。当时调试程序为 `target/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `56,274,432` 字节，SHA-256 `cd3b20d42fddbd9ad47d469657771bcf6029826ac34425d0d5ad2f7823178796`。静态核对为 Windows x64 `0x8664` / PE32+ `0x020b` / GUI subsystem `2`，产品名 `TianCaiSpaceHub`，原始文件名 `TianCaiSpaceHub.exe`，版本 `0.4.30-2`。日志与清单为 `.build-tools/im-project-flow-check.log`、`.build-tools/im-project-flow-build.log`、`.build-tools/im-project-flow-build-manifest.json`。当时核对 9 份相关文档的 342 个本地文件链接，无失效链接；未运行客户端或生成发布安装包。

以下自动授权按钮与概览记录属于上一阶段；当前 GUI 已移除按钮，不能按该阶段操作流程使用本轮程序。

上一阶段新增天工自动授权、显式启动与页签概览，基于 `main` 提交 `2e6de88` 后的本地未提交工作区，Windows GUI/测试代码编译和调试构建通过，EXE 版本资源、PE 与哈希已静态核对。Windows/macOS 均有平台实现；macOS 新增原生构建待 GitHub Actions，功能和实机行为待用户验收，不新增 Linux。未启动客户端或发起真实模型/工具调用，不改用户安装、运行配置或系统关联，不生成本地发布安装包。

该阶段通过 `cargo check --locked --target x86_64-pc-windows-msvc --features gui --tests --bin TianCaiSpaceHub`（53 条警告）及同目标 GUI 调试 `cargo build`（28 条警告）；测试代码仅编译，未执行。该阶段调试 EXE 为 `target/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `56,128,512` 字节，SHA-256 `e7e3b5201980d02318fcf70a4aea72a8666ca4b34102023a4db146fd763535bb`。PE 静态核对为 x64 `0x8664`、PE32+ `0x020b`、GUI subsystem `2`；产品名与原始文件名为 `TianCaiSpaceHub` / `TianCaiSpaceHub.exe`，版本仍为 `0.4.30-2`。本地日志和清单位于 `.build-tools/auto-connect-overview-check.log`、`.build-tools/auto-connect-overview-build.log`、`.build-tools/auto-connect-overview-build-manifest.json`，不入仓库；程序未安装或运行，本轮尚未发布。

以下为上一阶段统一命名的构建记录，尚未发布，不能作为本轮自动连接和概览的验证：Windows x64 GUI 与测试代码编译检查通过（54 条既有警告），GUI 调试构建通过；未执行测试或启动程序。该阶段包含同轮 IM 短指令修改。

改名前调试输出经未运行检查与哈希核对后归档到 `.build-tools/legacy-debug-before-brand-rename/`，当前调试输出目录仅保留新名 EXE。历史已发布包、下载文件及用户安装的旧程序未被移动或替换，旧产物身份见 [IM 验证记录](gmclaw-im.md#验证状态)。

统一命名阶段的本地调试文件：`target/x86_64-pc-windows-msvc/debug/TianCaiSpaceHub.exe`，大小 `55,794,176` 字节，SHA-256 为 `df2b7333a533e688db7631ff7880e416a88b73ba85b2c1c56aae32bbf91cd78a`。PE 静态核对为 x64（`0x8664`）、PE32+（`0x020b`）、Windows GUI subsystem（`2`）；实际版本资源 `ProductName` 和 `FileDescription` 均为 `TianCaiSpaceHub`、`OriginalFilename=TianCaiSpaceHub.exe`、`FileVersion=0.4.30-2`。本地日志与清单为 `.build-tools/brand-name-check.log`、`.build-tools/brand-name-build.log`、`.build-tools/brand-name-build-manifest.json`，属于忽略的本地构建记录。共享 EXE 路径会被后续构建覆盖，须按哈希区分阶段；此前 IM 专题中的旧名构建同样保留原归属。

`0.4.29-2` 首批本地 MSI/ZIP 保留原样；GitHub 交付采用按提交源码重新打包的 Windows 预发布产物，见 [版本交付说明](../releases/v0.4.29-2.md)。后续 Windows 本地包及用户反馈见 [导入专题](../hub-external-import.md)。`0.4.29-5` 当时补齐 macOS 网页接入代码，但未完成 Mac 包；该实现已随本次 `0.4.30-2` 的 macOS universal 包构建发布，原生交互仍待用户验收。

`0.4.30-1` 的 Windows 编译记录属于前轮整合版本；`0.4.30-2` 已由 GitHub Actions 成功构建并预发布 Windows x64 MSI/ZIP 和 macOS universal DMG/App ZIP，具体签名与哈希见 [交付记录](../releases/v0.4.30-2.md)。Windows 包未签名，macOS 为 ad-hoc 签名且未公证。功能测试、桌面交互和安装升级仍待用户验收，构建成功不代表这些项目通过。本轮不修改用户运行中的 Hub 配置、协议关联或已交付包。
