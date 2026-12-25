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

撤销后旧证据不会再次生成这条授权。AEBA 在每次调用预检时记下该目标最近一次撤销的规则 ID，保存批准时在写事务内复核。撤销前已入队的批准，以及撤销时仍在等待用户回复的旧请求，都不会给新候选提供批准证据。撤销后发起的新调用获得批准，才能重新生成候选，仍须人工激活。明确拒绝不受此限制。

`off` 停止新调用的证据采集和匹配，保留已有规则。关闭前已通过预检并建立关联的请求，明确拒绝仍会撤销对应规则，包括排队等待写入的拒绝。`on` 恢复未撤销的已激活规则，无需重启 Core。

如果调用在 `prepare` 阶段依靠 AEBA 直接获准，Tool Runtime 会在 `invoke` 阶段复核当前规则、开关和目标资格。此时授权已失效，就重新按原生权限判断，可能询问、拒绝或由当前模式自行决定。复核不重复累计命中数，也不重新执行工具或重放整组执行前 Hook。复核与文件系统写入不是原子操作。派发后的撤销不能保证中止已开始的执行。

### 管理命令的退出码

脚本可以直接使用退出码。成功信息写入标准输出，错误信息写入标准错误。

| 退出码 | 含义 | 示例 |
|---|---|---|
| `0` | 操作成功 | 查看帮助、成功激活、重复撤销已撤销的规则、学习结果为零条 |
| `1` | 操作未完成 | 规则不存在、激活目标并非候选、关闭时执行学习或激活、数据库访问失败 |
| `2` | 用法错误 | 未知命令、缺少参数、规则 ID 非正整数、未提供已有的绝对数据目录 |

## 启用 LLM 离线学习

这里的“离线”指异步处理已完成的审批。推理仍消耗 Token，模型也可能在远端。首次安装和从旧版升级都保留 `learner local`，避免未经选择就发送原文。确认模型、数据处理条件和预算后，在已开启 AEBA 的同一个数据目录执行以下命令。

```sh
"$AEBA" --data-dir "$DATA_DIR" learner llm
"$AEBA" --data-dir "$DATA_DIR" learn-interval 10
"$AEBA" --data-dir "$DATA_DIR" auto-learn on
"$AEBA" --data-dir "$DATA_DIR" learn-status
```

Core 必须运行并配置可用的模型。学习器通过宿主的 `ModelRole::Small` 和 `LlmRuntimeService` 发起无工具的辅助请求，使用部署级模型选择，不绑定聊天会话。未单独配置 Small 时，宿主可能选用默认模型，计费以实际路由为准。AEBA 不另存 API 密钥。

- 自动模式累计 10 条待学习批准触发，`learn-interval N` 可设为 1 到 1000。最早一条等待满 60 秒也触发。后台约每 2 秒检查一次到期工作，阈值按同一数据目录累计，分批时严格隔离主体与工作区，每个请求最多 8 条。
- 手动模式先执行 `auto-learn off`，再执行 `learn`。后者把截至此刻的待学习记录排队，返回成功只表示队列已更新。Core 未运行时下次启动再处理。观察 `learn-status`，待 `queued=0 running=false` 且无错误后用 `review` 查看。之后新到的证据仍可使 `pending` 大于零。
- `auto-learn off` 取消当前排队工作及在途结果，保留待学习的证据，仍可手动学习。全局 `off` 或切回 `learner local` 还会清空待学习记录的原文。已经发送的请求可能仍计费。切换学习器保留现有规则及自动开关，已消费的历史不会重新分类。要停止使用旧授权请另行 `revoke ID`。

### 模型如何生成候选

[学习提示词和输出校验](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/learning.rs) 将新证据编码为 JSON。每项只有批内序号、操作、工作区相对路径、本批同目标批准数加上先前被模型选中的支持数，以及可用的用户原文。模型只可引用批内序号。主体、工作区、操作和精确目标都由本地已验证的审批决定。

| 情形 | 本地处理 |
| --- | --- |
| 同一次运行明确提出长期授权，例如“以后允许编辑 src/main.rs”，并实际批准 | 模型选择 `ongoing`，逐字引用完整原文且包含该相对路径，经校验后生成 `source=explicit` 候选 |
| 同一精确目标多次获批，模型判为可重复偏好 | 第一次仅保留支持证据。至少两条独立批准均被选中才生成 `source=inferred` 候选 |
| 限本次、限会话、无法用精确规则表达或模型不选 | 跳过。有效的空数组表示本批没有合适证据，未选中的批准不计支持数 |
| 只有用户原文、工具成功、自动审批结果或 AEBA 规则命中 | 缺少可信的用户批准，无法单独生成候选 |

