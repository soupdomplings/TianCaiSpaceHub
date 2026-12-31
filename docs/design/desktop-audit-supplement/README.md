# Hub 第二轮评审 · 交互与代码精简

**用户已评审 38 / 38，确认修改 27 项。** [V1.1.11 实施、验证及交付](../../releases/v1.1.11.md)按下表执行，图册保留原始问题和建议，浏览器内选择仍由用户自行管理。

| 决定 | 编号 |
| --- | --- |
| 按建议修改（27） | T04–T09、T11、T12、T14、T16；F01、F02、F05；I01、I02、I04；A01、A02；R01–R09 |
| 保持原样（8） | T01、T02、T10、T15、F03、F04、A03、R10 |
| 暂缓（3） | T03、T13、I03 |

T04 在没有密钥时收起无对象的操作，有待确认记录时保留原入口；不实施 T03 的拆分。A01 采用已评审的样例值，实际手感由用户在测试包中确认。

[打开逐项评审](index.html) · [第一轮原始审查](../desktop-audit-119/README.md) · [已确认的 20 项与 V1.1.10 交付](../../releases/v1.1.10.md)

2026-12-30，**以下为评审当时的候选项与证据**。本册共 38 项，优先核对 12 项、体验优化 24 项、建议保留 2 项。第一轮侧重侧栏入口、选取的故障和表单，没有为登录后各类组织身份与工作台每个子页准备数据。此次补齐登录后主导航和组织二级页，并核对清理建议是否仍有消费者。未复现的网络、付费、权限等路径不能用一张截图下结论。

## 如何评审

