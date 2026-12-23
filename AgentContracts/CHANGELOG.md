# CodeAgentContracts changelog

## 待发布

`core-domain-events`：`EventEnvelope` 统一提供事件标识和时间的生成逻辑。

- `EventEnvelope::now(type, properties)` 生成按时间有序的事件标识和毫秒级 RFC 3339 时间；现有 `new(uuid, type, timestamp, properties)` 保留给固定元数据构造。
- `now_event_id`、`now_rfc3339` 和 `format_rfc3339_ms` 作为公共辅助函数导出，其他插件可以复用同一套规则，避免重复实现。

`agent-runtime-contracts` 和 `core-wire` 移除 Core 已停止发布的 `agent-runtime/loop.live_token` 和 `agent-runtime/loop.live_tool_phase` 事件契约。

- 这是 Rust 公共 API 的破坏性变更。直接引用旧事件、载荷或专用 Properties 类型的调用方需先移除引用。模型分片和工具进度可分别订阅 `agent-runtime/loop.llm_chunk_received` 和 `agent-runtime/loop.tool_call_progress`。
- `message.part.delta` 和 `message.part.updated` 的标准载荷保持不变。

`context-management-contracts`：新增会话真实工作目录查询入口 `SessionApi::get_session_cwd`。

- 读取 `SessionContext::session_cwd`（真实工作目录）：新建取创建目录，恢复取打开覆写 / 最后一次 `cd` / init 记录的目录；`change_cwd`（`cd`）更新它，`change_current_cwd`（worktree 等临时切换）只改 `get_cwd` 的当前工作目录、不改它。
- 带缺省实现返回 `SessionError::Internal("get_session_cwd is not supported")`：现有实现方与调用方无需修改。

`context-management-contracts`：新增会话运行时当前目录切换入口 `SessionApi::change_current_cwd`。

- 只更新会话工作区的 `cwd`（`get_cwd` 的值）并返回变更前的目录；不修改 `SessionContext::session_cwd`（真实工作目录）、`original_cwd`（创建目录）与 `session_project_dir`（数据目录），也不迁移会话数据。worktree 等临时工作目录切换走本入口。
- 带缺省实现，返回 `SessionError::Internal("change_current_cwd is not supported")`：现有实现方与调用方无需改动，未实现该入口的会得到「不支持」。

`boundary-wire`：边界协议升至 `1.2`，新增可选通知 `$/active`。

- 内核在插件实例创建和进程内活跃会话变化时，按插件下发 `ActiveNotify`；`active` 携带 `sessionID` 与 `cwd`，缺省表示该实例没有可用活跃会话。该通知属于边界协议自身，由单元运行时消费，不投给插件事件监听器、不进入补投队列。

模型调用在现有公开错误码中区分断流原因。内部仍为 `Truncated`，无法确认原因时返回 `truncated`。

- 已确认的原因包括 `connection_reset`、`connection_aborted`、`broken_pipe`、`unexpected_eof`、`tls_missing_close_notify`、`response_body_read_failed`、`missing_sse_terminal`、`missing_finish_reason`、`missing_usage`、`missing_body` 和 `internal_stream_ended`。按字符串匹配的消费方需兼容新值和历史值。
- `PublicModelError`、`LoopError` 和会话事件结构不变。诊断只供内部使用。直接构造 `RawUpstreamError` 时补 `diagnostics: None` 或使用默认初始化。
- 接入插件可通过 `ProviderErrorMapper` 解释当前路由的专属错误码。保留上游实际状态，由上下文模块判断是否压缩。

`context-management-contracts`：会话生命周期事件带出父会话与形态。

