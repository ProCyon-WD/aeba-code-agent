# CodeAgent 源码导览与审批接入分析

## 先定位要改的代码

用户提交一个编程任务后，Core 负责决定何时请求模型、如何组装上下文、哪些工具可以执行，以及如何把结果送回下一轮。客户端负责提交请求、展示事件、回答审批。当前三个快照覆盖了后端、Rust SDK 和所依赖的框架与契约，完整 TUI 需要另外获取。

| 需求 | 首选入口 | 改动范围 |
| --- | --- | --- |
| 调整会话排队、模型轮次、停止条件 | [agent-runtime v2](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/) | Core 执行与调度 |
| 更换模型接入或组装上下文 | [模型域](../AgentCore/crates/core/plugins/model-management/) 与 [会话管理](../AgentCore/crates/core/plugins/context-management/session-management/) | 区分提供方适配、模型选择和上下文裁剪 |
| 加工具或处理工具结果 | [工具运行时](../AgentCore/crates/core/plugins/tools-and-extensions/tool-runtime/) 与 [文件工具](../AgentCore/crates/core/plugins/tools-and-extensions/tool-fs/) | 工具自身定义有效参数、目标路径和实际操作 |
| 做个性化审批 | [permission](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/) 与 [permission-approval](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/) | 优先复用 Core 内已有策略与审批事件 |
| 调整团队协作与子代理权限 | [agent-team](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-team/src/) 与 [subagent](../AgentCore/crates/core/plugins/execution-and-scheduling/subagent/src/) | 两个插件分别管理团队和子代理生命周期 |
| 修改通用协议或插件运行机制 | [AgentContracts](../AgentContracts/crates/) 与 [AgentCordis](../AgentCordis/crates/) | 共享协议变化再改 Contracts。框架行为变化再改 Cordis |

[插件清单](../AgentCore/contracts/core-plugins.json) 共 84 项，81 项能对应到实际 Cargo 包，3 项预留。清单覆盖 8 个业务域和 3 个根层插件。原 README 中总计 54、已交付 47 的统计落后于本快照。插件有实现并不代表当前启动配置一定会挂载它。

## 一次任务怎样执行

以 v2 的普通异步输入为例。[进程入口](../AgentCore/apps/server/src/main.rs) 按构建特性转给 [CLI 启动逻辑](../AgentCore/crates/core/bootstrap-cli/src/cli/process.rs)。Core 通过 Cordis 装配插件，并通过类型化服务调用业务实现。HTTP 会话接口与工具插件通过公共契约协作。

```mermaid
flowchart TD
    A["客户端提交 prompt_async"] --> B["会话控制器校验工作区、模型和权限模式"]
    B --> C["运行时排队或启动"]
    C --> D["组装上下文并请求模型"]
    D --> E{"包含工具调用？"}
    E -->|否| F["结算本轮并返回事件"]
    E -->|是| G["改写并校验参数，检查权限"]
    G -->|允许| H["执行前检查和工具执行"]
    G -->|询问| I["Hook 或交互审批"]
    I -->|批准| H
    G -->|拒绝| J["处理拒绝或工具结果"]
    I -->|拒绝| J
    H --> J
    J --> K{"是否继续？"}
    K -->|是| D
    K -->|否| F
```

图中省略了取消、异常恢复、审批移交及多工具并发分支。异步接口会先返回受理回执，最终结果随会话事件到达。

1. [submit_prompt](../AgentCore/crates/core/plugins/session-controller/src/api/prompt_async.rs) 接受 `POST /api/v2/session/{sessionID}/prompt_async`，准备输入、工具策略与权限模式，再调用 `run_agent`。
2. [controller](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/runtime/controller.rs) 和 [worker](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/runtime/worker.rs) 接管任务。[run_fresh_turn](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/loop_runtime/runner/lifecycle.rs) 按顺序组装上下文、请求模型，并在存在工具调用时执行工具。审批恢复可以直接回到待处理的工具调用。
3. [model_request](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/loop_runtime/phases/model_request.rs) 通过模型服务发起流式请求。[prepare_tool 与 invoke_tool](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/loop_runtime/tools/runtime.rs) 将模型选中的工具交给工具运行时。
4. [append_tool_results](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/loop_runtime/session/settlement.rs) 按调用顺序将工具结果写回会话。[check_turn_end](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/loop_runtime/runner/decision.rs) 决定是否继续。客户端可通过 [v2 事件接口](../AgentCore/crates/core/plugins/interfaces-and-services/sdk-integration/src/plugin/event_http.rs) 读取进度。

**内核切换。** [mount_agent_runtime](../AgentCore/crates/core/bootstrap-runtime/src/service/runtime_plugins.rs) 默认装配 v2。[AgentKernelStartup](../AgentCore/crates/core/bootstrap-agent-kernel/src/lib.rs) 的 `enabled` 和 `facade` 默认均为 false。只有两者同时为真，公开运行时才切到新内核。若只改新内核的策略适配器，默认用户路径不会获得该改动。新内核还使用独立的[审批桥](../AgentCore/crates/core/bootstrap-agent-kernel/src/approval_bridge.rs)，应单独验收。

