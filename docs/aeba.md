# AEBA 个性化审批

首版用于 CodeAgent 当前的交互式主代理。用户可以把过去批准过的文件操作审阅为精确规则，再明确选择是否长期授权。插件与自动学习默认均关闭，TUI 没有改动。

## 先在本机试用

从仓库根目录按照 [本地联调说明](../README.md) 准备同一份构建副本、测试夹具、本地依赖锁与 SDK。进入该副本的 AgentCore 目录，构建服务和管理工具。

```sh
cargo build --locked -p codeagent-core --bin codeagent
cargo build --locked -p codeagent-plugin-aeba --bin codeagent-aeba
```

启动这次构建的 Core。若已运行旧版常驻 Core，先完成原有会话并切换到新服务。管理命令的参数是 Core **已有的绝对数据目录**。默认常驻目录为 `$HOME/.cac`，如配置了 `CODEAGENT3_CONFIG_DIR` 或自定义宿主，请替换为实际目录。下例假定使用默认 Cargo 输出目录。

```sh
DATA_DIR="$HOME/.cac"
AEBA=./target/debug/codeagent-aeba
"$AEBA" --data-dir "$DATA_DIR" status
"$AEBA" --data-dir "$DATA_DIR" on
```

在同一数据目录的交互会话里，用内置 Edit 修改一个普通文件，实际出现审批时选择仅允许一次。若 auto 已自行裁决，没有用户回复就不会产生该次证据。验证时可在 default 模式下选择尚未配置过规则的文件。

```sh
"$AEBA" --data-dir "$DATA_DIR" learn
"$AEBA" --data-dir "$DATA_DIR" review
```

检查候选中的主体、工作区、操作、物理路径和支持证据条数。下例假设要授权的候选 ID 为 7，请使用自己审阅过的 ID。

```sh
RULE_ID=7
"$AEBA" --data-dir "$DATA_DIR" activate "$RULE_ID"
"$AEBA" --data-dir "$DATA_DIR" list
"$AEBA" --data-dir "$DATA_DIR" stats
```

再次编辑同一物理文件。若前置条件相同且无其他限制，命中后可省去此次权限分类或交互询问。其他 Hook 仍可以要求确认。命中统计按初次匹配计数，复核不重复计数。命中数不能直接换算成执行成功数、节省的 Token 或实际减少的提示次数。

```sh
"$AEBA" --data-dir "$DATA_DIR" revoke "$RULE_ID"
"$AEBA" --data-dir "$DATA_DIR" off
```

撤销后旧证据不会再次生成这条授权。新的用户批准可以生成新候选，需重新审阅。关闭会暂停采集与匹配，保留规则，重新打开后仍可使用未撤销的已激活规则。上述操作只影响后续判断，不能撤回已执行的写入。

## 学习与存储

- `learn` 对新增批准按精确目标分组。相同请求只计一次，学习不调用模型、不按目录扩大范围、不读取历史对话或文件内容。首版只采集开启后可关联的审批，尚未导入旧会话。
- `auto-learn on` 开启自动生成候选，`auto-learn off` 恢复手动学习。任何模式下都必须明确执行 `activate ID`。请仅在可信本机管理终端执行，保护好宿主数据目录和系统账号权限。
- 仅对通过资格检查的调用关联会话、工具调用 ID、请求 ID、主代理、工具类型及有效路径。明确批准一次或始终允许均可作候选证据，审批同意与工具执行成功是两件事。原生“始终允许”另有自己的授权效果，撤销 AEBA 规则不会撤销原生授权。
- 明确拒绝会使相同目标的候选或激活规则失效，超时、取消、模型判断和无法关联的事件不会授权。匹配与记录使用有界队列。队列已满或服务不能在 250 毫秒内返回时，当前调用走原生审批。未关联记录、关机时尚未写入的观察或繁忙时的证据可能丢失。若关联的拒绝无法入队或无法保存，当前插件实例暂停豁免。请检查存储，手动核对并撤销对应规则后再重启。
- 数据库位于宿主目录下的 `aeba/aeba.sqlite3`。其中包含本地路径、作用域、会话及请求 ID、证据、状态和计数，不保存工具正文、提示词或模型输出。Unix 下目录和数据库仅允许本用户访问。不要将数据库放入受项目控制的目录或提交到仓库。

## 决策边界

1. Core 保留原生白名单和已有规则。仅在规则完全未命中时调用可选的 [PermissionRuleFallbackService](../AgentCore/crates/core/contracts/permission-contracts/src/rule_fallback.rs)。显式 Ask 继续原有模式逻辑，在 auto 下仍可能由模型判断。原生 Deny 不允许被 AEBA 覆盖。
2. [权限入口](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_evaluate/rule_fallback.rs) 只接收带完整身份的交互式主代理调用。仅 default 和 auto 支持。使用宿主的启动模式判断是否交互，共用同一交互宿主和主代理身份的 SDK 请求可能参与，不能靠这项检查证明键盘输入者的身份。
3. [匹配器](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/matcher.rs) 只接受内置 Write 与 Edit 的真实注册来源。匹配范围是当前宿主数据目录、主代理角色、可选工作区标识、物理工作目录、完整物理目标路径与操作。创建、覆盖、局部编辑分别授权。新建要求父目录存在，覆盖或编辑要求文件存在。拒绝对目录外目标、链接路径、点文件、预定义敏感文件和不明确路径复用授权。敏感名称列表并不完备，审阅时仍需检查目标。
4. 匹配只补一张允许票。仍走当前权限模式、原有路径安全、其他工具策略及文件工具执行前检查。它不提供操作系统沙箱或文件系统级原子隔离。审批后若需复核，会重查规则并重新校验路径。
5. 首版覆盖默认执行链。未独立验收实验内核、TUI 或跨用户的远端部署。按主机用户隔离数据目录。相同 OS 权限下可写该数据库或能直接执行管理程序的进程属于信任边界之内。

## 回归测试

在完成本地依赖准备和 SDK 生成后运行以下命令。

```sh
cargo test --locked -p codeagent-plugin-aeba
cargo test --locked -p codeagent-plugin-permission --test permission_rule_fallback
cargo test --locked -p codeagent-plugin-permission-approval --test tool_permission_approval_chain
cargo test --locked -p core-bootstrap --test integration -- host_assembly::aeba_ default_plan_order:: permission_events_stream::
```

首个测试组验证独立插件、事件关联、路径和持久化。第二组验证扩展的调用顺序及失败回退。第三组使用真实文件工具、权限插件和审批插件。它在 auto 模式下计数，检查命中创建规则后没有新增分类调用，并在 default 模式下验证已激活的编辑规则和关闭后的人工审批。第四组验证服务装配、启动顺序以及审批事件流。

如果要运行完整的权限插件测试，原有的 `prompt_working_directories` 用例要求测试目录事先存在。可在独立的临时目录里运行，退出时自动清理。

```sh
(
  set -eu
  temp_root=$(mktemp -d)
  trap 'rm -rf "$temp_root"' EXIT
  export TMPDIR="$temp_root"
  for name in session configured later; do
    mkdir "$TMPDIR/codex-prompt-working-directories-$name"
  done
  cargo test --locked -p codeagent-plugin-permission
)
```

新增插件已登记在插件清单和架构规模基线中。权限契约与引擎的新增代码用于区分未命中和显式询问、校验身份、处理超时和复核。装配计划与生成目录随清单同步，未提高全局检查阈值。