- `SessionCreatedPayload` 新增 `parent_session_id: Option<SessionId>` 与 `parent_type: ParentType`：新建会话（含子代理派发、团队成员）与 `fork_session` 派生出来的会话都在 `session/created` 里给出父会话与形态。订阅方（元数据初值、公共事件投影、状态重建）不必只依赖创建请求参数袋里的同名键，也不必回读注册表或转录。这是对实现方的破坏性变更：用结构体字面量构造该载荷的代码需要补充这两个字段。
- `SessionStateRestoredPayload` 新增 `parent_session_id: Option<SessionId>` 与 `parent_type: Option<ParentType>`：恢复（open / resume）出的会话在 `session/state-restored` 里带出同样的父子关系。父会话取「转录 init 记录 → 打开时的父会话断言」，与查询侧的 `parentID` 同源；`parent_type` 取转录 init 记录，旧转录没有记录时为 `None`，调用方不得据此推断「非子代理」。同样是结构体字面量的破坏性变更。
- `SessionClosedPayload` 新增 `parent_session_id` 与 `parent_type`，`SessionDeletedPayload` 从空载荷改为带 `parent_session_id` 与 `parent_type`：会话在关闭/删除时条目与记录都已移除，发布方把最后一份父子关系事实随通知带出，订阅方（子代理收尾、公共事件投影、诊断）在收尾路径上不必回读转录。两者都是结构体字面量的破坏性变更；`parent_type` 未知时为 `None`。

`context-management-contracts`：转录端口新增 `get_transcript_path`，返回会话主转录文件的绝对路径。

- `TranscriptApi::get_transcript_path(session_id)` 只做定位，不创建文件：已落盘的会话返回文件当前位置，尚未落盘的会话返回将要落盘的路径；会话没有文件形态的转录（持久化被禁用、没有后端可路由）时返回 `None`。后端侧对应新增 `TranscriptStoreBackend::transcript_path`，由实现方按自己的落点规则定位或推导。两个方法都带缺省实现（返回 `None`），现有实现方无需改动。
- `session/created` 与 `session/state-restored` 的文档改为"通过 `parallel` 分发并等待全部订阅方执行完成"：发布方在交出会话句柄前等订阅方跑完 SessionStart hook 与创建期写入。这只是文档修订，事件名与载荷不变。

`context-management-contracts`：转录端口新增流式读取 `read_events_stream`，按落盘顺序分批取原始条目，支持正向与反向。

- 转录读取的职责收敛为「事件的读取与记录」：`ReadOptions` 删除 `keep_dead_branches`、`keep_all_leaves`、`post_compact_only`、`keep_pre_compact` 与空操作的 `skip_pre_boundary_metadata`，只保留 `confirmed` 与逐条的 `skip_file_history_snapshots`。`read_events` 返回落盘顺序的原始条目（`op`、压缩/回退边界原样返回），编辑历史的视图重放（替换 / 删除 / 回退 / 压缩）由 `session` 负责。`post_compact_only` 一并移除：压实的替换区间不一定是全部历史消息，按「最后一个压缩边界之后」截断会丢掉边界之后的消息。
- `TranscriptApi::read_events_stream(target, params, chunk)` 与 `TranscriptStoreBackend::read_events_stream(target, params, chunk)`：按落盘（追加）顺序读取**原始条目**；与 `read_events` 的区别只在于分批交付与有界读缓冲。`params` 是新增的 `ReadStreamParams`：逐条过滤（`select` / `key_values` / 修订区间 / 跳过文件历史快照）、`limit`（本次流出的条目总数上限，从 `direction` 指定的一端截取）与 `direction`；`chunk` 选择每项一条（`Single`）、每项最多 N 条（`Batch`）、每项按落盘行累计最多 N 字节（`Bytes`，至少一条）或不分块一次读完（`Full`；`Bytes(0)` 等价于不设字节上限）。`Forward` 从文件开头按追加顺序、`Backward` 从文件尾部按逆序流出，读取失败以 `Err` 项给出并结束。branch 形态的会话（首行是基线指针）不支持流式读取，后端返回 `BackendError`。
- 两个方法都是**必需方法、没有缺省实现**：契约只声明 `ReadChunk` / `ReadStreamParams` / `BoxEntryStream` 三个形状，不携带任何实现。实现方必须按有界缓冲逐段读取（固定大小的读缓冲逐行解析、反向按块回扫，或 SQLite 游标），不得先全量读取再分块；通用实现与 JSONL 后端实现在 Core 侧。
- 后端方法以 `Arc<Self>` 接收句柄、由流持有，路由方持有 `Arc<dyn TranscriptStoreBackend>` 时可以直接转发；`TranscriptStoreBackend` 因此增加 `'static` 约束（注册接口本就只接受 `Box<dyn ...>`）。这是声明层面的新增，`read_events` 的行为不变。

