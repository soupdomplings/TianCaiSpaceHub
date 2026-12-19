# Codex「无法加载组织设置」诊断与启动修复

V1.0.89 [麒麟 V10 与统信 UOS V20 桌面版](kylin-uos.md)仅提供共用本地配置的 Codex CLI、编辑器模型接入与配置恢复。接入状态按模型提供商、配置和本地认证判断，不要求桌面环境注入或远控开关，不提供以下桌面增强启动和历史修复入口。实现见 [Codex 配置](../../src/codex_app_config.rs)。

维护日期：2026-10-20。适用开发基线：`v0.4.30-7`、唯一 `main`，关联 TC-007。

实现状态：v0.4.30-7 将“无法加载组织设置 / 启动失败”拆成独立的程序路径与状态库检查。即使没有迁移冲突，也可重新绑定当前安装包的 `CODEX_CLI_PATH`；状态库只有确认已支持冲突才修复。入口为 **ChatGPT(Codex) 接入 → 本地配置 → 检查与修复**，Hub 保持运行，打开只检查，写入前要求退出 ChatGPT/Codex。完整分类和历史记录恢复见 [修复中心](codex-repair-center.md)，本轮包与验证见 [v7 交付](../releases/v0.4.30-7.md)。v6 的分类窗口交付保留在 [v6 记录](../releases/v0.4.30-6.md)，v5 的源码/Actions 身份见 [v5 记录](../releases/v0.4.30-5.md)。

## 增强启动与 Persistent mode（V1.0.73）

