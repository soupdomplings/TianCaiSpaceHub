# TianCaiSpaceHub v1.1.5

## 设置里分别管理两类日志

「设置 → 日志管理」显示请求日志、运行日志和总占用。两类默认各保留最近 3 天，可以分别设置保留天数、容量上限（MB）或关闭。比如请求日志保留 14 天，运行日志最多 256 MB。修改后点一次「保存」，后台随即检查。请求日志页移除了自动清理选项和两个删除按钮。

升级时保留旧版已关闭的清理和非默认上限。沿用旧默认值时，首次启动即按 3 天规则清理，删除过期请求也会减少本机用量统计。需要留存历史请先备份。[范围与兼容说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/ai-gateway-request-log-detail-patch.zh-CN.md#分开管理两类日志v115)

## 小分队网络状态

Windows 和 macOS 上，「天才小分队」的圆点显示主站连接结果：绿色为系统解析，黄色为备用入口，红色为连接失败，灰色为尚未确认。悬停可看原因、解析时间和脱敏地址，IPv4 隐藏最后两段，IPv6 隐藏最后四组。[状态说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/customizations/tiancai-squad-account.md#主站网络状态圆点v115) · [本地测试记录](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/releases/v1.1.5.md)

## 小分队主站连接

Windows 和 macOS 上，Hub 默认使用主站的 DNS 分配。若解析失败或超时，账户、导入和发往主站的模型请求可使用两个备用入口，稍后自动恢复系统解析。Windows 内置登录和付款窗口也可沿用已连通的主站入口。无需修改系统 DNS。由代理解析的连接及外部浏览器仍使用各自的网络设置。[使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/customizations/tiancai-squad-account.md#主站双入口解析v114) · [本地测试记录](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/releases/v1.1.4.md)

## 厂商模型可直接管理多模态输入

在「模型与渠道」编辑大模型厂商，模型列表右侧可直接开关「多模态」。已有和新增模型默认允许文字、图片和音频；关闭后只允许文字。同一模型重新获取时保留设置，映射名跟随上游模型。模型和接口实际支持的输入格式以厂商为准。[使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/dynamic-codex-models.zh-CN.md#厂商模型的多模态输入v113) · [本地测试记录](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/releases/v1.1.3.md)

## Windows 版 ChatGPT 支持回退

完全退出 ChatGPT，打开 Hub「ChatGPT / Codex → 客户端管理」，点击桌面版的蓝色版本号。选中旧版后点「下载并回退」。窗口较窄时入口显示为「回退」。

- 版本列表来自微软的 GitHub WinGet 仓库，只显示比本机更早的记录。安装包从 OpenAI 下载，按原应用架构匹配，下载时校验 SHA-256，安装前核验签名、包身份和版本。下载和校验期间可以取消。
- 只有 Windows 实际注册的版本与所选版本完全一致，Hub 才显示「已回退」。回退不恢复聊天记录或配置。Microsoft Store 之后仍可能自动更新。需要恢复新版可点「检查更新 → 更新」。

此功能适用于 Windows 上包含 Codex 的 ChatGPT 桌面版，不适用于 ChatGPT Classic 或独立 Codex CLI。[使用说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/customizations/client-management.md#windows-桌面版回退) · [测试与交付](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.1.5/docs/releases/v1.1.2.md)