`observability-service-contracts`：新增契约注册表的指标子集与 ITF-I16「当前值登记」契约。注册表文件 `contracts/registry/metrics.json` 与 `attributes.json` 是内核层指标名、仪表类型、数值类型、单位与维度属性的唯一来源，初版登记两项自观测计数 `obs.subscriber.error` 与 `obs.schema.violation`，维度属性表为空；由 crate 测试内的生成器生成 `registry::generated`（版本常量、`MetricId`、`AttributeId`、定义表与保留值 `other`），并逐字节核对生成物，改动注册表后带 `OBSERVABILITY_REGISTRY_WRITE=1` 重新运行 `cargo test -p observability-service-contracts --test registry`。新增 `current_values` 模块（回调观察接口 `ValueObserver`、`ObserveError`、`RegistrationError`、登记句柄 `Registration`、统计 `CurrentValueStats` 与 trait `CurrentValues`）和服务槽 `CurrentValueRegistrationService`（`codeagent.observability.currentvalues`）。这是纯新增，现有接口不变。

新增 crate `lightweight-memory-monitor-contracts`：轻量内存监控单元的契约。提供服务槽 `MemorySamplingService`（`codeagent.observability.lightweightmemory`，只读查询最新样本、一段时间内的样本与边界点样本）和样本类型 `MemorySample`、`LifecycleSample`、`LifecycleTrigger`、`SelfMemory`、`HostMemory`、`SampleRange`、`ReadError`。同一批改动把契约注册表升为 `1.1`：`contracts/registry/metrics.json` 登记 7 项 Observable Gauge（进程内存、活跃会话数、缺页次数及其边界点指标、进程运行时长），`contracts/registry/attributes.json` 登记维度属性 `memory_type`、`runtime`、`role`、`trigger`；`MetricId` 与 `AttributeId` 的生成物随之更新。这是纯新增，两项自观测计数与现有接口不变。

发布边界契约 C-B 协议 `1.0`，用于内核和插件宿主之间的单通道 JSON-RPC 2.0 消息。旧版 `0.2` 使用 fd 3/4/5 多通道，新内核在传输层无法与之通信，因此握手不列 `0.2`。Core 引用 `boundary-wire`，PluginHost 从 `contracts/boundary` 的同版 JSON Schema 生成 TypeScript 协议。

- 版本门禁按「主版本.次版本」定级。尚未发布的 `0.3` 快照由 `1.0` 替代。
- 错误回复必填 `error.data.code`。不支持的生态沿用设计原因码 `adapter.unsupported`（`-32602`）。新增 `unit.already_initialized`（`-32602`）、`worker.start_failed`（`-32000`）和 `plugin.failed`（`-32000`，一般插件执行失败）。
- `signal/abort` 新增必填的 `requestId`，用被取消请求的 JSON-RPC `id` 配对。超限错误携带 `limitBytes` 和 `readBytes`，共享夹具覆盖带指数写法的帧头和非法 UTF-8。
- 反向调用 `service/call` 的 `serviceSeq` 改为整数编号，结果与取消按连接代次和编号配对。`event/truncated` 新增必填的截止游标 `through`，`droppedCount` 只作统计。新增 `worker/rebuilt` 通知（带加载成功与失败名单）和 `event/replay_complete`，用于 Worker 重建后的补投。`initialize` 新增 `securityPluginIds`，由内核下发安全类插件名单。
- `report/capability` 登记设计原因码 `frame.stale`、`plugin.disabled` 和 `unit.crash_loop`。新增 `worker.rebuilt` 供单元逐次上报 Worker 重建，内核按来源单元计入适用的重启闸门。

