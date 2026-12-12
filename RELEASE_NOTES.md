# TianCaiSpaceHub V1.0.73

- ChatGPT / Codex 模型列表和增强启动只使用你在 Hub 里保存的选择。清空列表后不会再补入默认型号。
- GPT-6.3 Astra 支持持续模式（∞）。更新模型的上下文和工具能力，保留用户自定义的推理偏好。持续模式的实际执行取决于上游渠道支持。
- 修复未初始化 ChatGPT 或已恢复配置时，Hub 仍将 API 地址指向本机的问题。启动时恢复原地址，或移除旧版留下的 Hub 地址。

升级后，完全退出 ChatGPT，再从 Hub 点击「增强启动」，即可迁移旧版默认档位。若自定义过推理档位，可在客户端「设置 → 通用 → Persistent mode」开启入口，选中 GPT-6.3 Astra 后点击 ∞。

[模型与配置说明](https://github.com/soupdomplings/TianCaiSpaceHub/blob/v1.0.73/docs/dynamic-codex-models.zh-CN.md)
