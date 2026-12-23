# CodeAgent V1 JSON Schema

`codeagent/v1/common/` 包含持久事件、实时信号、统一事件 Envelope 和错误对象。`codeagent/v1/client/` 包含 Session 和 Turn 写命令、审批决定及持久事件分页响应。

Schema 使用 Draft 2020-12。仓库内相对路径对应稳定的 `$id`。校验时先从发布包按 `$id` 注册 Schema，随后离线解析 `$ref`。如果校验器默认把 `format` 当作注解，需要启用格式断言才会校验日期时间和 URI 格式。游标的 Session 归属、int64 范围、序号对应关系及事件排序由服务端验证。

`client/` 的写命令含完整的资源标识。通过 HTTP 路径传递资源标识时，应从路径组装完整命令，再按 Schema 进行校验。

`client/ExportSession` 描述 HTTP 导出请求正文，会话标识由路径提供。`client/SessionExport` 区分短期确认挑战和下载回执。客户端须另行校验回执与原会话、版本和下载句柄的绑定。

`client/PluginRuntime` 描述在线插件选择状态。`client/PluginChange` 和 `client/PluginChangeReceipt` 定义升级、回滚和停用的两阶段请求与回执。客户端从 URL 取得插件标识与动作，并核对回执的修订、版本和完整包摘要。

`client/ServiceStatus` 描述本机服务的就绪状态、备份与运行观测。备份保留天数和最近一次只读备份恢复耗时是可选项。

`client/ManualHealthReport` 描述单次手动检查结果。消费端还需确认每个插件标识在本次报告中唯一。

`plugin/CertificationReport` 和 `plugin/CertificationReceipt` 定义离线发行认证的报告和回执。Schema 校验结构，打包工具重验签名 ZIP、工件与锁定环境绑定、报告原始字节摘要、认证权威签名及有效期。

现有服务端和本注册表之间仍需适配。持久事件投影使用 `payload_json` 和 `payload_digest`，Schema 使用事件类型对应的 JSON `payload`。错误响应可能返回空的 `request_id` 与 `instance`，Schema 要求有效的 `request_id`，允许省略 `instance`。现有简化创建请求和能力审批路由也需转换为完整命令。

在工作区根目录执行注册表结构和本地引用测试。

```powershell
python -B -m unittest discover -s contracts/schemas/tests
```

**SSE 公开传输**

`sse/` 的查询 Schema 与 core-wire 的 SSE 查询类型由回归测试逐字段核对。`/event` 的 workspace 与 directory 二选一必填，directory 仅为入口别名，内部统一 workspace；`/global/event` 可选 workspace；两者支持不透明 cursor。/event 双参数同传和 session_id 均拒绝；/global/event 不支持 directory。全局信封的 directory 键必填，进程事件值为 null，业务事件载荷沿用 core-wire Event 联合类型。GlobalEvent.schema.json 校验共同信封，业务 properties 的分支约束以 Rust Event 联合类型和 OpenAPI 为准。外层字段及 nullable 约束有专用回归。不再提供 SSE 状态快照接口及其类型。首次加载或日志历史失效时，客户端先订阅目标 workspace，再通过各业务的只读接口恢复当前状态；读取期间的变化合并触发重读，成功处理后才确认游标。业务状态和日志游标没有共同事务屏障，首版采用最终对齐，不承诺跨业务同一时刻一致。控制帧、确认与回放规则见 Core 和设计仓的 SSE 设计。

这里的 SSE 文件日志、游标和公开目录独立于 common/DurableEvent、TransientSignal 的业务存储契约，不能从后者推断 SSE 增量不落盘或不支持续传。

**SSE 追踪协商**

可信客户端按 `core_wire::requests::headers` 发送 `traceparent`、可选的 `tracestate` 和应用级 `x-codeagent-journey-id`。订阅时发送 `x-codeagent-trace-context: 1` 表示接受追踪元数据。缺少协商头或值未知时，服务端沿用原有 `Event` 和 `GlobalEvent` 格式。

协商后，`/event` 客户端用 `events::sse::SseDataFrame::decode_received` 读取原始 JSON 帧，`/global/event` 客户端用 `GlobalSseDataFrame::decode_received` 读取原始 JSON 帧。使用其他业务解码器的客户端可通过这两个类型的 `decode_received_metadata` 单独提取业务数据帧的元数据。两者共享 `SseDataFrame.schema.json` 定义的发送端结构。无上下文时省略该字段。重放沿用发布时的上下文和事件 `id`。连接、心跳、检查点和重置控制帧沿用各自的帧格式。

发送端的 `metadata` 中 `traceparent` 必填，其余字段按需提供，字段类型均为字符串。客户端忽略未知的元数据扩展字段，元数据结构错误、已知字段类型错误或重复时丢弃整份元数据，业务 `Event` 及全局信封仍严格校验。结构校验通过后，客户端校验来源与 W3C 上下文。父上下文无效时丢弃追踪信息并保留业务事件，单独不符合 W3C 语法的 `tracestate` 只影响该字段。应用旅程由客户端本地维护。