新增公共能力 `environment-management-contracts`，声明环境变量的作用域、配置约束、来源位置和 Cordis 注册、读取、写入接口。内置插件可以用 `declare!` 声明变量。声明本身不授予访问权，注册和系统访问由 Core 环境插件负责。

`agent-runtime-contracts`：运行请求可以声明输入是否静音。

- `RunAgentRequest` 新增可选字段 `is_mute: Option<bool>`（`#[serde(default)]`）：`Some(true)` 表示该输入的正文状态照常写入会话并供模型读取，但不向客户端广播消息事件；`None` 与 `Some(false)` 等价，表示普通可见输入。旧请求没有该字段时读成 `None`，向后兼容；`RunAgentRequest::new` 将它初始化为 `None`。这是对实现方的源码兼容性变更：直接使用 `RunAgentRequest { ... }` 结构体字面量构造请求的代码需要补充该字段，调用方通过 `RunAgentRequest::new` 构造时无需改动。Runtime 将其透传到 `LoopInput.is_mute`，由 Loop 写入 `Message.is_mute`。Goal 首轮输入可据此静音，避免 `/goal <目标>` 出现重复的用户消息行。

`agent-runtime-contracts`：运行报告带上这次 Run 首条消息的标识。
- `LoopPhaseWaterfall` 中的 `LoopPayload.prompt` 标记为弃用：新的用户输入改写应使用 `LoopPromptWaterfall`，它是输入写入会话前的明确改写入口；阶段瀑布保留阶段事实观察与载荷扩展职责。历史 Runtime 仍可能接受该字段返回的输入覆盖，消费方读取旧载荷时需要继续容忍 `Some`；新实现和监听器不应继续读写该字段。

- `LoopReport` 和 `RunReport` 新增 `first_message_id`：这次 Run 的输入写入会话后得到的消息标识（会话消息的 `uuid`）；没有会话服务或写入失败时为 `None`。监听器用它从会话里定位这次 Run 的消息，例如 `agent-runtime/run.continuation` 的监听器读取这次 Run 的消息。旧报告没有该字段时按 `None` 读取，向后兼容。这是对实现方的破坏性变更：用结构体字面量构造 `LoopReport` 或 `RunReport` 的代码需要补充该字段。

`agent-runtime-contracts`：Run 结算后询问插件是否续推；Loop 生命周期钩子和运行结束事件带上用量与输入来源。`core-wire` 新增目标更新事件。

- `agent-runtime-contracts` 新增 waterfall `RunContinuationWaterfall`（`agent-runtime/run.continuation`）：Runtime 在一次 Run 结算之后、取出下一条排队输入之前发布，监听器返回 `RunContinuation::Stop`（不续推）或 `RunContinuation::Continue { prompt, meta, limits }`（以这条输入开启下一 Run）。入参 `RunContinuationInput` 携带会话与 Run 标识、实例快照、这次 Run 的报告、是否收到过中止请求、排队中的输入数、首条消息在会话里的标识、输入来源和取消令牌。这是纯新增，现有消费方无需改动。
- `LoopLifecycleHook` 新增 `run_usage`（本次 Run 到此刻的累计用量）和 `turn_usage`（刚结算的 Turn 的用量，只在 `AfterTurnEnd` 阶段有值）。这是对实现方的破坏性变更：发布方用结构体字面量构造 `LoopLifecycleHook` 时需要补充这两个字段。
- `AgentCompleted` 新增 `usage`（这次运行的用量合计）和 `input_origin`（这次运行的输入来源），两者都带 `serde(default)`：旧载荷没有这两个字段时分别按全零用量和 `InputOrigin::User` 读取，向后兼容。用结构体字面量构造 `AgentCompleted` 的代码需要补充这两个字段。
- `core-wire` 新增会话事件 `session.goal.updated`（`EventSessionGoalUpdated`）：会话的目标被写入之后发布，`properties.goal` 是写入之后的完整目标对象，与 `POST /session/{sessionID}/goal` 的返回值是同一种格式；目标被清除时为 `null`。它已加入对外事件的总类型 `Event`，新变体是 `Event::EventSessionGoalUpdated`。按枚举穷举匹配 `Event` 的消费方需要补充该分支；按事件名分发、或把事件转发给客户端的代码无需改动。