完全退出 ChatGPT / Codex，确认 Hub 的模型列表已保存支持持续模式的模型，再点「增强启动」。选中 GPT-6.3 Astra 后，可在推理滑杆旁点 `∞` 使用持续模式。若此前自选过推理档位，先在客户端「设置 → 通用 → Persistent mode」确认是否开启。实际可用性还取决于模型和渠道，参见[动态模型](../dynamic-codex-models.zh-CN.md)及[官方使用说明](https://learn.chatgpt.com/docs/long-running-work?surface=app)。

初始化配置和「检查与修复」中的模型修复在没有原档位列表时，给 `desktop.enabled-reasoning-efforts` 增加 `persistent` 选项，保留原有 Max、Ultra 支持。Hub 不设置 `features.persistent_mode`，也不把 `model_reasoning_effort` 改为持续模式。已有自定义列表不自动补入 `persistent`。

旧版升级时，仅对已初始化、使用受管 `ai-gateway`、原先没有用户档位列表，且备份记录与磁盘均仍为旧版默认六档的配置，在更新配置或增强启动时补入 `persistent` 并清除旧模型缓存。若增强启动发现需要迁移而客户端仍在运行，先提示退出。后续正常启动不重复清缓存。手动关闭后仍保留选择；「恢复配置」只在档位与 Hub 最近写入的值相符时恢复原值，原先没有则移除该键。

维护入口：[初始化、升级和还原](../../src/codex_app_config.rs) · [模型修复](../../src/codex_repair_center.rs)。离线用例覆盖旧版升级、重复启动、关闭与恢复，客户端原生开关和渠道实际响应待实机验收。

## Hub 启动时同步 ChatGPT 地址

从 V1.0.72 起，Hub 启动时按当前 ChatGPT / Codex 配置目录的初始化状态处理 `CODEX_API_BASE_URL`。完成「初始化 Codex 配置」后使用 Hub 的 `/api` 地址，默认是 `http://127.0.0.1:3847/api`。从未初始化或已经「恢复配置」时，Hub 自动撤回旧的地址设置。Windows 处理当前用户的环境变量，macOS 处理当前登录会话的环境变量。

Hub 改写地址前备份原值。「恢复配置」和未初始化时的启动检查共用同一恢复规则。当前值仍是 Hub 写入的地址时，有原值就还原，原先没有就移除。旧版未保存原值时，Hub 会移除识别到的本地地址，包括默认 `3847` 端口及当前 Hub 地址。用户另设的其他地址会保留。启动日志记录设置、还原、移除或保留的结果。

初始化状态沿用原受管备份。旧版备份没有状态字段时，Hub 根据备份和本地认证识别是否完成过接入。地址原值保存在当前用户的 Hub 数据目录下 `backups/codex-api-base-url.json`。环境更新后，已经打开的 ChatGPT 要完全退出再打开才能读取新值。回退到 V1.0.71 会失去启动时的自动撤回。 [地址备份和恢复代码](../../src/codex_app_config/api_base.rs) · [V1.0.72 交付记录](../releases/v1.0.72.md)

## Windows 增强启动中的「完全退出 ChatGPT」（V1.0.65）

在「增强启动」检测到 ChatGPT 已经运行，或等待本地 CDP 端口 30 秒超时时，可以选择「完全退出 ChatGPT」。先保存手头的工作。确认后 Hub 请求当前 Windows 登录会话中的 ChatGPT 桌面客户端退出，必要时结束本次操作识别出的剩余客户端进程。退出完成后 ChatGPT 保持关闭，用户可自行决定何时再启动。

窗口消失后，Hub 会再次核对后台进程。只有确认客户端已经退出，页面才显示成功。若仍有进程或无法核实，提示里会保留诊断编号。通过「更多 → 帮助 → 导出连接诊断…」可取得同次操作的记录。诊断 ZIP 沿用已有的 `logs/codexhub-client-restart.log` 文件名。

本批 6 项 Windows 离线用例已通过，覆盖后台进程身份、退出顺序、两次进程检查、期间重新打开或无法核实的情况、按钮状态与诊断编号。真实退出效果待 Windows 实机验收。

## 历史行为：Windows 增强启动中重启 ChatGPT（V1.0.63）

在 Hub 点「增强启动」，如果 ChatGPT 已在后台运行，或启动后提示「Codex App 未在 30 秒内开放本地 CDP 端口」，可以在当前提示中选择「重启 ChatGPT」。确认前请先保存手头的内容，正在生成或执行的任务可能中断。

确认后 Hub 尝试退出当前 Windows 用户的桌面客户端，再通过系统注册的入口普通启动 ChatGPT。此操作用于恢复桌面界面，增强功能需另行启动。关闭或取消提示会保留当时的客户端状态。无需更改配置，旧版 Hub 可继续使用原有手动退出流程。[Windows 定向检查与验收](../releases/v1.0.63.md)

**重启后仍看不到界面时**，记下 Hub 显示的 8 位诊断编号，在「更多 → 帮助 → 导出连接诊断…」保存 ZIP。反馈时附上编号，并说明看到了空白窗口，还是任务栏上一直没有窗口。即使只打开了重启提示随后取消，也可以导出当时的观察结果。

GUI 默认把此次提示的原因、用户选择、识别到的进程和主窗口数量写入 `logs/codexhub-client-restart.log`。确认重启后，同一编号还会关联退出请求、必要时的强制退出、系统启动请求和窗口结果。可区分仅有进程、隐藏、最小化、屏幕外、未响应、可见但在后台、已在前台等情况。窗口到了前台后，聊天内容是否显示由用户核对。Hub 不采集窗口标题、截图或聊天正文。

V1.0.63 的 9 项 Windows 定向离线用例已通过，覆盖超时识别、重启选择与结果提示、进程身份、退出顺序、窗口分类、日志落盘和诊断 ZIP。实际出现故障的电脑上，系统能否显示窗口和聊天内容仍待验收。

## 原因与证据范围

「无法加载组织设置」是桌面初始化失败后的上层提示，单凭这句话不能判断网络、账号或数据库哪个出错。本次 macOS 用户反馈：保留旧状态库时失败，换成新用户目录或只放配置、认证文件可启动；仅放回旧 `state_5.sqlite` 又出现 `failed to initialize sqlite state runtime`。删除该库后可启动，说明问题集中在旧状态库；尚未取得该机旧库和完整原始 SQL 错误，不能把具体冲突当作已经实机证实。

源码核对发现一条吻合的冲突路径：旧 Hub 在初始化时直接创建 `remote_control_enrollments`，并在缺失时添加 `remote_control_enabled`。原生 SQLx 迁移第 24 步也会建此表，第 37 步也会加此列；旧库未记载对应迁移时，后续原生升级可能出现表/列已存在。修改原生 schema 而不由原生迁移负责，才是这里要避免的行为。

用户截图中的「23 条迁移、当前程序 61 条」用于定位差异，**不是删库标准**。旧库应由当前内置程序正常迁移，迁移数量少不能直接证明损坏。脚本不把 61 或客户端版本号作为通过条件，也不伪造 `_sqlx_migrations` 回执。

已核对的上游依据固定到 [Codex 源码 revision 8196bcdc](https://github.com/openai/codex/tree/8196bcdc189ad2c189d631b321fa54b8e09b9bb0/codex-rs/state)：[迁移 24](https://github.com/openai/codex/blob/8196bcdc189ad2c189d631b321fa54b8e09b9bb0/codex-rs/state/migrations/0024_remote_control_enrollments.sql)、[迁移 37](https://github.com/openai/codex/blob/8196bcdc189ad2c189d631b321fa54b8e09b9bb0/codex-rs/state/migrations/0037_remote_control_enrollments_enabled.sql)。协议与路径参考 [官方 app-server](https://learn.chatgpt.com/docs/app-server)、[环境变量](https://learn.chatgpt.com/docs/config-file/environment-variables) 和 [排障说明](https://learn.chatgpt.com/docs/reference/troubleshooting)。

## Hub 内置按钮与使用

1. 在 Hub 的“ChatGPT(Codex) 接入”页，本地配置区域点击 **检查与修复**，选择 **无法加载组织设置 / 启动失败**。无需手动寻找安装目录或运行脚本；Hub 本机服务未连接时也能使用。
2. 窗口分别显示“程序路径”和“状态库”的结果。程序路径未绑定或已失效时可独立修复，没有数据库冲突也会启用修复按钮；未绑定本身不代表已确认报错根因。正常退出 ChatGPT/Codex（包括托盘和后台），点击“修复所选问题”；不替用户强杀程序，也不关闭 Hub。
3. 程序路径先备份原值，再重新绑定当前内置程序；状态库检查到已知冲突后，另外完整备份、在副本复现错误，让当前内置程序迁移、保留历史及远程记录，验证后才替换。两项独立给出结果和备份；状态库未命中时不改库，不把它当作整个启动问题已排除。
4. 窗口显示当前步骤、最终结果和已有备份位置，提供“检查所选问题”“修复所选问题”“打开备份”“恢复所选记录”“关闭”。恢复需另行确认且文件未再变化。处理结束后关闭此窗口，再从 Hub 使用增强启动打开 ChatGPT/Codex；Hub 全程保持原进程和网关服务。

修复同时支持程序路径和数据库两条分支。安装程序从当前用户注册的 Windows 商店包或 macOS 标准 `.app` 路径自动发现，支持非系统盘及 Mac 嵌套内置程序，不硬编码盘符或版本。已有 `CODEX_CLI_PATH` 失效不再阻止内置程序发现；多份不同安装、用户 home 歧义仍单独说明，其他检查分支继续给结果。

| 入口 | 当前职责 |
| --- | --- |
| 初始化 / 更新配置 | 不创建原生状态库、表或列；原生迁移就绪后才写远程控制偏好 |
| 增强启动 | 保留基础启动流程；启动成功后再补试一次延后偏好写入，不自动扫描、修复或重建旧库 |
| 检查与修复 → 启动失败 | 分别检查、修复内置程序路径和已知数据库冲突，Hub 不退出，只要求关闭 ChatGPT/Codex；两个备份分别列入历史记录 |
| 独立 Windows / macOS 脚本 | 保留上一轮可单独分发的排障工具，依赖 Python；不是安装包按钮的运行依赖 |

修复与恢复期间，GUI 使用独立模态进度窗口，Hub 守护进程及其他实例对配置、原生偏好、增强启动和会话迁移的操作通过同用户跨进程文件锁协调。已在执行的相关操作会使检查提示稍后重试，修复持锁后新操作立即提示等待；不停止其他网关/MCP 服务。锁自动随任务结束或进程关闭释放，不新增 Hub 配置字段。旧版 Hub 不认识这把锁，混用旧进程无法获得相同协调保护。

运行中的修复窗口暂不接受普通关闭或 Esc，防止中断文件替换；系统关机不被该窗口阻止。备份和阶段清单用于处理中断，不声称多文件替换具有掉电原子性。

## 程序路径修复与恢复

该分支对应用户提供的 PowerShell 方案：发现 `Get-AppxPackage OpenAI.Codex` 的实际安装位置，再把当前用户的 `CODEX_CLI_PATH` 指向其中的 `app/resources/codex.exe`。Hub 同时兼容已支持的其他内置目录布局，不把路径固定为 C 盘，也不把任意 PATH 中的独立 CLI 当成桌面内置程序。

- Windows 只更新当前用户 `HKCU/Environment` 的这一项并发送环境变化通知，等价于 `SetEnvironmentVariable(..., "User")`；不写机器级环境或系统 PATH。备份保留旧值、缺失状态与 `REG_SZ/REG_EXPAND_SZ` 原字节。不会从后台线程修改 Hub 自身的全局进程环境。
- macOS 单独调用 `launchctl setenv CODEX_CLI_PATH <当前内置程序>`，作用于当前登录会话；恢复时按原值 `setenv` 或 `unsetenv`。不编辑用户 shell 文件或创建登录任务，注销/重启后如再次遇到路径问题需重新检查。
- 检查只读，不运行 app-server；没有固定路径时说明可以重新绑定，而不是判定缺省行为错误。已绑定到同一健康内置程序时不重写；客户端或 Store 更新后路径可能变化，重新检查会按新安装位置处理。
- 写入前要求客户端已退出、备份成功、来源程序完整哈希未变、当前环境值未变。备份位于实际 Codex home 的 `hub-desktop-repair-backups/<时间戳-随机码>-launch-path/launch-path.json`，不包含数据库或凭据。应用路径和原状态保留在用户本机，不上传。
- 窗口历史记录可单独恢复路径，无需 Node、CLI 或数据库健康；仅在当前设置仍等于本次写入值或原值时恢复，保留后来手动修改的设置。中断阶段可重试，已经恢复的记录标为“已恢复”。

修复后需完全退出并重新打开 ChatGPT/Codex，已有进程不会自动刷新环境快照；从 Hub 增强启动验证实际效果。Hub 保持运行。该操作不代表组织策略、账号、网络或所有配置错误一并解决；两项都没有新处理时明确显示各项结果，需要新诊断而不清库。

## 独立脚本与前置条件

以下是此前独立脚本的用法，供手动排障参考；安装用户直接使用上面的 Hub 按钮即可，无需执行本节。该工具仍按旧流程要求 Hub 和 ChatGPT/Codex 都退出，与原生按钮保持 Hub 运行的方式不同。

三个文件必须放在同一文件夹并完整解压：

| 文件 | 职责 |
| --- | --- |
| [repair-codex-startup-windows.ps1](../../scripts/repair-codex-startup-windows.ps1) | Windows PowerShell 入口；默认只检查 |
| [repair-codex-startup-macos.command](../../scripts/repair-codex-startup-macos.command) | macOS Bash 入口；双击时可选只检查或修复，默认只检查 |
| [repair-codex-startup.py](../../scripts/repair-codex-startup.py) | 两平台共用的标准库引擎 |
| [简明使用说明](../../scripts/repair-codex-startup-README.zh-CN.md) | 随脚本包分发的中文步骤 |

需要 Python 3.9+ 且带 `sqlite3`，推荐 3.11+。脚本不自动安装依赖；Windows 跳过 Microsoft Store 的 Python 执行别名。Python 3.9/3.10 缺少标准库 TOML 解析器，存在 `config.toml` 时，须显式指定实际 `SqliteHome` / `--sqlite-home`，避免误判自定义状态库位置；3.11+ 自动解析。

检查和修复前均需正常退出 ChatGPT/Codex、Hub 和同名后台进程。脚本只报告仍在运行的进程，不替用户强杀。修复时仅在私有临时目录里启动当前桌面应用自带的 app-server 做协议检查，不创建会话/回合或调用模型；只结束自己创建的探测进程。开发方本轮未实际运行安装的 Codex。

### Windows

在完整解压的目录打开 PowerShell，先检查：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\repair-codex-startup-windows.ps1
```

确认报告的是本工具支持的表/字段迁移冲突后，仍保持应用退出，再修复：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\repair-codex-startup-windows.ps1 -Repair
```

此处 ExecutionPolicy 仅影响这次 PowerShell 进程，不修改系统执行策略。需要恢复刚才修复前的库时，使用终端打印的完整备份目录：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\repair-codex-startup-windows.ps1 -Restore "C:\实际状态库目录\hub-startup-repair-backups\本次备份目录"
```

可追加 `-CodexHome`、`-SqliteHome`、`-CodexBin` 和 `-TimeoutSeconds 30`。目录和程序路径均填实际绝对路径；`CodexBin` 指当前应用内置的 `codex.exe`，避免误用 PATH 中的独立 CLI。

### macOS

在完整解压目录的终端中先检查，再按报告决定是否修复：

```bash
bash ./repair-codex-startup-macos.command --diagnose
bash ./repair-codex-startup-macos.command --repair
```

也可双击 `.command`，选 `1` 检查或 `2` 修复。若文件执行权限没有被解压工具保留，直接使用上面的 `bash` 命令。恢复使用终端打印的目录：

```bash
bash ./repair-codex-startup-macos.command --restore "/实际状态库目录/hub-startup-repair-backups/本次备份目录"
```

可追加 `--codex-home`、`--sqlite-home`、`--codex-bin` 和 `--timeout 30`。新版嵌套安装支持以下路径；同时兼容 ChatGPT.app / Codex.app 的平铺 `Contents/Resources/codex`，以及用户目录下的 Applications：

```text
/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex
```

自动发现多份不同的内置程序时要求明确选择，不按版本号或时间戳猜测。尚未提供非商店 Windows 安装器、自定义任意目录的全盘搜索；可用程序路径参数指定。

## 检查、修复与备份行为

默认检查只复制 `state_5.sqlite` 及存在的 `-wal`、`-shm` 到私有临时目录，再读取副本；不启动产品、不打开原库执行 SQL。实际状态目录按显式参数、`config.toml` 的 `sqlite_home`、桌面/终端的 `CODEX_SQLITE_HOME`、当前 Codex home 解析。桌面与终端的 home 覆盖不一致、无法确定相对路径时停止，要求指定；不假设所有机器都使用 `~/.codex`。

只支持两类明确冲突：

1. 表已存在，但原生迁移 24 尚未完成且最高回执仍低于 24。
2. 原生建表迁移已完成，`remote_control_enabled` 已存在，但原生迁移 37 尚未完成且最高回执仍低于 37。

显式修复执行以下步骤：

1. 再次确认相关程序已退出、源文件哈希未变，完整复制原 DB/WAL/SHM 并核对 SHA-256。
2. 从物理备份的工作副本生成包含已提交 WAL 的一致快照，不使用 SQLite 打开字节备份本身，保留其哈希。
3. 在副本上运行当前内置 app-server，要求复现 SQLite 启动错误；当前程序已能读取原库副本时，不替换原库。
4. 仅在另一副本上移开已确认提前出现的表/列，保存远程控制行；由当前内置程序执行原生迁移，不补写回执、不按 61 条强制升级。
5. 恢复远程控制记录，检查数据库完整性、原历史会话 ID 和远程控制行保留，再运行一次 `initialize → initialized → config/read`，严格匹配 JSON 响应 ID、结果、错误和超时。
6. 全部通过且源文件未变时，才以候选库替换。检查出未知 schema、额外索引/触发器/引用、未完成迁移、非 SQLite 错误、记录丢失或探测失败均停止，原库保持不变。

按钮每次协议检查最多 30 秒（另有有界进程收尾），最多三次；独立脚本默认 30 秒、可设 5～60 秒。只复制配置、认证、installation_id 到私有临时 home 用于本机验证，不上传它们；清单仅记录路径、哈希、阶段和固定结果类型，不保存配置内容、令牌或原始探测日志。

备份位于**实际状态库所在目录**，不是脚本目录：

```text
hub-startup-repair-backups/<时间戳-随机码>/
  manifest.json       # 本机路径、哈希与执行阶段
  original/           # 不再由 SQLite 打开的原始物理备份
  displaced/          # 替换时移出的原库全家，供 --restore 使用
  before-restore/     # 恢复时保留的修复后库
```

这些是用户私有资料，应保留在用户本机，不提交仓库或打入分发包。替换时遇到普通异常会尝试恢复移出的文件，但多文件搬移不具备跨文件、掉电原子性；断电后 `stage=replacing` 等中断状态需人工核对，脚本不会自动猜测恢复方向。

恢复仅处理清单为 `applied`、备份哈希正确，且当前 DB/WAL/SHM 与刚修复后完全一致的情况。原生按钮在搬移前先记 `restoring`，失败尝试退回，成功标为 `restored`；清单更新异常时明确提示保留备份、不重复恢复。重新打开应用、其他访问产生边车或新写入都会导致拒绝覆盖；这是数据保护，不代表备份失效。此时保留备份进一步处理，不强制覆盖新数据。

退出码：`0` 表示检查未命中已知冲突或修复流程正常结束；`2` 表示只检查发现待修复冲突；`1` 表示停止/失败；`130` 表示用户中断。`0` 不等于桌面产品已实机验证。这是此前独立脚本的数据库专项边界：`CODEX_CLI_PATH` 异常只提示、不修改环境变量；v7 Hub 按钮另有上文的路径修复。两者均不清空 `.codex`、不修复未知物理损坏或其他名称的状态库。

## Hub 源码与维护定位

[路径修复](../../src/codex_repair_center/launch_path.rs)：平台环境读写、当前安装路径核对、阶段备份及原值恢复；[分类协调](../../src/codex_repair_center.rs)：启动项两分支独立结果、结构化 `needs_repair` 与修复记录。路径修复不依赖迁移冲突文字或 Node；数据库检查继续由 [原生引擎](../../src/codex_startup_repair.rs) 处理。

[codex_app_config.rs](../../src/codex_app_config.rs)：`upsert_official_remote_control_enrollment` 不再创建 `state_5.sqlite`，以只读写既有文件模式打开；`remote_control_enrollments_schema_ready` 要求原生 24/37 成功回执及必需列齐全，未就绪记录 `official_enrollment_deferred` 并跳过。只有就绪后才创建 installation_id 并写入偏好，不做建表、补列或伪造迁移。

[codex_app_enhanced.rs](../../src/codex_app_enhanced.rs)：基础注入成功后再尝试一次延后偏好写入，原生 schema 仍未就绪或发生可选写入错误只记诊断，不启动修复。初始化、TOML 对话模式受管规则和 Fast/Ultra 能力适配保留；Windows/macOS 共享此源码，未使用版本号分支。本次没有全面调整 Hub 自身的自定义 SQLite 路径定位，独立脚本可显式选择实际目录。

[codex_startup_repair.rs](../../src/codex_startup_repair.rs)：安装包内 Rust / bundled SQLite 引擎负责定位、物理备份、副本探测、替换和恢复；不下载运行时、不需要 Python。macOS 同时支持平铺与嵌套内置程序路径，未设置的 launchctl 环境变量视为缺省。

[gui/startup_repair.rs](../../src/gui/startup_repair.rs)、[gui/codex_tab.rs](../../src/gui/codex_tab.rs)、[gui/text.rs](../../src/gui/text.rs)：按钮与 Hub 内模态窗口，后台工作线程通过有界步骤反馈进度，不退出或重启 Hub。[codex_access.rs](../../src/codex_access.rs) 在系统用户数据目录维护共享/独占锁；[codex_session_history.rs](../../src/codex_session_history.rs) 的整段迁移以及配置和增强启动的关键操作遵守该锁。

迁移与回退：没有新增 Hub 配置字段。防复发修改不自动修复此前冲突库；旧 Hub 仍可能再次提前创建结构，应在正式产品包含保护后使用初始化/增强启动。恢复旧状态库可能恢复旧错误；不建议回退到会继续改原生 schema 的旧实现。回退脚本只需移除分发文件，已实际修复的库通过备份规则处理。

验证分轮记录：此前 Python 24 项合成库与模拟协议测试、PowerShell/Bash 语法通过，旧脚本 ZIP 未修改；v5 原生引擎与文件锁测试覆盖两类冲突、提交 WAL、历史/偏好保留、失败不替换、重新启动/原库变化保护、恢复保护和严格协议结果，原归属见 [v5 按钮交付](../releases/v0.4.30-5.md#2026-10-20-hub-内置组织设置修复按钮)。v7 本轮两批聚焦测试共 31 次执行、30 个不同 Rust 用例通过，包含四项新增路径备份/恢复/中断保护及两分支组合结果；环境写入使用 Fake 存储，文件使用临时目录，没有写开发机环境。当前编译和新 Windows MSI 身份以 [v7 交付](../releases/v0.4.30-7.md) 为准。未运行实际 Hub/Codex、内置 app-server、安装器或真实模型调用；macOS 未原生编译，Windows/macOS 实机与恢复效果均待用户验收。