## 工具审批的实际顺序

[工具运行时的 work](../AgentCore/crates/core/plugins/tools-and-extensions/tool-runtime/src/runtime/engine.rs) 先改写并校验参数，保存有效入参和工具声明的目标路径，再汇总 Before 处理器。权限插件是其中一个决策来源。汇总后如需询问才进入 Ask。获得批准后仍须经过执行前检查，执行后还有结果处理。

| 步骤 | 现有行为 | 源码 |
| --- | --- | --- |
| 系统与规则 | 解析会话工作目录，检查系统白名单。进入规则分支时，拒绝规则可提前终止，无目标路径的只读操作有单独分支 | [evaluate_permission_core](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_evaluate/evaluate_permission.rs) |
| 询问来源 | 内置询问、用户显式询问、没有匹配规则都可能返回 Ask。内置询问还涉及内容级覆盖 | [evaluate_permission_rules](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_rules/manage_permission_rules.rs) |
| 模式与模型 | default 可放行工作目录内的只读操作。auto 在规则返回 Ask 时尝试分类，支持允许、拒绝或询问 | [权限模式](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_modes/) |
| 结果收敛 | 模式判断后仍有路径检查，适用范围由模式决定。非交互场景未决询问会被拒绝。决策还可经事件改写 | [权限求值](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_evaluate/) |
| 用户审批 | PermissionRequest Hook 可程序化答复。进入实际交互请求后可选择一次批准、始终允许或拒绝 | [Hook 处理](../AgentCore/crates/core/plugins/tools-and-extensions/hook-management/src/plugin/tool_runtime.rs) 与 [审批实现](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/src/permission_approval/handle_tool_execute_ask.rs) |

当模型服务可用且未配置其他分类器时，[插件装配](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/plugin/permission_evaluate.rs) 为 auto 使用 Small 模型角色。[分类提示](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_modes/model_auto_classifier.rs) 将工具名和入参组合后截取前 4,000 个字符，没有显式加入原始用户请求。若需要判断操作与用户意图是否一致，应另外核对输入和工具调用的关联。

## 后续接入 AEBA 的建议

**以下均为设计建议，本次导入没有改变运行时行为。**

1. **第一步先观察。** 订阅[审批事件](../AgentCore/crates/core/contracts/permission-contracts/src/events.rs)，用 `request_id` 关联 asked、resolved 及 effect_resolved。再按会话和可用的 `call_id` 关联[工具结果](../AgentContracts/crates/tool-execution-contracts/src/services/tool_runtime.rs)。区分用户答复、授权实际生效、工具执行结果。无法关联、超时、取消和自动放行都不应推断为用户授权。
2. **先区分两种 Ask。** 用户明确要求每次询问时须保留该要求。对无规则命中的兜底 Ask，才考虑在进入模式判断前匹配用户已激活的基线。当前规则结果把不同原因都归到 Ask，建议增加类型化来源，避免解析提示文案。当前求值只取 `policies.first()`，简单追加一个策略不会生效。
3. **限定范围。** 首版可只考虑交互式主会话的 default 与 auto、内置 [Write](../AgentCore/crates/core/plugins/tools-and-extensions/tool-fs/src/write.rs) 和 [Edit](../AgentCore/crates/core/plugins/tools-and-extensions/tool-fs/src/edit.rs)。以主体、工作区、可信工具来源、操作及物理路径为匹配条件。处理相对路径、父目录软链、大小写、目标变化和撤销，匹配失败回到原审批。继续执行模式限制、路径安全、其他 Before 处理器与工具自身检查。plan、dontAsk、无人值守任务及 Shell 单独评估。
4. **分开评估两种收益。** PermissionRequest Hook 可用来试验减少人工弹窗，但此时 auto 可能已经调用模型。要评估模型成本，应在规则层做只读试算，分别记录潜在命中数、实际可减少的分类调用、用户拒绝与基线冲突数。再决定是否开启规则匹配豁免。

**证据保存。** 默认 v2 审批插件使用 [MemoryStoreFactory](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/src/plugin/permission_approval.rs)。[会话转录](../AgentCore/crates/core/bootstrap-runtime/src/service/runtime_plugins.rs) 在会话根目录的 `projects/` 下记录 JSONL，其他部分状态由 SQLite 保存。离线学习需要独立保存最小审批证据，不能假设重启后可从转录完整还原人工决定。避免保存文件正文、密钥和完整工具参数。现有 `always_allow_plan` 对 Write 和 Edit 默认按工具名写入项目本地配置，粒度宽于单文件授权。

**多代理。** [子代理权限处理](../AgentCore/crates/core/plugins/execution-and-scheduling/subagent/src/permission.rs) 会对登记为无人值守的后台或 fork 运行将未决询问改为拒绝，显式 bubble 是例外。[团队插件](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-team/src/lib.rs) 在 `team.enabled` 打开时注册 TeamCreate、Teammate、TeamMessage、TeamDelete。后续研究派生授权、跨成员消息和共享资源时，要分别保留发起者、实际执行者、目标与会话归属，防止主会话的偏好自动扩大到团队成员。