`agent-runtime-contracts`：输入可以声明来源，每次 Run 可以带自己的限额；目标对象增加版本号。

- 新增 `InputOrigin`：`User` 是用户提交的输入（缺省值）；`System { plugin, kind }` 是插件生成的输入，`plugin` 是插件标识，`kind` 是插件自己定义的类别。这是对实现方的破坏性变更：`LoopInput` 新增 `origin: InputOrigin` 和 `limits: LoopLimits`，用结构体字面量构造 `LoopInput` 的代码需要补充这两个字段。
- `RunAgentRequest` 新增 `limits: LoopLimits`，缺省为不设任何上限；旧请求没有该字段时按缺省值读取，调用方无需改动。`RunAgentRequest::new` 把它初始化为 `LoopLimits::default()`。`RunAgentRequest` 的 `interactive` 字段已随上游"运行请求不再携带交互式声明"的改动删除，交互式语义由 Runtime 从宿主给出的进程级事实解析。
- `context-management-contracts` 的 `ThreadGoal` 和 `core-wire` 的 `ThreadGoalValue` 新增 `revision`：每次写入目标加一，用于并发控制。旧数据没有这个字段时按 0 读取。用结构体字面量构造 `ThreadGoal` 的代码需要补充该字段。
- `context-management-contracts` 的 `SessionClosedPayload` 补充 `cwd` 与 `reason`：`SessionEnd` hook 在会话注销后无法再回读工作目录，改由 `session/next/closed` 直接携带关闭时的绝对工作目录（`cwd: Option<PathBuf>`，工作区只有标识时为 `None`），以及按实际触发路径取值的 `SessionCloseReason`（`UserRequest`、`Switch`、`Delete`、`Shutdown`、`Other`）。同时 `SessionApi::close_session` 增加可选 `reason` 参数，`None` 按 `Other` 处理；实现方与结构体字面量构造方需要补充该字段，调用方不传 `reason` 也能编译。