明确拒绝和手动撤销立即清除该目标未消费证据及历史支持。模型晚到的结果不能恢复这批证据。已有候选或激活规则再次获得明确批准，只累加审批计数。自然语言限制的识别可能误判，尤其在未能关联原文时。请核对每条候选的目标与操作，只有执行 `activate ID` 才会放行。

### 数据和用量

开启 `learner llm` 后才尝试关联宿主标为用户输入的纯文本。要求会话和运行 ID 精确对应，最多 4096 UTF-8 字节。无法关联、存在混合附件、原文被改写、检测到运行中追加指令或旧记录缺少原文时，只使用可核验的操作证据。不会回读历史聊天。原文自身可能包含敏感信息、绝对路径或代码，请先核对发送范围。成功处理后清空证据行中的原文字段，不承诺物理擦除。无人处理或模型失败期间原文会留存在本地。

`learn-status` 各字段按数据目录统计。实验前后取差值。

| 字段 | 含义 |
| --- | --- |
| `pending`、`queued`、`running` | 未消费的批准数、已调度范围内的待处理数、是否持有有效批次租约 |
| `calls`、`input_tokens`、`output_tokens`、`cached_input_tokens`、`cost_micros` | 已记录的批次尝试次数和提供方上报的用量。尝试包括找不到模型等错误，缓存输入已包含在输入中。`unreported` 统计没有可用 Token 数的尝试，包括未发出请求或输入输出同时为零的情况。零值不能证明免费 |
| `failures`、`retry_at`、`last_error` | 连续失败数、下次重试的 Unix 秒数、最近错误码。失败后分别等待 30、120 秒，连续 3 次失败暂停，排查后手动 `learn` 重试 |
| `skipped` | 本地校验未通过而跳过的证据行数，例如目录外或含通配符的旧路径 |

`model_selector`、`model_role`、`model_runtime` 优先检查宿主服务和部署模型。`model_call`、`model_timeout` 检查模型连通性与配额。`model_output`、`invalid_response` 检查输出是否截断或不符合 JSON 协议。单次请求限时 45 秒。失败保留待处理证据，不会自动退回本地计数生成候选。

### 架构变更说明

学习的模型请求与权限判断共用宿主服务，分别运行在独立任务中。SQLite 先领取批次，释放事务后请求模型，再用事务复核批次和逐条证据。多进程用 90 秒租约及递增编号防止重复提交，崩溃后可重新领取，极端情况下可能重复计费。数据库在新版管理命令或首次证据写入时从 v1 事务升级到 v2，保留既有规则和命中数。升级前备份，避免新旧 Core 混用。

新增职责集中在 AEBA 插件内，包括原文关联、模型调用与校验、持久化调度、用量和迁移。相应更新该插件的生产代码行数基线，公共接口数量和模块连通性保持不变。未修改原生权限裁决、宿主服务契约及其他插件的基线。

## 学习与存储

- 默认 `learner local` 使用本地 SQL 按精确目标分组。`learn` 同步处理新增批准，自动模式随批准生成候选，不调用模型。相同请求只计一次。两种学习器都不会自动扩大到目录或导入旧会话。
- `auto-learn on` 开启自动生成候选，`auto-learn off` 恢复手动学习。任何模式下都必须明确执行 `activate ID`。请仅在可信本机管理终端执行，保护好宿主数据目录和系统账号权限。
- 仅对通过资格检查的调用关联会话、工具调用 ID、请求 ID、主代理、工具类型及有效路径。原生规则未命中且预检成功时，明确批准一次或始终允许均可作候选证据，审批同意与工具执行成功是两件事。原生“始终允许”另有自己的授权效果，撤销 AEBA 规则不会撤销原生授权。
- 尚未进入询问阶段的预检记录保留最多 30 分钟。已关联的审批请求在插件运行期间保留到收到终态事件。明确拒绝会使相同目标的候选或激活规则失效。提前到达的终态在有界缓存中等待询问，只有身份、作用域、请求和精确目标对应时才消费。重复事件不重复计数。超时、取消、模型判断和无法关联的事件不产生证据。SDK 或 HTTP 省略 `reply` 仍会拒绝当次调用，但不计为用户明确拒绝。
- 原生 Ask 只登记可信调用的拒绝关联，保留原生权限优先级。扩展判断超时也会保留已提交的关联任务。两者都不能凭一次拒绝关联授予权限，或仅根据事件中的文件名撤销规则。
- 匹配与记录使用有界队列。队列已满或服务不能在 250 毫秒内返回时，当前调用走原生审批。未关联记录、关机时尚未写入的观察或繁忙时的证据可能丢失。若事件队列或关联容量耗尽、存储检查失败或明确拒绝无法保存，当前插件实例暂停豁免并记录 `aeba_suspended` 及原因。请核查审批记录与存储，手动撤销受影响的授权后再重启。
- 数据库位于宿主目录下的 `aeba/aeba.sqlite3`。管理端负责首次初始化，升级时一并安装索引。已升级的数据库在查看学习进度、关闭状态检查和只读复核时均不请求写锁。精确匹配与复核都通过当前规则的部分索引查找。数据库中包含本地路径、作用域、会话及请求 ID、证据、状态和计数，不另存工具参数正文和模型输出。LLM 模式会在待学习记录中临时保存可用的用户原文。Unix 下目录和数据库仅允许本用户访问。不要将数据库放入受项目控制的目录或提交到仓库。

