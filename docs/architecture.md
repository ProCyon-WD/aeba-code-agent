# CodeAgent 源码导览与审批接入分析

## 先定位要改的代码

用户提交一个编程任务后，Core 负责决定何时请求模型、如何组装上下文、哪些工具可以执行，以及如何把结果送回下一轮。客户端负责提交请求、展示事件、回答审批。当前三个快照覆盖了后端、Rust SDK 和所依赖的框架与契约，完整 TUI 需要另外获取。

| 需求 | 首选入口 | 改动范围 |
| --- | --- | --- |
| 调整会话排队、模型轮次、停止条件 | [agent-runtime v2](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-runtime/src/v2/) | Core 执行与调度 |
| 更换模型接入或组装上下文 | [模型域](../AgentCore/crates/core/plugins/model-management/) 与 [会话管理](../AgentCore/crates/core/plugins/context-management/session-management/) | 区分提供方适配、模型选择和上下文裁剪 |
| 加工具或处理工具结果 | [工具运行时](../AgentCore/crates/core/plugins/tools-and-extensions/tool-runtime/) 与 [文件工具](../AgentCore/crates/core/plugins/tools-and-extensions/tool-fs/) | 工具自身定义有效参数、目标路径和实际操作 |
| 做个性化审批 | [permission](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/) 与 [permission-approval](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/) | [AEBA 插件](aeba.md) 通过未命中规则扩展服务补充允许票，监听交互审批事件 |
| 调整团队协作与子代理权限 | [agent-team](../AgentCore/crates/core/plugins/execution-and-scheduling/agent-team/src/) 与 [subagent](../AgentCore/crates/core/plugins/execution-and-scheduling/subagent/src/) | 两个插件分别管理团队和子代理生命周期 |
| 修改通用协议或插件运行机制 | [AgentContracts](../AgentContracts/crates/) 与 [AgentCordis](../AgentCordis/crates/) | 共享协议变化再改 Contracts。框架行为变化再改 Cordis |

[插件清单](../AgentCore/contracts/core-plugins.json) 共 85 项，82 项能对应到实际 Cargo 包，3 项预留。清单覆盖 8 个业务域和 3 个根层插件。原 README 中总计 54、已交付 47 的统计落后于本快照。插件有实现并不代表当前启动配置一定会挂载它。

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

## AEBA 的接入位置

[通用契约](../AgentCore/crates/core/contracts/permission-contracts/src/rule_fallback.rs) 将服务输入限定为运行时身份、权限模式、真实注册来源、工作目录、目标路径、覆盖标记和关联 ID。服务只能给出允许或放弃判断。权限引擎以结构化的未命中结果决定是否咨询服务，既有策略默认有明确结果。扩展插件缺失时原生路径仍可用。

[AEBA 插件](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/) 默认在权限插件之前挂载。权限插件通过 Cordis 的 `lease_visible` 在每次调用时获取回退服务，调用结束即释放租约。运行期间卸载或重新挂载服务不会重装权限插件，会话和运行规则及各自的版本继续保留，直到对应作用域结束。用户开关保存在独立数据库中。准入、失败回退、规则审阅和示例见 [AEBA 操作说明](aeba.md)。

本次同时修正了一个影响原生审批的作用域问题。带 run ID 的调用原来会重复读取运行规则，可能漏掉会话规则。现在先读会话，再读运行。这一修正即使在 AEBA 关闭时也生效。