- `core-wire` 新增按目录查询和设置工作目录信任的传输类型：`WorkspacesTrustQuery`（`GET /workspaces/trust` 的查询参数 `directory`）、`WorkspacesTrustUpdateRequest`（`POST /workspaces/trust` 的请求体 `directory` 与 `trusted`），以及对应的响应别名 `WorkspacesTrustQueryResponse200`、`WorkspacesTrustUpdateResponse200`，响应结构沿用 `TrustStateResponse`。原有的 `workspaces.trust.get`、`workspaces.trust.set` 及其类型不变。
- `core-contracts` 新增 `InheritanceTree`（字段 `agent_id`、`children`、`is_current`），并从 `agent-runtime-contracts` 移出、在原路径继续转出；`CallContext` 新增可选字段 `inheritance_tree`，`ToolCallOrigin` 复制同一字段供策略与权限询问读取。这是纯新增：`CallContext::new` 的调用方无需改动，未登记的根代理或旧调用保持 `None`。
- `core-domain-events` 新增进程内事件的统一外层 `EventEnvelope<P>`，以及 `EventMeta`、版本常量 `v1` 和时间格式函数：`uuid`（按时间有序的标识，由发布方生成）、`type`、`timestamp`（RFC 3339，毫秒）、`source`（可选）、`session_id` 与 `workspace`（二选一，用不到的不输出）、`properties`、`meta.tags`（可选，为空不输出）、`version`（缺省为 v1）。crate 新增第三方依赖 `serde`。
- `agent-runtime-contracts` 的 20 个通知事件改用统一外层：外层只定义数据结构：`EventEnvelope::new(标识, 事件名, 时间, 业务载荷)` 只给字段赋值，标识和时间的生成、约束的校验由发布方负责；每个事件的载荷类型变为 `EventEnvelope<业务载荷>`，来源为 `agent-runtime`，事件名不变。这是对消费方的破坏性变更：订阅方需要从 `payload.properties` 读取业务字段。三个 waterfall 不受影响。
- `core-domain-events` 的统一外层新增 `visibility` 字段，取值为 `internal`（对内，只在进程内使用）或 `public`（对外，由映射层转换成对外事件），由事件定义决定，发布方不能在发布时改变。`EventEnvelope::new` 默认是对内事件，用 `with_visibility` 指定对外；发布时始终输出，反序列化缺少该字段时按 `internal` 处理，取值不是这两个之一的报错。`agent-runtime-contracts` 的每个通知事件类型新增关联常量 `VISIBILITY`：会转换成对外 SSE 事件的 7 个通知（`agent.completed`、`agent.status_changed`、`loop.llm_reply_started`、`loop.llm_reply_completed`、`loop.llm_block_received`、`loop.llm_chunk_received`、`loop.tool_call_completed`）为 `Public`，其余 13 个为 `Internal`。向后兼容：用 `EventEnvelope::new` 构造外层的代码无需改动，缺少 `visibility` 的旧数据仍可读取；用结构体字面量逐个字段构造外层的代码需要补充该字段。
- `agent-runtime-contracts` 的 `Continuation` 新增可选字段 `input`：扩展要求继续时，可以附带一段交给下一轮模型请求的文字。缺省为空，旧数据不受影响。

- `fs-contracts` 的 `FileStore` 从 5 个增加到 18 个必实现方法，涵盖本地路径、目录、流式与范围读取、编辑、补丁、删除、移动和变更监听。可信调用方可显式选择无版本条件的变更。现有 `write_text` 增加提交时取得的差异正文，后端和测试替身需更新实现、结构体构造及新增错误码的穷尽匹配。
- `configuration-and-feature-flags-contracts` 新增可选配置 `fs.diff_basis_max_bytes`，缺省为 10 MiB。`fs.max_text_bytes` 继续限制完整读取，整文件写入沿用既有行为。
- `core-wire` 的 `RecoveryCandidateErrorType` 与 `RecoveryStatusEntryErrorType` 新增 `process_crashed`，表示宿主进程退出导致子代理未完成。此前这两类只有限流、接口错误与未请求响应，进程崩溃的候选无法归类。消费方按枚举穷举匹配时需要补充该分支。
- 新增 `task-jobs-contracts`：模型侧后台任务的注册表端口。它是独立单元 `task_jobs`，与 `background-jobs-contracts`（进程内协作任务与调度器的 Service 槽）分开。`TaskJobs` 端口由生产方登记长耗时任务，由模型面工具、HTTP 接口与会话清理消费；端口只覆盖登记、输出、终止、读取与崩溃后的记录重建，不负责执行任务本身。恢复相关的 `RecoveryErrorType` 含 `ProcessCrashed`，表示宿主进程退出时任务仍在运行。
- `context-management-contracts` 把会话的工作目录明确成三个：创建会话时的目录（`SessionContext::original_cwd`，经 `get_create_cwd` 读，不可变）、数据所在的项目目录（`SessionContext::session_project_dir`，经新增的 `SessionApi::get_session_data_dir` 读）、当前运行状态的目录（`SessionContext::workspace.cwd`，经 `get_cwd` 读，可被 worktree 临时切换）。`session_project_dir` 的语义收紧为"会话数据所在的项目目录"：创建/恢复时由当时的工作目录推导，`cd` 在转录迁移成功后经 `change_cwd` 与当前工作目录一起更新；worktree 的临时切换只改当前工作目录、不动它，会话数据不随 worktree 分裂（单独入口待接入，`TODO(worktree-cwd)`）。新增的 `get_session_data_dir` 返回该目录下的 `<session_id>` 子目录（即 `<data-dir>/projects/<sanitize(工作目录)>/<session_id>/`）的绝对路径，配置根目录相对时先取绝对形式，只做路径运算、不创建目录；它与 `get_create_cwd` 一样带缺省实现（返回 `Internal`），不补该方法也能编译，契约先合入时 Core 侧构建不受影响。