## 决策边界

1. Core 保留原生白名单和已有规则。仅在规则完全未命中时向可选的 [PermissionRuleFallbackService](../AgentCore/crates/core/contracts/permission-contracts/src/rule_fallback.rs) 请求允许票。按调用获取服务租约，动态卸载或重新挂载扩展不重建原生会话和 run 规则。显式 Ask 继续原有模式逻辑，在 auto 下仍可能由模型判断。原生 Deny 不允许被 AEBA 覆盖。
2. [权限入口](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_evaluate/rule_fallback.rs) 只接收带完整身份的交互式主代理调用。仅 default 和 auto 支持。使用宿主的启动模式判断是否交互，共用同一交互宿主和主代理身份的 SDK 请求可能参与，不能靠这项检查证明键盘输入者的身份。
3. [匹配器](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/matcher.rs) 只接受内置 Write 与 Edit 的真实注册来源。匹配范围是当前宿主数据目录、主代理角色、可选工作区标识、物理工作目录、完整物理目标路径与操作。创建、覆盖、局部编辑分别授权。新建要求父目录存在，覆盖或编辑要求文件存在。拒绝对目录外目标、链接路径、点文件、预定义敏感文件和不明确路径复用授权。敏感名称列表并不完备，审阅时仍需检查目标。
4. 匹配只补一张允许票。仍走当前权限模式、原有路径安全、其他工具策略及文件工具执行前检查。它不提供操作系统沙箱或文件系统级原子隔离。审批后若需复核，会重查规则并重新校验路径。
5. 首版覆盖默认执行链。未独立验收实验内核、TUI 或跨用户的远端部署。按主机用户隔离数据目录。相同 OS 权限下可写该数据库或能直接执行管理程序的进程属于信任边界之内。

## 回归测试

在完成本地依赖准备和 SDK 生成后运行以下命令。

```sh
cargo test --locked -p codeagent-plugin-aeba
cargo test --locked -p codeagent-plugin-permission --test permission_rule_fallback
cargo test --locked -p codeagent-plugin-permission-approval --test tool_permission_approval_chain --test permission_events --test permission_sdk_interfaces
cargo test --locked -p core-bootstrap --test integration -- host_assembly::aeba_ default_plan_order:: permission_events_stream::
```

首个测试组验证独立插件、事件关联、路径、持久化和离线学习。它通过本机回环模拟提供方，检查真实运行时的模型选择、请求格式、截断输出、异常响应和用量，无需在线密钥。第二组验证扩展的调用顺序及失败回退。第三组使用真实文件工具、权限插件和审批插件。它在 auto 模式下计数，检查命中创建规则后没有新增分类调用，并在 default 模式下验证已激活的编辑规则和关闭后的人工审批。第四组验证服务装配、启动顺序以及审批事件流。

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

插件回归包括模拟长时间等待后的明确拒绝、暂停后台写入后通过独立管理连接撤销，以及用真实 CLI 子进程验证退出码和规则状态。派发前复核覆盖授权有效、撤销和关闭三种情况。测试还覆盖乱序投递、数据库写锁竞争、拒绝入队后关闭插件、原生规则生命周期和 SDK 缺省回复。
