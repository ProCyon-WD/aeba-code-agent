# CodeAgentContracts

CodeAgent 的契约仓。只包含两类声明：Agent 核心插件的声明，以及公共能力的声明。契约仓不包含任何实现，也不依赖 Core 仓库。

## 内容

```text
crates/
  core-domain-events/   领域事件语义与存储事实，不依赖传输层和实现
  core-contracts/       跨插件共享的基础契约：标识、错误、调用上下文、取消令牌、事件信封
  <核心插件或公共能力>-contracts/   每个核心插件、每个公共能力一个 crate，聚合其领域端口、Service 槽和传输 DTO，例如 context-management-contracts
  core-wire/            公共传输协议：事件信封、错误、健康与能力、会话、Turn、审批的 DTO
  core-proto/           嵌入的 Protobuf 源文件，供依赖方在构建时写出并编译
  boundary-wire/        边界契约 C-B：内核与插件宿主进程之间的 JSON-RPC 消息类型
contracts/
  schemas/codeagent/v1/common/   持久事件、实时信号、统一事件信封与错误对象的 JSON Schema
  proto/codeagent/v1/            client（命令）、common（事件与信号）、plugin（插件发现描述）、worker（Worker 协议）
  boundary/                      边界契约 C-B 的 JSON Schema，Boundary.schema.json 用 x-cordis-methods 登记方法
```

Agent 核心插件指执行循环、会话、上下文组装、模型接入和工具执行。公共能力分两组：内核级（插件框架、核心原语、沙箱、文件系统、后台作业、SDK 与 CLI 接入）在每个 Agent 组合中启动，产品级（配置、环境变量、身份凭据、权限审批、安全检查、可观测、存储、HTTP 服务）按产品形态装配。两组的声明都在本仓。业务与扩展插件的契约不进入本仓，由各插件目录下的 `<插件>-contracts` 子 crate 独立维护。

契约归属按依赖方向判定：Agent 核心插件与公共能力消费或实现的端口、Service 槽、事件语义和传输 DTO 在本仓定义；只由业务插件提供和消费的契约归该插件的契约子 crate。

## 引入方式

开发机和 CI 需要通过 GitCode SSH 读取 CodeAgentContracts 和 CodeAgent-Cordis。如果 SSH 密钥由系统 Git 管理，可使用 `cargo fetch --locked --config net.git-fetch-with-cli=true` 验证依赖拉取。

Core 通过默认分支引入本仓的 crate。

```toml
[workspace.dependencies]
core-contracts = { git = "ssh://git@gitcode.com/rit-cac/CodeAgentContracts.git" }
core-domain-events = { git = "ssh://git@gitcode.com/rit-cac/CodeAgentContracts.git" }
core-wire = { git = "ssh://git@gitcode.com/rit-cac/CodeAgentContracts.git" }
```

契约变更进入本仓默认分支后，由 Core 刷新依赖。Cargo.lock 记录解析到的提交，`--locked` 构建可复现。 Service 契约随 Cordis 的运行时类型版本升级，宿主与契约仓使用同一个 Cordis 仓库 URL 和默认分支，由 Cargo 统一锁定到同一提交。

## 依赖边界

- 本仓只依赖 CodeAgent-Cordis 的 `cordis-rs`（Service 槽使用 Cordis 类型）和第三方 crate，不依赖 Core 仓库的任何 crate。
- `core-contracts` 只依赖 `core-domain-events`；`core-wire` 不依赖本仓其他 crate；各单元 crate 的 `services` 模块只依赖 `cordis-rs`、`core-contracts` 和第三方 crate；`tool-execution-contracts` 另依赖 `authorization-and-approval-contracts` 提供的 `GatewayGuard`。
- 依赖 Core 自身 crate 或传输运行时的 Service 槽留在 Core 仓的 `core-runtime-services`：HTTP 监听、边缘传输、Worker 宿主、生命周期与运维排空。
- 公共传输协议有两种形态：`contracts/schemas` 中的 JSON Schema，以及 `core-wire` 中对应的 Rust 类型。两者由 `core-wire` 的协议测试保持同步。
- 边界契约 C-B 以 `contracts/boundary` 中的 JSON Schema 为唯一来源。Core 的 external-wire 引用 `boundary-wire`，AgentPluginHost 的 protocol 包从同一组 Schema 生成 TS 类型、校验器和错误码常量。协议 `1.0` 使用单通道。旧版 `0.2` 使用 fd 3/4/5 多通道，新内核无法通过单通道与之通信，因此握手的 `protocolVersions` 不列 `0.2`。升级与回滚需要内核和插件宿主使用匹配版本。
- 所有错误回复都必须携带 `error.data.code`。数值码及其原因码登记在 `Boundary.schema.json` 的 `x-cordis-error-codes`。`signal/abort` 以 `requestId` 匹配尚未结束的 JSON-RPC 请求，请求 id 在同一通道、同一请求方向内不得复用。`scope`、`callId` 保留为业务标识。
- 读端先调用 `ParsedFrame::parse`，解析失败可用 `FrameParseError::error_reply` 构造 `protocol.parse` 回复。解析成功后调用 `ParsedFrame::validate` 校验入站信封。校验失败时根据 `FrameDecodeError.kind` 处理。请求可构造错误回复，回复按安全识别的 `id` 结束在途请求，通知和无法判定类别的帧记录后丢弃。方法的参数与结果由调用方按方法登记继续解码。原始帧用例见 `crates/boundary-wire/tests/fixtures/`。
- 超限行只需保留前 `MAX_FRAME_HEADER_BYTES` 字节，调用 `parse_frame_header` 判类，再丢弃到下一个换行。对已识别的请求回超限错误，缺可用 `id` 时用 `null`。对已识别且能配对的回复合成本地错误，通知和类别不明的帧记协议失败。`frame_too_large_reply` 填写 `limitBytes` 和 `readBytes`（超限行的字节数，含结尾的换行）。共享夹具以 `line` 表示 UTF-8 文本，以 `hex` 表示原始字节。`oversized_frames.json` 的输入是截取后的前缀。
- 单元经 `report/capability` 上报 `worker.rebuilt`，每次重建一条，内核按来源单元计入适用的重启闸门。单元可上报 `plugin.disabled`，并按 `pluginId` 和 `count` 汇总 `frame.stale`。`unit.crash_loop` 由内核在闸门触发时报告。
- `boundary-wire` 测试逐字节核对 Rust 生成物。版本门禁从 `BOUNDARY_BASE_REF`（缺省 `origin/master`）解析同一个目标提交，按该提交的当前 Schema 检查本次版本升幅，并保护 `contracts/boundary/released/` 下已有的快照。所有版本均按「主版本.次版本」定级，只有主版本升幅允许不兼容变更。CI 需检出目标提交并执行 `cargo test -p boundary-wire`。