`agent-runtime-contracts`：实例配置可以声明发起来源，供装配与适配阶段识别 compact 等特殊实例。

- `AgentOptions` 新增 `source: String`，缺省为空表示调用方未声明来源；例如 compaction 发起的实例填 `compact`。该字段参与实例复用一致性比较，来源不同的提交不会复用同一实例，返回 `AgentOptionsConflict`。实现方用结构体字面量构造 `AgentOptions` 时需补充该字段（可用 `Default`），调用方无需改动。
- `AgentContext` 的可选字段改为 `Option`：`extras: Option<AgentExtras>`、`tool_policy: Option<ToolPolicy>`、`model: Option<ModelRef>`、`source: Option<String>`。这是对实现方和消费方的破坏性变更：读取方必须把 `None` 当作"未声明"处理；构造方不再需要补占位值，`model` 未指定时保持 `None`，由模型服务解析会话选择或部署默认模型。旧快照缺少这些字段时反序列化为 `None`。
- `model-access-contracts` 新增 Cordis 服务 `LlmRuntimeService`（`codeagent.model.inference`）。宿主发布该类型后，AgentLoop 可通过 `require::<LlmRuntimeService>()` 获取推理入口，绑定调用上下文并使用 `LlmRuntimeApi::prepare_call` 和 `PreparedCall::stream`。
- `agent-runtime-contracts` 新增进程内事件模块 `services::execution_and_scheduling::events`：Agent 实例生命周期与对外状态、运行结束、Loop 阶段与三个 waterfall、上下文组装、模型回复（回复开始/结束、内容块完整状态与小块）、工具调用（开始/结束，带 `call_id`）。Agent 生命周期事件包含等待用户回复（`agent.asked`）与恢复运行（`agent.replied`）。事件名统一为 `agent-runtime/<聚合>.<动作>`，载荷只使用领域类型。

- `agent-runtime-contracts` 移除 `loop_events` 中五个已弃用的事件类型及其在 `services::execution_and_scheduling` 下的重导出。这是 Rust 公共 API 的破坏性变更。
  - `LoopStageEvent`、`LoopLifecycleWaterfall`、`LoopPhaseWaterfall`、`LoopContinuationWaterfall` 请从 `services::execution_and_scheduling::events` 导入。阶段通知使用 `EventEnvelope<LoopStageNotification>`，三个 Waterfall 沿用原有入参。
  - 移除 `LoopStatusEvent` 和专用载荷 `LoopStatusNotification`。按需订阅 `LoopStartedEvent`、`LoopAbortingEvent` 或 `AgentCompletedEvent`，查询当前状态仍可使用 `LoopStatus`。

## v0.2.8 · 2026-12-04

`agent-runtime-contracts`：会话的准备不再由 Runtime 委派，改由上下文契约承担。