- 先看 [T01 订阅金额](index.html#T01)、[T03 密钥导入](index.html#T03)、[F01 提示归类](index.html#F01)、[I03 账号开关](index.html#I03)、[R01 重复提交](index.html#R01)。搜索单个字母 T / F / I / A / R 可以只看一组。可筛选优先级、依据和决定。
- 逐项选「按建议改」「按我的意见改」「不改」「暂缓」。自定义未填具体内容时只是草稿，不计入改动。保留项默认也待评审。点「评审结果」可复制或导出，确认清单以用户送回的决定为准。
- 使用独立标识 Hub-Interaction-Review/20261230，原图册进度不导入。仅本浏览器本文件本地保存，换设备或路径前备份 JSON。图册不运行产品、不回传决定。撤回选择不会删除自定义文本。
- 设计沿用第一轮 [Apple 设计参考](https://github.com/NutshellEngineering/apple-design-skill/tree/main/skills/apple-design-skill)，重点看主操作、层级、直接操作和可读反馈。Windows 原生键盘行为、权限与账户隔离是约束。建议示意只展示局部取舍。

## 覆盖和证据

| 范围 | 取样方式 |
| --- | --- |
| 天才小分队 | Windows 原生离屏，680 / 1024 宽，14 个场景：概览、个人资料、密钥有记录 / 空 / 待确认、使用记录有结果 / 空 / 失败、扣费身份、组织管理、组织用量、余额充值、订阅与空方案。 |
| 组织工作台 | 760 / 1080 宽，成员、部门、部门管理员、额度分配、成员额度、用量汇总、成员用量、使用明细、挂账余额、预存余额共 10 子页。使用手动装配的组织视图，未验证账户是否能从某一站点进入特定子页。 |
| 提示、布局与动效 | 新增 48 张图加既有 9 张，共 57 张去重原图。截图为 V1.1.9 基线的合成数据，不是 V1.1.10 改后截图。三组 CSS 点播基于源码参数，不代表 Windows 原生实测帧率。 |
| 代码精简 | 以 V1.1.10 的工作区行号和函数为准，区分无可见入口、无调用者、重复绑定、同一次刷新中重复计算和异步边界的必要保护。评审阶段只定位 GUI 的候选链，未实测 CPU、内存、网络收益。 |

## 共用反馈建议（F01，已确认）

| 消息性质 | 首选位置 | 可以去掉的重复信息 |
| --- | --- | --- |
| 即时操作结果 | 沿用现有短悬浮反馈；失败提供原因及可复制的脱敏详情 | 同时写进页面底部的完成或失败文本 |
| 可改正的输入 | 字段旁，修正或重置后移除 | 没有具体原因的第二次弹窗 |
| 页面首次不可用、无数据 | 在内容区给一个能执行的动作 | 指向远处按钮的教学文字和重复错误行 |
| 未保存、权限、有效期、扣费 | 靠近对象，文字简短且持续可见 | 相同意思的段落式解释 |
| 后台刷新、日志 | 无变化时安静；保留展开、复制与诊断路径 | 每次刷新都出现的悬浮提示 |

原决定中的 C06、C07、C10 继续暂缓，G01 等保留项不随此提案变化。技术日志不直接上屏不等于关闭记录。保护须按时间点和对象判断：提交前的版本核对、付款重新报价、异步回执归属和复制前到期判断不能因为出现两次就删。平台条件、示例入口和历史兼容也要逐个核对。比如日期读取中的现存引用还供 [离屏示例](../../../examples/desktop_layout_review.rs) 使用。

## 验证与回退

图册的独立浏览器核对范围：逐项展示及 57 张原图解码、390 宽度无整页横向溢出、筛选、建议与自定义决定、导出备份、异册备份拒绝、点播示意。未在运行中的 Hub 上自动操作。建议的验收条件是未来实现后的检查，不是已通过的结论。纯设计资料，不写入 Hub 配置，不要求迁移或升级；忽略本册即可维持产品行为。

## 天才小分队

### [T01](index.html#T01) · 同一订阅，方案卡写 ¥1，订单预览写 ¥7

P1 · 离屏复现 · 天才小分队 › 充值 / 订阅。示例方案价格为 1，模拟换算率为 7、手续费为 0。左侧把原值当作元，右侧按报价折算。用户看不到两者的关系。

- 原图：[订阅 · 窄](native/sq-plan-680.png) · [订阅 · 宽](native/sq-plan-1024.png) · [余额充值](native/sq-recharge-680.png)
- 建议：先核对站点字段的单位。卡片和预览共用一份报价，主价格均显示预计实付；如有换算或手续费，展开明细再列原价、单位和费用。余额充值明确区分支付和到账。
- 验收：费率为 1 和非 1、有无手续费、充值和订阅分别比对。保留原始订单字段、提交前价格复核及不可支付时的禁用。
- 边界：离屏控件用合成参数算出两种显示。没有下单，不能推断真实收费有误。
- 代码：[src/gui/squad_view/purchase.rs:300](../../../src/gui/squad_view/purchase.rs#L300) · [src/gui/squad_view/purchase.rs:395](../../../src/gui/squad_view/purchase.rs#L395) · [src/gui/squad_view/purchase.rs:508](../../../src/gui/squad_view/purchase.rs#L508) · [src/desktop/squad_money.rs:19](../../../src/desktop/squad_money.rs#L19) · [src/desktop/squad_quote.rs:88](../../../src/desktop/squad_quote.rs#L88)

### [T02](index.html#T02) · 可选订阅消失后，预览还可能写着「购买订阅」

P1 · 源码推断 · 天才小分队 › 方案刷新。在已选订阅的界面模拟方案和支付方式都不可用，页头只剩「余额充值」，右侧仍是灰色「购买订阅」。

- 原图：[选项消失](native/sq-plan-empty-680.png) · [宽窗](native/sq-plan-empty-1024.png)
- 建议：刷新后先核对已选方案和支付方式。原选择失效时清空旧预览，保留原因和刷新；不要替用户改选另一个付费方案。仅剩充值时明确让用户选择充值。
- 验收：覆盖仅无方案、仅无支付方式、全部不可用、恢复供应；任何一次刷新均不得自动创建订单。
- 边界：模拟时主动选中了订阅模式。截图证明这个组合能绘出，真实站点的到达顺序待验证。
- 代码：[src/gui/squad_view/purchase.rs:315](../../../src/gui/squad_view/purchase.rs#L315) · [src/gui/squad_view/purchase.rs:326](../../../src/gui/squad_view/purchase.rs#L326) · [src/gui/squad_view/purchase.rs:459](../../../src/gui/squad_view/purchase.rs#L459)

### [T03](index.html#T03) · 有待确认记录时，「导入 Hub」变成另一个操作

P1 · 画面可见 · 天才小分队 › API 密钥。同一位置平时用于导入，出现待确认记录后改为核对历史操作。用户既找不到导入，也容易把核对误认为继续导入。

- 原图：[平时](native/sq-keys-680.png) · [有待确认](native/sq-pending-680.png) · [宽窗](native/sq-pending-1024.png)
- 建议：固定导入入口。将待确认数量放在页标题旁，点击查看操作对象和核对方式；确有冲突时只禁用相关提交并说明原因，不绕过核对。
- 验收：有无待确认、无选择与选中行分别检查位置；清除待确认仍须主动核对站点结果，不自动重试。
- 边界：对照同一合成列表的两个状态，仅核对标签变化。未执行导入或移除待确认标记。
- 代码：[src/gui/squad_view.rs:342](../../../src/gui/squad_view.rs#L342) · [src/gui/squad_view.rs:465](../../../src/gui/squad_view.rs#L465) · [src/gui/squad.rs:1141](../../../src/gui/squad.rs#L1141)

### [T04](index.html#T04) · 空列表仍摆着三个暂时用不到的按钮

P2 · 画面可见 · 天才小分队 › API 密钥。还没有密钥时，只有新建能继续。导入、编辑、删除仍排在首行，空白区又解释新建后可以导入。

- 原图：[空列表](native/sq-keys-empty-680.png) · [宽窗](native/sq-keys-empty-1024.png) · [有记录](native/sq-keys-1024.png)
- 建议：空列表只保留一个「新建密钥」。有数据后显示固定导入入口，编辑和删除跟随选中行；删除保留对象确认。待确认入口不随空列表消失。
- 验收：从空列表到首条、选中、删掉最后一条，焦点能回到可执行操作，键盘能完成同样的操作。
- 边界：图为合成空列表与有一行但未选中的列表，未执行任何密钥操作。
- 代码：[src/gui/squad_view.rs:157](../../../src/gui/squad_view.rs#L157) · [src/gui/squad_view.rs:427](../../../src/gui/squad_view.rs#L427) · [src/gui/squad_view/summary.rs:187](../../../src/gui/squad_view/summary.rs#L187)

### [T05](index.html#T05) · 读不到记录时，原因、重试和提示分散在三处

P2 · 画面可见 · 天才小分队 › 使用记录。中间提示去右上角找刷新，真正的原因在最底下。空结果和请求失败需要不同的下一步。

- 原图：[无法读取](native/sq-usage-error-680.png) · [页底提示](native/sq-usage-error-1024.png) · [没有结果](native/sq-usage-empty-680.png) · [空结果 · 宽](native/sq-usage-empty-1024.png)
- 建议：空结果给「调整日期」。首次读取失败在中心给一句原因和一个「重试」，删除页底重复红字；已有列表刷新失败才用一次悬浮提示，保留原结果和详情入口。
- 验收：首次失败、刷新失败、无记录分别检查；重试沿用已应用范围，不能覆盖尚未应用的编辑。重复后台失败不叠提示。
- 边界：截图取自第一轮基线。只评失败与空结果的入口；日期提交时机已在 W09 处理。
- 代码：[src/gui/squad_view/summary.rs:184](../../../src/gui/squad_view/summary.rs#L184) · [src/gui/squad_view.rs:581](../../../src/gui/squad_view.rs#L581) · [src/gui/squad_view.rs:596](../../../src/gui/squad_view.rs#L596)

### [T06](index.html#T06) · 余额兜底开关紧跟选中行操作，容易误解扣费范围

P1 · 源码推断 · 天才小分队 › 扣费身份。选择身份、资金顺序、发票和允许个人余额兜底挤在一排。复选框变更即提交，单看位置难以判断是对账户还是对所选部门生效。

- 原图：[窄窗](native/sq-org-680.png) · [宽窗](native/sq-org-1024.png)
- 建议：单独列出账户扣费设置，显示当前扣费身份、兜底条件和开关。行操作留在表格附近，发票归入账户操作。提交时锁定本次开关，失败恢复并提示一次。
- 验收：切换部门不应误改账户偏好；模拟提交失败，核对回滚与虚假成功提示。保留后台账户归属和余额判断。
- 边界：工具栏可见，提交时机由事件处理推断。示例开关状态不代表用户的实际设置，未触发扣费。
- 代码：[src/gui/squad_view.rs:174](../../../src/gui/squad_view.rs#L174) · [src/gui/squad.rs:229](../../../src/gui/squad.rs#L229) · [src/gui/squad.rs:1517](../../../src/gui/squad.rs#L1517)

### [T07](index.html#T07) · 两个不同页面都只显示「暂无记录」

P2 · 画面可见 · 天才小分队 › 组织管理 / 组织用量。没有组织可供选择时，「管理组织」「查看用量」都无法说明下一步。无权限、确实为空和读取失败也不能互相替代。

- 原图：[组织管理](native/sq-admin-680.png) · [组织用量](native/sq-ou-680.png) · [管理 · 宽](native/sq-admin-1024.png) · [用量 · 宽](native/sq-ou-1024.png)
- 建议：按实际返回区分无可管理组织、无可查用量、失败。只显示已确认的原因；有入口才给「回到主站」或「重试」，不重复添加按钮。
- 验收：分别用空集合、权限受限、网络失败和正常组织核对；不从空列表推断用户没有权限。
- 边界：仅用合成空集合检查文案。未登录组织、未读取真实权限。
- 代码：[src/gui/squad_view/summary.rs:200](../../../src/gui/squad_view/summary.rs#L200) · [src/gui/squad_view.rs:427](../../../src/gui/squad_view.rs#L427)

### [T08](index.html#T08) · 选中「成员」后，标题和搜索区又写两次「成员」

P2 · 画面可见 · 成员与部门 › 成员 / 部门 / 部门管理员。两层导航下方再放同名标题、四个操作和搜索筛选。选中行之前，查看与移除已经占据一行。

- 原图：[成员](native/org-00-760.png) · [部门](native/org-01-760.png) · [部门管理员](native/org-02-760.png) · [宽窗](native/org-00-1080.png) · [部门 · 宽](native/org-01-1080.png)
- 建议：保留两层导航和一个主动作，搜索与主动作同排；减少重复标题。选中后显示对象和常用操作，批量与排序收进「更多」。窄窗先让搜索换行。
- 验收：三个子页都能用键盘添加、查看、移除。重置只在有条件时可用；批量与排序操作仍可找到。
- 边界：截图说明层级和密度，未测操作耗时。减少按钮以常用操作不增加步骤为前提。
- 代码：[src/gui/squad_view/organization.rs:46](../../../src/gui/squad_view/organization.rs#L46) · [src/gui/squad/organization.rs:485](../../../src/gui/squad/organization.rs#L485)

### [T09](index.html#T09) · 添加成员要依次过三个窗口，移除时却看不到名字

P1 · 源码推断 · 成员与部门 › 添加 / 移除。先输入搜索词，再选成员，再选部门。想核对前一步需要折返；移除成员或撤销管理员只问「所选」对象。

- 原图：[添加成员](native/org-00-760.png) · [管理员](native/org-02-1080.png)
- 建议：把搜索、选人、选部门放在一个表单，保留搜索和已选项。提交时明确成员与部门。移除沿用一次确认，写清成员及影响，保留身份、权限和版本核对。
- 验收：模拟同名成员、取消、返回更改部门、权限失效。取消不提交，成功只发送一次，错误保留可纠正的输入。
- 边界：截图只定位操作入口。三个步骤来自调用顺序，尚未打开真实组织对话框。
- 代码：[src/gui/squad/organization.rs:675](../../../src/gui/squad/organization.rs#L675) · [src/gui/squad/organization.rs:681](../../../src/gui/squad/organization.rs#L681) · [src/gui/squad/organization.rs:684](../../../src/gui/squad/organization.rs#L684) · [src/gui/squad/organization.rs:690](../../../src/gui/squad/organization.rs#L690) · [src/gui/squad/organization.rs:700](../../../src/gui/squad/organization.rs#L700)

### [T10](index.html#T10) · 还没配置组织额度，却先看到四个横杠和「请求 / 结果」

P2 · 画面可见 · 成员额度 › 额度分配。没有组织额度时，四张空指标卡与设置分配入口仍然在上方，解决办法藏在下方技术标题内。

- 原图：[未配置](native/org-03-760.png) · [宽窗](native/org-03-1080.png)
- 建议：未配置时只显示一个空状态，明确需要先在主站配置。没有可用分配对象时停用设置分配，有结果后恢复原数据；不要把读取失败误报为没设置。
- 验收：分别模拟未配置、读取失败、已有额度但成员为空、已配置；不删除分配总额和成员变化校验。
- 边界：合成未配置内容。横杠和技术标题可见，未点击设置分配。
- 代码：[src/gui/squad/organization.rs:366](../../../src/gui/squad/organization.rs#L366) · [src/gui/squad/organization.rs:448](../../../src/gui/squad/organization.rs#L448) · [src/gui/squad_view/organization_data.rs:219](../../../src/gui/squad_view/organization_data.rs#L219)

### [T11](index.html#T11) · 表头直接显示 departments 和 total_cost

P1 · 画面可见 · 组织用量 › 成员用量。同一行表头里，用户名和总用量是中文，部门和费用是接口字段。部门值是集合时还可能被显示为横杠。

- 原图：[成员用量](native/org-06-760.png) · [用量汇总](native/org-05-760.png) · [使用明细](native/org-07-760.png)
- 建议：明确映射部门、扣费合计和单位，按站点格式展示一个或多个部门。未知字段留在详情里，不用接口名直接填正式表头。
- 验收：测试单部门、多部门、空数组、金额为零；汇总与明细的金额口径保持一致。
- 边界：示例表头可见；部门值的真实结构还需用脱敏样本核对，不能凭横杠断言数据丢失。
- 代码：[src/gui/squad_view/organization_data.rs:58](../../../src/gui/squad_view/organization_data.rs#L58) · [src/gui/squad/organization.rs:379](../../../src/gui/squad/organization.rs#L379) · [src/gui/squad/organization.rs:392](../../../src/gui/squad/organization.rs#L392)

### [T12](index.html#T12) · 邮箱被截断，金额列也装不下单位

P2 · 画面可见 · 成员额度 / 挂账与余额。760 宽的工作台把表格等分：短金额占了与邮箱相同的宽度，挂账余额的三列金额表头同时被截断。加宽后正常。

- 原图：[邮箱](native/org-04-760.png) · [宽窗邮箱](native/org-04-1080.png) · [挂账金额](native/org-08-760.png) · [宽窗金额](native/org-08-1080.png)
- 建议：邮箱和标识列优先获得剩余宽度，金额列按内容设最小宽度并右对齐。同币种单位可统一放在表标题。放不下再允许横向滚动，省略时提供完整值。
- 验收：在两种宽度和 100%、150% 缩放核对长邮箱、长部门名和大额小数；可完整识别对象和金额。
- 边界：图中是合成短金额。等宽分配有源码依据，高缩放和长内容是验收条件。
- 代码：[src/gui/squad_view/organization.rs:351](../../../src/gui/squad_view/organization.rs#L351) · [src/gui/squad/organization.rs:462](../../../src/gui/squad/organization.rs#L462)

### [T13](index.html#T13) · 「充值」没有写明将给哪个部门充值

P1 · 画面可见 · 挂账与余额 › 预存余额。上方是合计余额，下方是各部门明细。充值位于两者之间，未选行时看不出它针对哪一层。

- 原图：[预存余额](native/org-09-760.png) · [宽窗](native/org-09-1080.png)
- 建议：未选中时保留「选择部门后充值」的禁用状态。选中后在操作处显示部门名，付款前沿用原本的核对流程，不新增确认层。
- 验收：未选、选中、切换部门、刷新删除原部门；提交对象按稳定标识核对，不按行号推测，不改订单协议。
- 边界：截图展示入口；源码已按选中行启用按钮。这里改的是操作归属标示，未发生错充。
- 代码：[src/gui/squad/organization.rs:455](../../../src/gui/squad/organization.rs#L455) · [src/gui/squad/organization.rs:500](../../../src/gui/squad/organization.rs#L500) · [src/gui/squad/organization.rs:645](../../../src/gui/squad/organization.rs#L645)

### [T14](index.html#T14) · 「查看详情」独占一行，页底只告诉我每页几条

P2 · 画面可见 · 组织用量 › 使用明细。使用明细、成员用量都有日期筛选，详情按钮另占一整行。页底是「每页 50 条」，翻页后仍看不出在第几页。

- 原图：[使用明细](native/org-07-760.png) · [详情位置](native/org-06-1080.png) · [已有页码样式](native/sq-usage-680.png) · [明细 · 宽](native/org-07-1080.png)
- 建议：把详情放到选中行附近，保留双击和键盘入口；页底复用使用记录的页码格式。只有服务提供可信总数时才显示总数。
- 验收：总数未知时仅显示当前页；连续翻页、筛选回第一页、最后一页及单页都要核对。窄窗保留键盘入口。
- 边界：合成一行和分页总数，用于检查排版与状态文字，不作为真实统计。
- 代码：[src/gui/squad/organization.rs:463](../../../src/gui/squad/organization.rs#L463) · [src/gui/squad/organization.rs:479](../../../src/gui/squad/organization.rs#L479) · [src/gui/squad/organization.rs:507](../../../src/gui/squad/organization.rs#L507)

### [T15](index.html#T15) · 趋势图只靠鼠标悬停读单日金额

P2 · 源码推断 · 天才小分队 › 账户 › 概览。余额是当前值，扣费和请求是今天，曲线是近七天。时间口径已经有标签，但不用鼠标时难以逐天核对具体数值。

- 原图：[账户概览](native/sq-home-680.png) · [宽窗](native/sq-home-1024.png)
- 建议：保留卡片上的时间说明。图表获得焦点或点击后显示日期和扣费，左右键逐日移动，焦点移出恢复总览，读屏同步报值。无需加一排周期按钮。
- 验收：鼠标、键盘、触控下都能逐日读取；日期缺失不补成零，焦点不困在图表里。
- 边界：图中可见不同周期。鼠标悬停来自源码；键盘和读屏可达性待实机验证，例值仅供示意。
- 代码：[src/gui/squad/dashboard.rs:26](../../../src/gui/squad/dashboard.rs#L26) · [src/gui/squad/dashboard.rs:47](../../../src/gui/squad/dashboard.rs#L47) · [src/gui/squad/dashboard.rs:120](../../../src/gui/squad/dashboard.rs#L120)

### [T16](index.html#T16) · 退出登录远离账户资料，靠在窗口右下角

P2 · 画面可见 · 天才小分队 › 账户 › 个人资料。资料集中在一张卡片内，退出操作单独贴在页面最底端，窗口越高，两者越远。

- 原图：[窄窗](native/sq-profile-680.png) · [宽窗](native/sq-profile-1024.png)
- 建议：移到个人资料组末尾，用细分隔线和次要按钮标明退出当前账户，保留原退出流程。不要和「回到主站」混排。
- 验收：在窄窗、宽窗和大字号下均可定位并聚焦；不引入新的退出确认，不改变凭据清理。
- 边界：图中只能判断位置及距离，不推断该入口无法点击。
- 代码：[src/gui/squad_view.rs:122](../../../src/gui/squad_view.rs#L122) · [src/gui/squad_view.rs:476](../../../src/gui/squad_view.rs#L476)

## 提示与日志

### [F01](index.html#F01) · 小字、状态、错误和操作结果在争同一个位置

P2 · 画面可见 · 模型设置及通用反馈 › 提议统一规则。有的表单底部长期显示操作指南，有的又把瞬时结果和完整错误留在页面。把所有提示都改成会消失的悬浮框，用户又会丢掉正在纠正的错误和未保存状态。

- 原图：[模型样本一](native/native-model-workbuddy-light.png) · [模型样本二](native/native-model-tiangong-light.png) · [短提示](native/audit-brief-fail-light.png) · [技术详情](native/feedback-prompt-details-light.png)
- 建议：一次操作只报一次结果：成功短提示，失败说清对象和原因，长诊断放入现有详情并可复制。输入错误紧贴字段，未保存、权限和扣费后果就地保留。可自明的操作去掉教学小字，后台刷新无变化不弹。先统一使用约定，不增加第二套通知系统。
- 验收：用成功、长错误、字段冲突、后台刷新、未保存五种场景验收。此项只确认规则；页面调整另选，不重开 C06、C07、C10 或 G01。
- 边界：前两张只作提示密度样本，第三、四张是现有共用反馈。短悬浮样式和增强启动成功或失败文案按上一轮决定保留。
- 代码：[src/gui/workbuddy.rs:1298](../../../src/gui/workbuddy.rs#L1298) · [src/gui/gmclaw.rs:1217](../../../src/gui/gmclaw.rs#L1217) · [src/gui/feedback.rs:17](../../../src/gui/feedback.rs#L17) · [src/gui/feedback.rs:711](../../../src/gui/feedback.rs#L711)

### [F02](index.html#F02) · 共享运行端、权限说明和上次任务日志挤在一起

P2 · 画面可见 · 本机协助 › 权限与运行端。下方同时出现准备运行端说明、权限影响、临时会话清理规则和最近任务信息。需要做决定的风险与不需要立刻看的技术记录混在一起。

- 原图：[权限与状态](native/tiangong-local-assistance-light.png)
- 建议：保留开关旁的实际权限范围和共享运行端状态，准备条件放在对应操作下。清理规则与最近任务展开查看，操作失败沿用可复制详情的悬浮框。
- 验收：只读和完全访问都能在授权前看清影响；不隐藏重要权限或安装确认。失败详情可找到，不在常驻文字中堆日志。
- 边界：合成协助设置窗口；与暂缓的天工模型状态 C07 是不同入口，未更改权限。
- 代码：[src/gui/local_assistance.rs:112](../../../src/gui/local_assistance.rs#L112) · [src/gui/local_assistance.rs:203](../../../src/gui/local_assistance.rs#L203) · [src/gui/local_assistance.rs:241](../../../src/gui/local_assistance.rs#L241)

### [F03](index.html#F03) · 只存渠道也提示「正在接入」，取消后还可能看到「已完成」

P1 · 源码推断 · 网页导入 / 小分队 › 导入 Hub。预览按有没有目录判断进度，渠道保存后统一提示正在接入。小分队从预览返回时又写通用的已完成，无法据此区分取消、成功和失败。

- 原图：[仅保存入口](native/import-selected-1168-light.png)
- 建议：按已有客户端目标数决定是否显示接入进度。小分队不再追加准备完成提示；取消保持安静，成功由预览回执负责，部分失败保留逐项结果。
- 验收：验证空目录、有目录但无客户端、取消、部分完成和结果未知。保留原确认、写入保护和未知时不自动重试的规则，不改 W05、W06。
- 边界：截图仅定位有目录但只保存的入口。状态顺序来自源码，未执行写入或真实导入。
- 代码：[src/gui/external_import.rs:1011](../../../src/gui/external_import.rs#L1011) · [src/gui/external_import.rs:1082](../../../src/gui/external_import.rs#L1082) · [src/gui/external_import.rs:1125](../../../src/gui/external_import.rs#L1125) · [src/gui/squad.rs:676](../../../src/gui/squad.rs#L676) · [src/gui/squad.rs:693](../../../src/gui/squad.rs#L693)

### [F04](index.html#F04) · 「正在连接并检测」又被笼统的「处理中」覆盖

P2 · 源码推断 · 客户端接入 › 连接并检测。保存成功后先写入具体的检测进度，随后通用任务逻辑覆盖为「处理中」，并启动另一处加载提示。没有必要同时维持两行进度。

- 原图：[操作区定位](native/dumpling-codex.png)
- 建议：客户端操作只在所选客户端下显示一次具体进度。延迟显示沿用现有等待控件；环境操作仍在环境区显示。完成后原位切到本次结果。
- 验收：快速请求不闪动，慢请求只出现一处进度，切换环境或客户端后丢弃过期结果；保留本次 S03 的归属校验。
- 边界：旧图只定位客户端操作区，进度覆盖来自当前源码。这里不重复评审已修正的 S03 结果归属。
- 代码：[src/gui/nvwa.rs:1414](../../../src/gui/nvwa.rs#L1414) · [src/gui/nvwa.rs:1463](../../../src/gui/nvwa.rs#L1463) · [src/gui/nvwa.rs:2410](../../../src/gui/nvwa.rs#L2410)

### [F05](index.html#F05) · 取得接口回执，不代表浏览器已打开

P1 · 源码推断 · 设备 › 打开会话网页。共用任务在回调之前就报告「完成」。如果缺少网页地址，或调用系统浏览器失败，用户可能先收到成功再收到错误。

- 建议：只对打开网页动作关闭自动成功提示。等系统接受打开请求后再结束，失败只提示一次明确原因。保留网络失败提示，不把系统接收请求说成网页已连接。
- 验收：分别模拟地址缺失、系统拒绝打开、正常移交、接口失败。每个动作最多一条结果，不能宣称会话已正常加载。
- 边界：仅针对「打开会话网页」。电脑连接码的回执时机已随 S06 单独修正。未连接真实设备。
- 代码：[src/gui/dialog_job.rs:234](../../../src/gui/dialog_job.rs#L234) · [src/gui/dialog_job.rs:243](../../../src/gui/dialog_job.rs#L243) · [src/gui/remote_connection.rs:515](../../../src/gui/remote_connection.rs#L515) · [src/gui/remote_connection.rs:519](../../../src/gui/remote_connection.rs#L519) · [src/gui/remote_connection.rs:669](../../../src/gui/remote_connection.rs#L669)

## 控件与交互

### [I01](index.html#I01) · 日期和下拉框同排，尺寸与内容不完全匹配

P2 · 画面可见 · 个人 / 组织 › 日期与筛选。快捷范围按 120 × 36 请求空间，完整日期用 152 × 34，筛选与重置分别 72、64 宽。短周期占用固定宽度，较窄视图仍要同时容纳自定义日期和两项动作。

- 原图：[个人 · 窄](native/sq-usage-680.png) · [个人 · 宽](native/sq-usage-1024.png) · [组织 › 汇总](native/org-05-1080.png) · [现有日历](native/squad-calendar-days-light.png)
- 建议：先让同排日期、下拉与按钮同高，按最长选项和图标计算最小宽度，默认周期只显示实际范围；选择「自定日期」再展开两项日期。保留重置和原有键盘操作。
- 验收：680、760、1024 宽与放大字体下能看清完整日期。自定时键盘能打开日历并返回，预设与手选继续遵从各页原有生效规则。
- 边界：尺寸是控件请求值，不是测得的屏幕点击区域。截图不证明无法点击。W09 日期草稿规则不变。
- 代码：[src/gui/controls.rs:733](../../../src/gui/controls.rs#L733) · [src/gui/squad_view/filters.rs:53](../../../src/gui/squad_view/filters.rs#L53) · [src/gui/squad_view/filters.rs:79](../../../src/gui/squad_view/filters.rs#L79) · [src/gui/squad_view/calendar.rs:24](../../../src/gui/squad_view/calendar.rs#L24)

### [I02](index.html#I02) · 方案看起来是一张卡，明确可点的却只有名称

P2 · 源码推断 · 充值 / 订阅 › 选择方案。价格、天数和说明组成一个视觉整体。代码只给名称按钮绑定选中事件，价格和期限没有相同的点击入口。

- 原图：[订阅卡片](native/sq-plan-680.png) · [充值参照](native/sq-recharge-1024.png)
- 建议：整张卡共用一个选择动作，点击价格或期限也选中。用单选语义和清楚的选中边框，每张卡只保留一个键盘焦点。支付方式下拉按内容适配，付款仍须单独点击。
- 验收：分别点名称、空白、价格与期限；键盘选择只触发一次预览，不下单。窄窗换行不遮挡支付方式。
- 边界：名称绑定和独立静态文字可从代码确认，未在实机点击其他区域。金额口径单独见 T01。
- 代码：[src/gui/squad_view/purchase.rs:150](../../../src/gui/squad_view/purchase.rs#L150) · [src/gui/squad_view/purchase.rs:378](../../../src/gui/squad_view/purchase.rs#L378) · [src/gui/squad_view/purchase.rs:385](../../../src/gui/squad_view/purchase.rs#L385) · [src/gui/squad_view/purchase.rs:394](../../../src/gui/squad_view/purchase.rs#L394)

### [I03](index.html#I03) · 连续切换两个账号时，后一次可能覆盖前一次

P1 · 源码推断 · 机器人列表 › 启用与停用。界面先改开关，然后用一个待处理位置记录操作。上一项仍忙时再次切换，可能覆盖尚未取出的操作。失败若按旧行号回滚，列表重排后也可能对应错误对象。

- 建议：复用现有忙状态。已有待提交或正在处理的变更时不再接受新切换，删除同步禁用，完成后按平台及账号恢复，必要时只刷新一次。无需再加一套队列。
- 验收：延迟回执时连续切换两账号，并在回执前重排列表。只提交接受的动作，最终显示以对应账号为准。保留后台互斥。
- 边界：源码可见单槽覆盖和按行号回滚，未在真实聊天平台复现。与 S05 的新增入口和删除选择条件分开。
- 代码：[src/gui.rs:975](../../../src/gui.rs#L975) · [src/gui.rs:6287](../../../src/gui.rs#L6287) · [src/gui.rs:6297](../../../src/gui.rs#L6297) · [src/gui.rs:6303](../../../src/gui.rs#L6303) · [src/gui/im_accounts.rs:70](../../../src/gui/im_accounts.rs#L70)

### [I04](index.html#I04) · 渠道名称开头相同，真正有区别的尾部却看不到

P2 · 画面可见 · 保存到 Hub › 选择已有渠道。长渠道名在下拉框和名称输入中都被截短。不同环境如果只差结尾，可能在更新前看错目标。

- 原图：[窄窗](native/import-selected-760-light.png) · [宽窗](native/import-selected-1168-light.png)
- 建议：下拉项保留首尾、优先显示区别部分；焦点或悬停可查看完整名称，编辑框保留原值和原生横向滚动。确认区显示最终对象，避免再叠一层确认框。
- 验收：用前缀相同、尾缀不同的两个名称测试鼠标、键盘和放大字体；无障碍名称保留全值，提交仍按原对象与版本核对。
- 边界：使用合成长名称，图上可见截断。没有执行覆盖；不更改原导入默认值或保存文案。
- 代码：[src/gui/external_import.rs:634](../../../src/gui/external_import.rs#L634) · [src/gui/external_import.rs:948](../../../src/gui/external_import.rs#L948) · [src/gui/controls.rs:729](../../../src/gui/controls.rs#L729)

## 动效

### [A01](index.html#A01) · 切页和弹窗用同样的时长，是否都需要位移

P2 · 源码推断 · 导航 › 页面与对话框。源码里页面移动 2 个逻辑像素，弹窗移动 8 个，时长均为 145 毫秒。快速换页时焦点在内容，微小位移可能没有必要。

- 建议：普通页签直接切换，保留弹窗的轻微进入提示，试用 4 个逻辑像素、120 毫秒。减少动效时两者直接到位。先看样例再决定，不加新开关。
- 验收：连续快速切换以最后一页为准；弹窗关闭、键盘焦点、减少动效与窗口恢复无残影。需要实机复核流畅度。
- 边界：点击样例对照两种参数。网页用 CSS 像素模拟原生逻辑距离，不是实机录屏或性能测量。
- 代码：[src/gui/motion.rs:12](../../../src/gui/motion.rs#L12) · [src/gui/motion.rs:323](../../../src/gui/motion.rs#L323) · [src/gui/motion.rs:343](../../../src/gui/motion.rs#L343)

### [A02](index.html#A02) · 短请求延迟显示合理，慢请求不必让多处同时跳动

P2 · 源码推断 · 异步操作 › 等待与抖动。共用加载器先等 180 毫秒，较慢的任务可显示变化的省略号或按钮活动标识。多个区域同步显示时，同一动作的焦点会分散。

- 建议：保留 180 毫秒延迟。每个操作只在发起处保留一个等宽进度标志和固定动词，避免文字长度变化带动布局；减少动效时仅显示静态文字。已有结果能看时不清空。
- 验收：分别模拟 100、250、1500 毫秒，关注快请求不闪、慢请求不跳、取消立即恢复。保留提交期间的防重入。
- 边界：样例模拟状态文字，真实按钮和各页面可见性需要 Windows 验收；F04 另管具体重复提示。
- 代码：[src/gui/loading.rs:11](../../../src/gui/loading.rs#L11) · [src/gui/loading.rs:12](../../../src/gui/loading.rs#L12) · [src/gui/loading.rs:43](../../../src/gui/loading.rs#L43) · [src/gui/loading.rs:172](../../../src/gui/loading.rs#L172)

### [A03](index.html#A03) · 短通知保留原样，鼠标停留时应能从容阅读

建议保留 · 源码推断 · 通用反馈 › 悬浮框。已有行内结果悬浮框：成功约 3 秒，失败按文字长度约 8.2 到 24 秒，指针悬停或操作控件获得焦点时可暂停。

- 建议：保留 G01 结论和当前时长，不重新设计提示样式。后续精简的是重复发送方。减少动效时保留静态结果和手动关闭，不能因关闭动画漏报失败。
- 验收：只点播网页示意即可。产品若另改发送方，再验一次操作一条提示、详情可聚焦、暂停后可继续。
- 边界：样例只展示成功提示的计时和悬停暂停，未测真实辅助技术与原生动画。此条是保留基准，不重新授权更改 G01。
- 代码：[src/gui/feedback.rs:19](../../../src/gui/feedback.rs#L19) · [src/gui/feedback.rs:21](../../../src/gui/feedback.rs#L21) · [src/gui/feedback.rs:555](../../../src/gui/feedback.rs#L555) · [src/gui/feedback.rs:585](../../../src/gui/feedback.rs#L585) · [src/gui/feedback.rs:676](../../../src/gui/feedback.rs#L676) · [src/gui/motion.rs:13](../../../src/gui/motion.rs#L13)

## 代码精简

### [R01](index.html#R01) · 一个开关绑定了两份保存逻辑

P1 · 源码推断 · 过滤生图工具 › 同一控件两次注册。同一个过滤生图工具开关注册两次切换回调。一处读取控件，一处读取事件，两处都启动线程保存，并在保存结束前请求刷新。可能引起重复写入或版本冲突。

- 建议：只保留读取本次事件值的一处绑定，沿用保存回执刷新。保留配置版本核对，不添加防抖计时器掩盖重复绑定。
- 验收：记录一次切换触发的保存次数；成功只刷新一次，模拟写入失败只出现一次失败提示且恢复真实值。快速连续切换以最终实际值为准。
- 边界：源码确认两次注册；wxDragon 可累加回调。未对真实配置写入，不能断言每台设备必然双写。
- 代码：[src/gui.rs:1700](../../../src/gui.rs#L1700) · [src/gui.rs:1701](../../../src/gui.rs#L1701) · [src/gui.rs:1706](../../../src/gui.rs#L1706) · [src/gui.rs:1807](../../../src/gui.rs#L1807) · [src/gui.rs:1812](../../../src/gui.rs#L1812) · [src/gui/ai_gateway.rs:345](../../../src/gui/ai_gateway.rs#L345)

### [R02](index.html#R02) · 旧日志表被隐藏了，保存策略却还在看旧开关

P1 · 源码推断 · 请求日志 › 隐藏列表与刷新。主界面创建 13 列旧表后隐藏。导航激活新列表，同时将旧标志固定为 false。旧定时器、详情回调和空槽轮询仍在；保存策略成功时也检查旧标志，当前列表可能没有立即刷新。

- 建议：让当前请求浏览器决定是否刷新。移除旧表、旧轮询和只为旧表服务的结果槽与回调。保留记录开关、停用说明、共用数据类型与详情 API。
- 验收：首页和非首页修改策略后检查结果；双击详情、禁用记录、筛选和再次进入均正常。确认无旧表轮询，仍可查看已有记录。
- 边界：旧路径没有同时查询两次。问题是保留无入口实现并误用它的状态，不是双倍网络开销。
- 代码：[src/gui.rs:1281](../../../src/gui.rs#L1281) · [src/gui.rs:1910](../../../src/gui.rs#L1910) · [src/gui.rs:1929](../../../src/gui.rs#L1929) · [src/gui.rs:2051](../../../src/gui.rs#L2051) · [src/gui.rs:2099](../../../src/gui.rs#L2099) · [src/gui/request_browser.rs:241](../../../src/gui/request_browser.rs#L241) · [src/gui/request_browser.rs:252](../../../src/gui/request_browser.rs#L252)

### [R03](index.html#R03) · 概览反复读取资源库，但图上没有对应节点

P2 · 源码推断 · 状态概览 › 资源计数。客户端概览可见时还会额外读取资源库，重绘时遍历计算 Skill 和 MCP。现有绘图入口使用模型、渠道等节点，没有消费这两项数据。

- 建议：移除只供概览使用的资源请求、缓存、计数和无消费者的绘图字段。保留活动状态、模型刷新、专用资源管理与后端接口。
- 验收：概览停留 15 秒检查请求来源，确认图上四个节点、状态、点击和切页可用。专用管理或恢复入口仍可独立取数据。
- 边界：可见范围和调用链来自源码，未在运行实例上抓取请求；实际节省多少时间尚未量化。
- 代码：[src/gui/clients.rs:675](../../../src/gui/clients.rs#L675) · [src/gui/clients.rs:708](../../../src/gui/clients.rs#L708) · [src/gui/clients.rs:1285](../../../src/gui/clients.rs#L1285) · [src/gui/clients.rs:1408](../../../src/gui/clients.rs#L1408) · [src/gui/clients.rs:1420](../../../src/gui/clients.rs#L1420) · [src/gui/visual.rs:934](../../../src/gui/visual.rs#L934) · [src/web/desktop.rs:399](../../../src/web/desktop.rs#L399)

### [R04](index.html#R04) · 五个客户端仍各自创建两张不能切入的资源页

P2 · 源码推断 · 客户端 › 不可达资源页。主窗口按客户端逐个挂载 Skill、MCP 页面，创建控件、绑定事件并放入遍历列表。导航按钮隐藏，页签切换也拒绝这两个索引。

- 建议：停止为这两个不可见入口装配完整控件，先保留稳定页签位置。移除只为它们服务的装配和遍历代码，不删独立管理、恢复入口或资源后端。
- 验收：逐个客户端验证模型、接入设置、状态概览、管理及帮助跳转；另验 Dumpling-MCP 和恢复功能。确认辅助入口没有依赖后再清掉容器。
- 边界：按当前可见客户端与每端两次挂载静态计数，不等于已测量的启动加速。与 R03 的概览读取分开决定。
- 代码：[src/gui.rs:1365](../../../src/gui.rs#L1365) · [src/gui.rs:1369](../../../src/gui.rs#L1369) · [src/gui.rs:1374](../../../src/gui.rs#L1374) · [src/gui/client_header.rs:275](../../../src/gui/client_header.rs#L275) · [src/gui/clients.rs:1438](../../../src/gui/clients.rs#L1438) · [src/gui/resources.rs:313](../../../src/gui/resources.rs#L313) · [src/gui/resources.rs:322](../../../src/gui/resources.rs#L322) · [src/gui/resources.rs:609](../../../src/gui/resources.rs#L609)

### [R05](index.html#R05) · 入口已下线，约 205 行旧安全设置窗口仍然保留

P2 · 源码推断 · 个人资料 › 已撤下的安全设置。旧安全设置函数在桌面端没有调用者，通知邮箱编辑又只从该函数进入。一条失去入口的私有调用链仍包含多步表单、回执和确认。

- 建议：删除旧安全设置及其专用通知邮箱编辑函数，边界止于密钥表单之前。保留个人资料只读展示、付款共用窗口、站点接口及已有数据。
- 验收：重新检索私有调用链和平台条件；核对个人资料通知邮箱计数、密钥编辑和继续付款。不删账号安全能力或服务器接口。
- 边界：静态定位到 security → notify_email → notify_email_loaded 三个函数。计数按当前源码的 1162 至 1366 行，不等于二进制可缩减大小。
- 代码：[src/gui/squad.rs:1162](../../../src/gui/squad.rs#L1162) · [src/gui/squad.rs:1176](../../../src/gui/squad.rs#L1176) · [src/gui/squad.rs:1187](../../../src/gui/squad.rs#L1187) · [src/gui/squad.rs:1196](../../../src/gui/squad.rs#L1196) · [src/gui/squad.rs:1202](../../../src/gui/squad.rs#L1202) · [src/gui/squad.rs:1367](../../../src/gui/squad.rs#L1367)

### [R06](index.html#R06) · 八类厂商各复制了一遍模板选择和锁定流程

P2 · 源码推断 · 新增与编辑厂商 › 模板切换。多组回调反复捕获相同控件，再调同一个套用函数。新增页与编辑锁定页都维护一轮厂商列表，变更容易只改一处。

- 建议：把预设与单选控件列成一个局部表，循环绑定现有套用和锁定函数。保留不同厂商的协议、地址和专用字段差异，不另建通用表单系统。
- 验收：逐个切换八种模板，验证名称、候选地址、密钥清空、特殊协议和编辑锁定。保留防重入及 W03 的重名提示更新。
- 边界：只合并重复装配。编辑对象身份、版本校验和模板互斥处理不是应删除的重复保护。
- 代码：[src/gui.rs:3331](../../../src/gui.rs#L3331) · [src/gui.rs:3374](../../../src/gui.rs#L3374) · [src/gui.rs:3417](../../../src/gui.rs#L3417) · [src/gui.rs:3633](../../../src/gui.rs#L3633) · [src/gui.rs:4313](../../../src/gui.rs#L4313) · [src/gui.rs:4362](../../../src/gui.rs#L4362)

### [R07](index.html#R07) · 空闲时每 150 毫秒仍更新整组按钮

P2 · 源码推断 · 会话编辑器 › 按钮状态。计时器处理消息后无条件更新操作按钮，即使没有新消息。应用新状态时也会更新一次。空会话判断草稿是否为空时可能读取整段文字。

- 建议：保留收消息和恢复窗口所需的计时器。把按钮更新放到消息、任务、选择和输入实际变化的位置，草稿只判断是否为空，不为判空复制正文。
- 验收：长草稿、清空、发送失败、任务开始或停止、切换会话和窗口恢复分别核对。不能丢掉 S02 的空会话禁用或异步回执保护。
- 边界：静态路径确认轮询与重复更新，没有测 CPU 占用，不能承诺性能提升比例。
- 代码：[src/gui/assistant.rs:1177](../../../src/gui/assistant.rs#L1177) · [src/gui/assistant.rs:1633](../../../src/gui/assistant.rs#L1633) · [src/gui/assistant.rs:1661](../../../src/gui/assistant.rs#L1661) · [src/gui/assistant.rs:1754](../../../src/gui/assistant.rs#L1754) · [src/gui/assistant.rs:1933](../../../src/gui/assistant.rs#L1933)

### [R08](index.html#R08) · 旧标签页图标工厂和两个赋值助手已无调用者

P2 · 源码推断 · 旧标签图标 / 厂商控件。旧主标签图标函数没有入口。配套客户端与 Dumpling 位图助手只有这处调用。另外两个厂商控件赋值函数在产品和示例中只剩定义。

- 建议：移除无引用的旧图标装配、专用缓存分支和两个赋值助手，保留仍使用的品牌资源、通用绘图和文本清理函数。先核对各平台与示例的编译条件。
- 验收：对照桌面侧栏、托盘和各客户端图标，验证厂商预设切换与名称清理。碰到其他平台或示例仍有引用则保留对应实现。
- 边界：按源码和示例交叉查找，没有把全部未使用警告当作死代码。未实际删除或编译精简版。
- 代码：[src/gui.rs:2359](../../../src/gui.rs#L2359) · [src/gui.rs:2365](../../../src/gui.rs#L2365) · [src/gui.rs:2386](../../../src/gui.rs#L2386) · [src/gui/widgets.rs:571](../../../src/gui/widgets.rs#L571) · [src/gui/widgets.rs:582](../../../src/gui/widgets.rs#L582) · [src/gui/provider.rs:4](../../../src/gui/provider.rs#L4) · [src/gui/provider.rs:11](../../../src/gui/provider.rs#L11)

### [R09](index.html#R09) · 新列表还没换好，就用旧行算了一次按钮状态

P2 · 源码推断 · 组织列表 › 结果刷新。渲染结果时先设为就绪并判断按钮，随后才替换内部行数据，再判断一次。第一次会读取旧行，第二次才对应新数据。

- 建议：保持未就绪直至表格、行快照和详情数据全部替换，再按当前选择统一计算一次按钮。保留选中对象、权限和提交前的再次核对。
- 验收：验证切换部门、空结果、重排与删除当前行。刷新途中不可操作旧对象，最终详情和选中行一致。
- 边界：两次调用在同一函数内可见。未证明存在可见闪动或误操作；不删除跨异步边界的必要保护。
- 代码：[src/gui/squad/organization.rs:460](../../../src/gui/squad/organization.rs#L460) · [src/gui/squad/organization.rs:461](../../../src/gui/squad/organization.rs#L461) · [src/gui/squad/organization.rs:480](../../../src/gui/squad/organization.rs#L480) · [src/gui/squad/organization.rs:481](../../../src/gui/squad/organization.rs#L481) · [src/gui/squad/organization.rs:482](../../../src/gui/squad/organization.rs#L482)

### [R10](index.html#R10) · 不是所有「再检查一次」都能安全删除

建议保留 · 源码推断 · 草稿、厂商、连接码 › 相似判断。编辑时验证输入，真正写入时再核对对象和版本；连接码显示有效期，复制时再看截止时间。两次检查之间，文件、对象或时间都可能已经改变。

- 建议：保留提交前校验、账号归属、异步回执匹配、付款报价核对和到期判断。能合并的是同一时刻同一数据上的重复计算，以及面向用户的重复错误。
- 验收：模拟外部改名、删除、回执晚到和时间刚好越过截止点。不得覆盖外部改动、串账号或复制过期码，用户只收到一条能行动的提示。
- 边界：用实际保护路径作为清理边界。这里不改已暂缓的 C10 文案，也不增加任何确认窗口。
- 代码：[src/gui.rs:3797](../../../src/gui.rs#L3797) · [src/gui/clients/model_edits.rs:150](../../../src/gui/clients/model_edits.rs#L150) · [src/gui/remote_connection.rs:478](../../../src/gui/remote_connection.rs#L478) · [src/gui/squad.rs:624](../../../src/gui/squad.rs#L624)