平台登录提供方使用 `identity_and_credentials_contracts::services` 中的 `LoginProvider` 和 `LoginFuture`。本地 CLI 通过 `identity_and_credentials_contracts::platform_login::local_command` 发出一次登录请求，从请求的通道接收浏览器提示并传递中断信号。CLI 写出并刷新提示后发送一次确认，身份插件收到确认才开始轮询。身份插件驱动登录直至返回最终结果。提供方挂载、路由及代次由 Core 管理。

## 迁移状态

本仓由 Core 仓的契约层迁入，按阶段完成：

- 第一阶段（当前）：`core-domain-events`、`core-contracts`、`core-wire` 三个 crate 与公共协议源文件整体迁入。`core-contracts/src/plugin_descriptor.rs` 只保留描述符类型，Core 的插件清单数据由 Core 仓的 `core-plugin-catalog` crate 生成并持有。产品更新契约（`updates` 的端口、Service 槽与传输 DTO）已按归属规则迁出到 Core 仓的 `updates-and-operations-contracts`。
- `core-contracts` 中保留的 `maintenance`、`recovery`、`memory`、`plugin_management`、`runtime_health`、`runtime_diagnostics`、`notification_inbox`、`storage` 模块都被核心插件或公共能力实现或消费，按归属规则留在本仓。
- Service 槽已按单元拆分：本仓各 `<名称>-contracts` crate 的 `services` 模块各承载一个核心插件或公共能力的槽位；`model_selection` 的槽位属于业务插件，放在 Core 仓的 `model-selection-contracts`。依赖 Core 自身 crate 的槽位（`lifecycle`、`maintenance`）和传输运行时相关的槽位（`http_server`、`edge`、`worker_host`）留在 Core 仓的 `core-runtime-services`。
- 领域端口已归位到各单元 crate，`core-contracts` 只保留跨插件共享的基础契约：标识、错误、调用上下文、模型词表、Turn 生命周期、请求 DTO、事件信封、能力与风险模型、插件描述符和运行诊断类型。
- 单元之间的依赖只有两处：`tool-execution-contracts` 依赖 `authorization-and-approval-contracts` 和 `agent-runtime-contracts`，`agent-runtime-contracts` 依赖 `authorization-and-approval-contracts`，`model-access-contracts` 依赖 `agent-runtime-contracts`。
- 下一阶段：`core-wire` 中各单元的传输 DTO 归位到对应的 `<名称>-contracts` crate。
- MCP、技能和插件管理的请求与响应 DTO 已迁出到 Core 仓的 `extension-management-contracts`。扩展配置和市场配置的 DTO 是公共配置聚合的一部分，各业务域的事件载荷被公共事件目录引用，这两类留在 `core-wire`。
- 模型提供方管理的请求与响应 DTO 已迁出到 Core 仓的 `model-providers-contracts`。
- `core-wire` 中其余 DTO 的归属：会话、Turn、提示词、事件信封、健康与能力、权限、认证、文件查找等属于核心插件与公共能力；`cron` 等属于尚未交付的插件，按预留契约留在本仓；`app`、`command`、`instance`、`server`、`workspace`、`question` 等域由接入层或进程自身处理，没有插件实现引用它们，属于公共传输协议，留在本仓。客户端 SDK（`core-sdk`）依赖 Core 仓的本机凭据库实现，是否迁入本仓待定。

## 构建与检查

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```