- 删除 `SessionDelegate` trait 及其数据类型 `SessionData`、`SessionDelegateError`、`SessionQueryInput`、`SessionResumeInput`、`SessionCreateInput`。这是对实现方和装配方均不兼容的变更：实现方需要移除这些类型的实现，装配方需要改为提供 `context-management-contracts` 的 `ContextService`，Runtime 通过它获取会话上下文，会话不存在时创建。`ContextAssemblyDelegate`、`ModelRequestDelegate`、`ToolExecutionDelegate` 不受影响。

## v0.2.7 · 2026-12-04

`agent-runtime-contracts`：调用方只通过接口即可领取输入的终态，不再需要实现方的实例句柄。

- `AgentRuntimeApi` 新增 `wait_submission(session_id, submission_id)`，返回 `BoxFuture<'a, Result<SubmissionReport, AgentError>>`。它在报告产生前挂起，排队中的输入等到出队执行后返回；超时由调用方在返回的 Future 外处理。这是对实现方的破坏性变更：实现方需要补充该方法，现有方法的调用方无需改动。
- 编号无法识别返回 `UnknownId`，报告已被淘汰返回 `ReportExpired`，实例已释放返回 `NotFound`。

## v0.2.6 · 2026-12-03

`agent-runtime-contracts`：Runtime 接口可作为 trait 对象经 Cordis 发布给其他插件。

- `AgentRuntimeApi` 的 `run_agent`、`abort`、`dispose`、`shutdown` 由返回 `impl Future` 改为返回 `BoxFuture<'a, _>`。这是对实现方的破坏性变更：实现方需把 `async fn` 改为返回装箱 Future 的普通方法，调用方无需改动。
- 新增 Service 槽 `AgentRuntimeService { api: Box<dyn AgentRuntimeApi> }`，服务名 `agent_runtime`。Runtime 插件发布该类型后，消费方只依赖本契约即可通过 `require::<AgentRuntimeService>()` 取得当前代次的 Runtime。

## v0.2.1 · 待发布

同步 `v0.1.6` 的上下文契约：将 `session-management-contracts` 重命名为 `context-management-contracts`，保留新增的上下文、会话及 transcript 接口。携带 Cordis 类型的包继续从工作区继承 Git 依赖，统一使用 CodeAgent-Cordis `v0.3.0`。

Core 消费该版本时同步更新契约包名称，并将所有本仓 Git 依赖固定到同一发布标签。

迁入 Tool L0 Runtime 契约（来自 Core 集成分支 `codex/tool-l0-integration@eafedde9`）：

- `tool-execution-contracts`：新增 `tool_runtime` 的 registry/invocation/policy/origin/ask/after/progress/output/execution 子模块，`tool_access` 访问策略与 `ToolScopeReference` 只读范围关联。


## v0.2.0 · 2026-12-03

携带 Cordis 类型的 12 个契约包从 0.1.0 升至 0.2.0，统一依赖 CodeAgent-Cordis `v0.3.0` 中的 `cordis-rs 0.3.0`。纯数据和协议包的版本保持 0.1.0。

`Service`、`Event`、代次取消令牌等公共类型来自 Cordis，宿主和契约必须使用相同仓库 URL、标签及锁定提交。Core 升级到 Cordis v0.3.0 时，应同时升级本仓依赖，避免同一进程引入两套运行时类型。

例如，Core 使用该版本契约时，工作区依赖为：

```toml
[workspace.dependencies]
tool-execution-contracts = { git = "ssh://git@atomgit.com/rit-cac/CodeAgentContracts.git", tag = "v0.2.0", version = "0.2.0" }
cordis-rs = { git = "ssh://git@atomgit.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0", version = "0.3.0" }
```

更新所有契约依赖到同一发布标签，重新解析并提交 `Cargo.lock`，再运行宿主的服务调用、事件及生命周期回归。

## v0.1.0

从 CodeAgentCore 拆出契约及公共协议，Service 契约依赖 CodeAgent-Cordis `v0.2.0`。
