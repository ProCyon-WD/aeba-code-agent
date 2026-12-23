// @generated 由 tests/support/codegen.rs 从 contracts/boundary 生成，勿手改。
// 改 schema 后重新生成：BOUNDARY_WRITE=1 cargo test -p boundary-wire --test contract

use crate::{Direction, EventSpec, MessageKind, MethodSpec};
use serde::{Deserialize, Serialize};

/// 当前边界协议版本；握手时内核给出可接受的版本集合，单元选定其中一个。
pub const PROTOCOL_VERSION: &str = "1.2";

/// 两侧读端按字节计的单帧上限；超限的帧丢到下一个换行继续。
pub const MAX_FRAME_BYTES: usize = 16777216;

/// 方法 `unit/initialize`。
pub const UNIT_INITIALIZE: &str = "unit/initialize";

/// 方法 `unit/shutdown`。
pub const UNIT_SHUTDOWN: &str = "unit/shutdown";

/// 方法 `plugin/load`。
pub const PLUGIN_LOAD: &str = "plugin/load";

/// 方法 `plugin/unload`。
pub const PLUGIN_UNLOAD: &str = "plugin/unload";

/// 方法 `hook/invoke`。
pub const HOOK_INVOKE: &str = "hook/invoke";

/// 方法 `tool/execute`。
pub const TOOL_EXECUTE: &str = "tool/execute";

/// 方法 `event/notify`。
pub const EVENT_NOTIFY: &str = "event/notify";

/// 方法 `$/active`。
pub const DOLLAR_ACTIVE: &str = "$/active";

/// 方法 `event/truncated`。
pub const EVENT_TRUNCATED: &str = "event/truncated";

/// 方法 `event/replay_complete`。
pub const EVENT_REPLAY_COMPLETE: &str = "event/replay_complete";

/// 方法 `service/result`。
pub const SERVICE_RESULT: &str = "service/result";

/// 方法 `signal/abort`。
pub const SIGNAL_ABORT: &str = "signal/abort";

/// 方法 `manifest/report`。
pub const MANIFEST_REPORT: &str = "manifest/report";

/// 方法 `report/capability`。
pub const REPORT_CAPABILITY: &str = "report/capability";

/// 方法 `worker/rebuilt`。
pub const WORKER_REBUILT: &str = "worker/rebuilt";

/// 方法 `event/ack`。
pub const EVENT_ACK: &str = "event/ack";

/// 方法 `service/call`。
pub const SERVICE_CALL: &str = "service/call";

/// 方法登记（`x-cordis-methods`）。
pub const METHODS: [MethodSpec; 17] = [
    MethodSpec { name: UNIT_INITIALIZE, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("InitializeParams"), result: Some("InitializeResult") },
    MethodSpec { name: UNIT_SHUTDOWN, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("UnitShutdownParams"), result: None },
    MethodSpec { name: PLUGIN_LOAD, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("PluginLoadRequest"), result: Some("PluginLoadResponse") },
    MethodSpec { name: PLUGIN_UNLOAD, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("PluginUnloadRequest"), result: None },
    MethodSpec { name: HOOK_INVOKE, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("HookInvokeRequest"), result: Some("HookInvokeResponse") },
    MethodSpec { name: TOOL_EXECUTE, direction: Direction::KernelToUnit, kind: MessageKind::Request, required: true, params: Some("ToolExecuteRequest"), result: Some("ToolExecuteResponse") },
    MethodSpec { name: EVENT_NOTIFY, direction: Direction::KernelToUnit, kind: MessageKind::Notification, required: true, params: Some("EventNotify"), result: None },
    MethodSpec { name: DOLLAR_ACTIVE, direction: Direction::KernelToUnit, kind: MessageKind::Notification, required: false, params: Some("ActiveNotify"), result: None },
    MethodSpec { name: EVENT_TRUNCATED, direction: Direction::KernelToUnit, kind: MessageKind::Notification, required: true, params: Some("EventTruncated"), result: None },
    MethodSpec { name: EVENT_REPLAY_COMPLETE, direction: Direction::KernelToUnit, kind: MessageKind::Notification, required: true, params: None, result: None },
    MethodSpec { name: SERVICE_RESULT, direction: Direction::KernelToUnit, kind: MessageKind::Notification, required: true, params: Some("ServiceResult"), result: None },
    MethodSpec { name: SIGNAL_ABORT, direction: Direction::Both, kind: MessageKind::Notification, required: true, params: Some("AbortRequest"), result: None },
    MethodSpec { name: MANIFEST_REPORT, direction: Direction::UnitToKernel, kind: MessageKind::Notification, required: true, params: Some("ManifestReport"), result: None },
    MethodSpec { name: REPORT_CAPABILITY, direction: Direction::UnitToKernel, kind: MessageKind::Notification, required: true, params: Some("CapabilityReport"), result: None },
    MethodSpec { name: WORKER_REBUILT, direction: Direction::UnitToKernel, kind: MessageKind::Notification, required: true, params: Some("WorkerRebuilt"), result: None },
    MethodSpec { name: EVENT_ACK, direction: Direction::UnitToKernel, kind: MessageKind::Notification, required: true, params: Some("EventAck"), result: None },
    MethodSpec { name: SERVICE_CALL, direction: Direction::UnitToKernel, kind: MessageKind::Notification, required: true, params: Some("ServiceCall"), result: None },
];

/// 事件登记（`x-cordis-events`）。
pub const EVENTS: [EventSpec; 38] = [
    EventSpec { name: "chat/headers", method: HOOK_INVOKE },
    EventSpec { name: "chat/message", method: HOOK_INVOKE },
    EventSpec { name: "chat/params", method: HOOK_INVOKE },
    EventSpec { name: "chat/system", method: HOOK_INVOKE },
    EventSpec { name: "commands/definitions", method: HOOK_INVOKE },
    EventSpec { name: "commands/execute", method: HOOK_INVOKE },
    EventSpec { name: "session/compact", method: HOOK_INVOKE },
    EventSpec { name: "session/info", method: HOOK_INVOKE },
    EventSpec { name: "shell/env", method: HOOK_INVOKE },
    EventSpec { name: "subagent/execute", method: HOOK_INVOKE },
    EventSpec { name: "text/complete", method: HOOK_INVOKE },
    EventSpec { name: "tools/call", method: HOOK_INVOKE },
    EventSpec { name: "tools/definition", method: HOOK_INVOKE },
    EventSpec { name: "tools/permission", method: HOOK_INVOKE },
    EventSpec { name: "message.created", method: EVENT_NOTIFY },
    EventSpec { name: "session.created", method: EVENT_NOTIFY },
    EventSpec { name: "session.goal.updated", method: EVENT_NOTIFY },
    EventSpec { name: "tool.execute.result", method: EVENT_NOTIFY },
    EventSpec { name: "subagent/start", method: HOOK_INVOKE },
    EventSpec { name: "installation.updated", method: EVENT_NOTIFY },
    EventSpec { name: "session.updated", method: EVENT_NOTIFY },
    EventSpec { name: "session.deleted", method: EVENT_NOTIFY },
    EventSpec { name: "session.status", method: EVENT_NOTIFY },
    EventSpec { name: "session.idle", method: EVENT_NOTIFY },
    EventSpec { name: "session.compacted", method: EVENT_NOTIFY },
    EventSpec { name: "session.error", method: EVENT_NOTIFY },
    EventSpec { name: "message.updated", method: EVENT_NOTIFY },
    EventSpec { name: "message.removed", method: EVENT_NOTIFY },
    EventSpec { name: "message.part.delta", method: EVENT_NOTIFY },
    EventSpec { name: "message.part.updated", method: EVENT_NOTIFY },
    EventSpec { name: "message.part.removed", method: EVENT_NOTIFY },
    EventSpec { name: "permission.asked", method: EVENT_NOTIFY },
    EventSpec { name: "permission.replied", method: EVENT_NOTIFY },
    EventSpec { name: "permission.updated", method: EVENT_NOTIFY },
    EventSpec { name: "file.edited", method: EVENT_NOTIFY },
    EventSpec { name: "file.watcher.updated", method: EVENT_NOTIFY },
    EventSpec { name: "todo.updated", method: EVENT_NOTIFY },
    EventSpec { name: "command.executed", method: EVENT_NOTIFY },
];

/// SDK 反向调用方法登记（`x-cordis-sdk-methods`）。
pub const SDK_METHODS: [&str; 7] = [
    "promptAsync",
    "session.fork",
    "create",
    "abort",
    "session.messages",
    "command.list",
    "mcp.status",
];

/// 按插件合并统计已放弃回调发出的反向请求。
pub const CAPABILITY_REASON_FRAME_STALE: &str = "frame.stale";

/// 由内核按请求统计 hook 墙钟到期。
pub const CAPABILITY_REASON_BUDGET_WALL_CLOCK: &str = "budget.wall_clock";

/// 同一插件被记嫌疑达到停用次数。
pub const CAPABILITY_REASON_PLUGIN_DISABLED: &str = "plugin.disabled";

/// 内核收到 worker/rebuilt 后记录，按消息来源归属单元并计入适用的重启闸门。
pub const CAPABILITY_REASON_WORKER_REBUILT: &str = "worker.rebuilt";

/// 单元达到重启闸门次数，由内核停止并报告。
pub const CAPABILITY_REASON_UNIT_CRASH_LOOP: &str = "unit.crash_loop";

/// 插件执行或 Worker 启动失败。
pub const PLUGIN_FAILED: i32 = -32000;

/// `PLUGIN_FAILED` 的原因码。
pub const REASON_WORKER_START_FAILED: &str = "worker.start_failed";

/// `PLUGIN_FAILED` 的原因码。
pub const REASON_PLUGIN_FAILED: &str = "plugin.failed";

/// 握手时协议版本没有交集，data 带双方的版本清单。
pub const PROTOCOL_MISMATCH: i32 = -32001;

/// `PROTOCOL_MISMATCH` 的原因码。
pub const REASON_UNIT_PROTOCOL_MISMATCH: &str = "unit.protocol_mismatch";

/// 握手时对端缺必需的方法，data.missing 列出缺少的方法。
pub const METHOD_MISSING: i32 = -32002;

/// `METHOD_MISSING` 的原因码。
pub const REASON_UNIT_METHOD_MISSING: &str = "unit.method_missing";

/// 请求被拒绝，data.code 给出原因。
pub const DENIED: i32 = -32003;

/// `DENIED` 的原因码。
pub const REASON_UNIT_NOT_READY: &str = "unit.not_ready";

/// `DENIED` 的原因码。
pub const REASON_BUDGET_INFLIGHT: &str = "budget.inflight";

/// `DENIED` 的原因码。
pub const REASON_SERVICE_NOT_OFFERED: &str = "service.not_offered";

/// `DENIED` 的原因码。
pub const REASON_GRANT_MISSING: &str = "grant.missing";

/// `DENIED` 的原因码。
pub const REASON_SETTINGS_OUT_OF_SCOPE: &str = "settings.out_of_scope";

/// `DENIED` 的原因码。
pub const REASON_SESSION_OUT_OF_SCOPE: &str = "session.out_of_scope";

/// `DENIED` 的原因码。
pub const REASON_BUDGET_NEXT_LIMIT: &str = "budget.next_limit";

/// `DENIED` 的原因码。
pub const REASON_NEXT_CONCURRENT: &str = "next.concurrent";

/// `DENIED` 的原因码。
pub const REASON_BUDGET_NESTING_DEPTH: &str = "budget.nesting_depth";

/// `DENIED` 的原因码。
pub const REASON_EVENT_NOT_EMITTABLE: &str = "event.not_emittable";

/// `DENIED` 的原因码。
pub const REASON_PLUGIN_PROTECTED: &str = "plugin.protected";

/// `DENIED` 的原因码。
pub const REASON_ISOLATE_DENIED: &str = "isolate.denied";

/// 请求过期或单元内执行方已不在。
pub const STALE: i32 = -32004;

/// `STALE` 的原因码。
pub const REASON_OBJECT_STALE: &str = "object.stale";

/// `STALE` 的原因码。
pub const REASON_FRAME_STALE: &str = "frame.stale";

/// `STALE` 的原因码。
pub const REASON_CALL_ABORTED: &str = "call.aborted";

/// `STALE` 的原因码。
pub const REASON_WORKER_GONE: &str = "worker.gone";

/// `STALE` 的原因码。
pub const REASON_BUDGET_WALL_CLOCK: &str = "budget.wall_clock";

/// hook/next 继续的内层链抛错。
pub const CHAIN_ERROR: i32 = -32005;

/// `CHAIN_ERROR` 的原因码。
pub const REASON_CHAIN_THROWN: &str = "chain.thrown";

/// 消息不符合 JSON-RPC 2.0 的格式，或请求帧超过单帧上限（data 带 limitBytes 与 readBytes）。
pub const INVALID_REQUEST: i32 = -32600;

/// `INVALID_REQUEST` 的原因码。
pub const REASON_PROTOCOL_INVALID_REQUEST: &str = "protocol.invalid_request";

/// `INVALID_REQUEST` 的原因码。
pub const REASON_PROTOCOL_FRAME_TOO_LARGE: &str = "protocol.frame_too_large";

/// 方法不存在。
pub const METHOD_NOT_FOUND: i32 = -32601;

/// `METHOD_NOT_FOUND` 的原因码。
pub const REASON_PROTOCOL_METHOD_NOT_FOUND: &str = "protocol.method_not_found";

/// 参数不符合选定版本的 schema，含信封多出的字段。
pub const INVALID_PARAMS: i32 = -32602;

/// `INVALID_PARAMS` 的原因码。
pub const REASON_PROTOCOL_INVALID_PARAMS: &str = "protocol.invalid_params";

/// `INVALID_PARAMS` 的原因码。
pub const REASON_ADAPTER_UNSUPPORTED: &str = "adapter.unsupported";

/// `INVALID_PARAMS` 的原因码。
pub const REASON_UNIT_ALREADY_INITIALIZED: &str = "unit.already_initialized";

/// 处理方处理请求时内部出错。
pub const INTERNAL_ERROR: i32 = -32603;

/// `INTERNAL_ERROR` 的原因码。
pub const REASON_PROTOCOL_INTERNAL: &str = "protocol.internal";

/// `INTERNAL_ERROR` 的原因码。
pub const REASON_PROTOCOL_ENCODE: &str = "protocol.encode";

/// 帧无法解析为 JSON，回复的 id 为 null。
pub const PARSE_ERROR: i32 = -32700;

/// `PARSE_ERROR` 的原因码。
pub const REASON_PROTOCOL_PARSE: &str = "protocol.parse";

pub(crate) const MIN_FRAME_ID: u64 = 0;
/// 帧 `id` 的上限（I-JSON 整数范围，两侧都能精确表示）。
pub const MAX_FRAME_ID: u64 = 9007199254740991;

/// 开放枚举：类型名、已知值、回退值。
pub(crate) const OPEN_ENUMS: [(&str, &[&str], &str); 3] = [
    ("AdapterStatusKind", &["ok", "degraded", "unsupported"], "unsupported"),
    ("DecisionKind", &["allow", "deny", "ask"], "deny"),
    ("OutcomeKind", &["ok", "thrown", "infrastructure", "not_run"], "infrastructure"),
];

/// 通向开放枚举的字段：所属类型、字段名、字段类型、是否数组。
pub(crate) const ENUM_FIELDS: [(&str, &str, &str, bool); 6] = [
    ("AdapterStatus", "status", "AdapterStatusKind", false),
    ("HookDecision", "kind", "DecisionKind", false),
    ("HookInvokeResponse", "plugins", "PluginOutcome", true),
    ("InitializeResult", "adapters", "AdapterStatus", true),
    ("PluginOutcome", "decision", "HookDecision", false),
    ("PluginOutcome", "outcome", "OutcomeKind", false),
];

/// 取消一次在途调用（双向通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct AbortRequest {
    /// 调用的业务标识，可复用，不用于取消配对。
    #[serde(rename = "callId")]
    pub call_id: String,
    /// hook 和 tool 使用 JSON-RPC id，sdk 使用 service/call 的 serviceSeq。按连接代次及编号匹配尚未结束的请求。
    #[serde(rename = "requestId")]
    pub request_id: u64,
    /// 调用所属类别。
    #[serde(rename = "scope")]
    pub scope: AbortScope,
}

crate::object_only!(AbortRequest, |map| {
    if let Some(field) = map.get_mut("requestId") {
        crate::check_integer(field, "AbortRequest.requestId", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 调用类别：`hook` hook 调用；`tool` 工具执行；`sdk` SDK 反向调用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AbortScope {
    /// `hook`
    #[serde(rename = "hook")]
    Hook,
    /// `tool`
    #[serde(rename = "tool")]
    Tool,
    /// `sdk`
    #[serde(rename = "sdk")]
    Sdk,
}

/// 内核按插件下发的当前活跃会话通知；active 缺省表示该实例没有可用活跃会话。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ActiveNotify {
    #[serde(rename = "active", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub active: Option<ActiveSession>,
    /// 目标插件标识；通知不交给插件，只由单元运行时更新该实例的回调外会话。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
}

crate::object_only!(ActiveNotify);

/// 内核当前活跃会话及其工作目录。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ActiveSession {
    /// 会话当前工作目录。
    #[serde(rename = "cwd")]
    pub cwd: String,
    /// 会话标识。
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

crate::object_only!(ActiveSession);

/// 一个运行时适配器的基线与接受范围。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct AdapterDeclaration {
    /// 接受的版本范围。
    #[serde(rename = "accepts")]
    pub accepts: String,
    /// 插件 API 名。
    #[serde(rename = "api")]
    pub api: String,
    /// 适配器基线版本。
    #[serde(rename = "baseline")]
    pub baseline: String,
    /// 生态键。
    #[serde(rename = "ecosystem")]
    pub ecosystem: String,
}

crate::object_only!(AdapterDeclaration);

/// 适配器状态。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct AdapterStatus {
    /// 生态键。
    #[serde(rename = "ecosystem")]
    pub ecosystem: String,
    /// 状态。
    #[serde(rename = "status")]
    pub status: AdapterStatusKind,
}

crate::object_only!(AdapterStatus);

/// 适配器状态取值：`ok` 可用；`degraded` 部分能力不可用；`unsupported` 不支持。
///
/// 开放枚举：读到不认识的值时取 `unsupported`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum AdapterStatusKind {
    /// `ok`
    #[serde(rename = "ok")]
    Ok,
    /// `degraded`
    #[serde(rename = "degraded")]
    Degraded,
    /// `unsupported`
    #[serde(rename = "unsupported")]
    Unsupported,
}

impl<'de> Deserialize<'de> for AdapterStatusKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "ok" => Self::Ok,
            "degraded" => Self::Degraded,
            "unsupported" => Self::Unsupported,
            _ => {
                crate::unknown_value("AdapterStatusKind", &raw, "unsupported");
                Self::Unsupported
            }
        })
    }
}

/// 能力报告的一条（单元 → 内核通知），例如插件用了单元不支持的 hook。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct CapabilityReport {
    /// 合并上报的次数，如 frame.stale。省略时表示一次。
    #[serde(rename = "count", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    /// 说明。
    #[serde(rename = "detail", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// 插件标识。插件报告应携带；worker.rebuilt 无法归因到插件时可省略。
    #[serde(rename = "pluginId", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
    /// 开放原因码。相关登记见 Boundary 的 x-cordis-capability-reasons，也保留未识别的原因码。
    #[serde(rename = "reason")]
    pub reason: String,
}

crate::object_only!(CapabilityReport, |map| {
    if let Some(field) = map.get_mut("count") {
        crate::check_integer(field, "CapabilityReport.count", 1, 9007199254740991)?;
    }
    Ok(())
});

/// 插件声明的一个命令。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct CommandDeclaration {
    /// 说明。
    #[serde(rename = "description", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 命令名。
    #[serde(rename = "name")]
    pub name: String,
}

crate::object_only!(CommandDeclaration);

/// 决定取值：`allow` 放行；`deny` 拒绝；`ask` 询问用户。
///
/// 开放枚举：读到不认识的值时取 `deny`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum DecisionKind {
    /// `allow`
    #[serde(rename = "allow")]
    Allow,
    /// `deny`
    #[serde(rename = "deny")]
    Deny,
    /// `ask`
    #[serde(rename = "ask")]
    Ask,
}

impl<'de> Deserialize<'de> for DecisionKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "allow" => Self::Allow,
            "deny" => Self::Deny,
            "ask" => Self::Ask,
            _ => {
                crate::unknown_value("DecisionKind", &raw, "deny");
                Self::Deny
            }
        })
    }
}

/// 插件确认已处理到某个事件（单元 → 内核通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct EventAck {
    /// 已处理到的事件标识。
    #[serde(rename = "cursor")]
    pub cursor: String,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
}

crate::object_only!(EventAck);

/// 内核投给单元的事件（内核 → 单元通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct EventNotify {
    /// 事件标识，也是游标。
    #[serde(rename = "id")]
    pub id: String,
    /// 载荷。
    #[serde(rename = "payload", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Map<String, serde_json::Value>>,
    /// 只投给这些插件；缺省投给全部订阅者。
    #[serde(rename = "pluginIds", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub plugin_ids: Option<Vec<String>>,
    /// 是否为补投。
    #[serde(rename = "replayed")]
    pub replayed: bool,
    /// 发生时间。
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    /// 载荷是否被截断。
    #[serde(rename = "truncated")]
    pub truncated: bool,
    /// 事件类型。
    #[serde(rename = "type")]
    pub r#type: String,
}

crate::object_only!(EventNotify);

/// 补投不全的通知（内核 → 单元通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct EventTruncated {
    /// 不可补投范围的起始游标（含）。
    #[serde(rename = "cursor")]
    pub cursor: String,
    /// 丢弃的事件数，仅用于统计。
    #[serde(rename = "droppedCount")]
    pub dropped_count: u64,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// 原因。
    #[serde(rename = "reason")]
    pub reason: String,
    /// 不可补投范围的截止游标（含），仅适用于指定插件。
    #[serde(rename = "through")]
    pub through: String,
}

crate::object_only!(EventTruncated, |map| {
    if let Some(field) = map.get_mut("droppedCount") {
        crate::check_integer(field, "EventTruncated.droppedCount", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 授权种类：`sdk` SDK 反向调用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrantKind {
    /// `sdk`
    #[serde(rename = "sdk")]
    Sdk,
}

/// 调用发生的会话上下文。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookContext {
    /// 代理标识。
    #[serde(rename = "agentID", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// 工作目录。
    #[serde(rename = "cwd", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// 调用帧。
    #[serde(rename = "frame", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub frame: Option<HookFrame>,
    /// 所属调用。
    #[serde(rename = "invoke", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub invoke: Option<String>,
    /// 会话标识。
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

crate::object_only!(HookContext);

/// 决策。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookDecision {
    /// 决定。
    #[serde(rename = "kind")]
    pub kind: DecisionKind,
    /// 理由。
    #[serde(rename = "reason", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

crate::object_only!(HookDecision);

/// 插件声明的一个 hook。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookDeclaration {
    /// 标准事件名。
    #[serde(rename = "event")]
    pub event: String,
    /// 插件侧的 hook 名。
    #[serde(rename = "hook")]
    pub hook: String,
    /// 派发模式。
    #[serde(rename = "mode")]
    pub mode: HookMode,
    /// 阶段。
    #[serde(rename = "phase")]
    pub phase: HookPhase,
}

crate::object_only!(HookDeclaration);

/// 调用帧：`callback` 插件回调；`fallback` 回退。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HookFrame {
    /// `callback`
    #[serde(rename = "callback")]
    Callback,
    /// `fallback`
    #[serde(rename = "fallback")]
    Fallback,
}

/// 一项反向调用授权。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookGrant {
    /// 允许的 SDK 方法，取值见 Boundary.schema.json 的 x-cordis-sdk-methods。
    #[serde(rename = "capabilities")]
    pub capabilities: Vec<String>,
    /// 授权标识。
    #[serde(rename = "grantId")]
    pub grant_id: String,
    /// 授权种类。
    #[serde(rename = "kind")]
    pub kind: GrantKind,
    /// 授权覆盖的会话。
    #[serde(rename = "sessionIds")]
    pub session_ids: Vec<String>,
}

crate::object_only!(HookGrant);

/// 内核请求单元对一个批次的插件执行 hook。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookInvokeRequest {
    /// 批次里的插件，按执行顺序。
    #[serde(rename = "batch")]
    pub batch: Vec<String>,
    /// 预算（毫秒）。
    #[serde(rename = "budgetMs")]
    pub budget_ms: u64,
    /// 调用标识。
    #[serde(rename = "callId")]
    pub call_id: String,
    /// 会话上下文。
    #[serde(rename = "ctx")]
    pub ctx: HookContext,
    /// 事件数据快照。
    #[serde(rename = "data")]
    pub data: serde_json::Map<String, serde_json::Value>,
    /// 标准事件名。
    #[serde(rename = "event")]
    pub event: String,
    /// 要调用的插件侧 hook 名。
    #[serde(rename = "hooks")]
    pub hooks: Vec<String>,
    /// 阶段。
    #[serde(rename = "phase")]
    pub phase: HookPhase,
    /// 不许改写的路径。
    #[serde(rename = "pinned")]
    pub pinned: Vec<String>,
    /// 值为 undefined 的路径。
    #[serde(rename = "undef")]
    pub undef: Vec<String>,
}

crate::object_only!(HookInvokeRequest, |map| {
    if let Some(field) = map.get_mut("budgetMs") {
        crate::check_integer(field, "HookInvokeRequest.budgetMs", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 单元对 `hook/invoke` 的回复：按插件逐个给出结果。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookInvokeResponse {
    /// 各插件的结果。
    #[serde(rename = "plugins")]
    pub plugins: Vec<PluginOutcome>,
}

crate::object_only!(HookInvokeResponse);

/// 派发模式：`chain` 依次改写；`notify` 只通知；`decide` 给出决定。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HookMode {
    /// `chain`
    #[serde(rename = "chain")]
    Chain,
    /// `notify`
    #[serde(rename = "notify")]
    Notify,
    /// `decide`
    #[serde(rename = "decide")]
    Decide,
}

/// 一条 JSON Patch 操作。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct HookPatch {
    /// 操作。
    #[serde(rename = "op")]
    pub op: PatchOp,
    /// JSON Pointer。
    #[serde(rename = "path")]
    pub path: String,
    /// 新值。
    #[serde(rename = "value", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
}

crate::object_only!(HookPatch);

/// hook 阶段：`before` 事件发生前；`after` 事件发生后；`decide` 决策；`transform` 改写变换；`notify` 旁听通知。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HookPhase {
    /// `before`
    #[serde(rename = "before")]
    Before,
    /// `after`
    #[serde(rename = "after")]
    After,
    /// `decide`
    #[serde(rename = "decide")]
    Decide,
    /// `transform`
    #[serde(rename = "transform")]
    Transform,
    /// `notify`
    #[serde(rename = "notify")]
    Notify,
}

/// 内核发给单元的握手参数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct InitializeParams {
    /// 内核期望单元提供的运行时适配器。
    #[serde(rename = "adapters")]
    pub adapters: Vec<AdapterDeclaration>,
    /// 调试开关。
    #[serde(rename = "debug")]
    pub debug: bool,
    /// 本单元承载的生态键，如 `codeagent`。
    #[serde(rename = "ecosystem")]
    pub ecosystem: String,
    /// 内核可接受的协议版本集合。
    #[serde(rename = "protocolVersions")]
    pub protocol_versions: Vec<String>,
    /// 内核按可信策略判定的安全类插件名单。省略时为空。
    #[serde(rename = "securityPluginIds", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub security_plugin_ids: Option<Vec<String>>,
    /// 工作区目录。
    #[serde(rename = "workspace")]
    pub workspace: String,
}

crate::object_only!(InitializeParams);

/// 单元对握手的应答。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct InitializeResult {
    /// 各适配器状态。
    #[serde(rename = "adapters")]
    pub adapters: Vec<AdapterStatus>,
    /// 单元隔离自检结果。
    #[serde(rename = "isolation")]
    pub isolation: IsolationInfo,
    /// 单元实现的方法清单。
    #[serde(rename = "methods")]
    pub methods: Vec<String>,
    /// 单元选定的协议版本。
    #[serde(rename = "protocolVersion")]
    pub protocol_version: String,
}

crate::object_only!(InitializeResult);

/// 单元隔离自检结果。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct IsolationInfo {
    /// 单元内插件 Worker 与运行时核心之间的通道形式。
    #[serde(rename = "channel")]
    pub channel: String,
    /// 环境变量是否已按白名单过滤。
    #[serde(rename = "envFiltered")]
    pub env_filtered: bool,
}

crate::object_only!(IsolationInfo);

/// JSON-RPC 错误对象。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct JsonRpcError {
    /// 错误码，见架构说明书 KT-2「失败分类」。
    #[serde(rename = "code")]
    pub code: i32,
    /// 原因码及附加数据。
    #[serde(rename = "data")]
    pub data: JsonRpcErrorData,
    /// 简短说明。
    #[serde(rename = "message")]
    pub message: String,
}

crate::object_only!(JsonRpcError, |map| {
    if let Some(field) = map.get_mut("code") {
        crate::check_integer(field, "JsonRpcError.code", -2147483648, 2147483647)?;
    }
    Ok(())
});

/// 错误附加数据。按错误码附带详情，附加字段原样透传。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct JsonRpcErrorData {
    /// 原因码，见 Boundary 的 x-cordis-error-codes。保留未知原因码。
    #[serde(rename = "code")]
    pub code: String,
    /// 单帧字节上限。protocol.frame_too_large 必须携带。
    #[serde(rename = "limitBytes", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub limit_bytes: Option<u64>,
    /// 超限行的字节数，自上一个换行起算，含结尾的换行。protocol.frame_too_large 必须携带。
    #[serde(rename = "readBytes", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub read_bytes: Option<u64>,
    /// 错误详情中的附加字段。
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

crate::object_only!(JsonRpcErrorData, |map| {
    if let Some(field) = map.get_mut("code") {
        crate::check_string(field, |text| text.chars().count() as u64 >= 1, "JsonRpcErrorData.code 不满足 minLength: 1")?;
    }
    if let Some(field) = map.get_mut("limitBytes") {
        crate::check_integer(field, "JsonRpcErrorData.limitBytes", 0, 9007199254740991)?;
    }
    if let Some(field) = map.get_mut("readBytes") {
        crate::check_integer(field, "JsonRpcErrorData.readBytes", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 通道上的一帧。按字段组合分三种，读端在分派或配对前先判形状：有 `method`、`id` 为整数是请求；有 `method`、没有 `id` 是通知；没有 `method`、`id` 为整数，且 `result` 与 `error` 恰好有一个，是回复。对端无法确定配对编号时（帧不是 JSON、超限帧头里取不到 `id`）回的错误 `id` 为 `null`、只带 `error`。其他组合不合法。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct JsonRpcFrame {
    /// 失败回复的错误。
    #[serde(rename = "error", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
    /// 请求与回复的配对编号；通知没有。取值在 I-JSON 的整数范围内（不超过 2^53-1），两侧都能精确表示；只有无法配对的错误回复写 `null`。
    #[serde(rename = "id", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub id: Option<Option<u64>>,
    /// 固定为 `2.0`。
    #[serde(rename = "jsonrpc")]
    pub jsonrpc: String,
    /// 方法名；回复没有。
    #[serde(rename = "method", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// 请求或通知的参数。
    #[serde(rename = "params", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    /// 成功回复的结果。
    #[serde(rename = "result", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
}

crate::object_only!(JsonRpcFrame, |map| {
    if let Some(field) = map.get_mut("id") {
        crate::check_integer(field, "JsonRpcFrame.id", 0, 9007199254740991)?;
    }
    if let Some(field) = map.get_mut("jsonrpc") {
        crate::check_string(field, |text| text == "2.0", "JsonRpcFrame.jsonrpc 不满足 pattern: \"^2\\\\.0$\"")?;
    }
    Ok(())
});

/// 单元报告一个插件的贡献（单元 → 内核通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ManifestReport {
    /// 声明的命令。
    #[serde(rename = "commands")]
    pub commands: Vec<CommandDeclaration>,
    /// 声明的 hook。
    #[serde(rename = "hooks")]
    pub hooks: Vec<HookDeclaration>,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// 入口内容摘要。
    #[serde(rename = "sourceDigest", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub source_digest: Option<String>,
    /// 订阅的事件。
    #[serde(rename = "subscriptions")]
    pub subscriptions: Vec<String>,
    /// 声明的工具。
    #[serde(rename = "tools")]
    pub tools: Vec<ToolDeclaration>,
}

crate::object_only!(ManifestReport);

/// 结果种类：`ok` 正常返回；`thrown` 插件抛错；`infrastructure` 基础设施失败；`not_run` 链已中止、没有执行。
///
/// 开放枚举：读到不认识的值时取 `infrastructure`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum OutcomeKind {
    /// `ok`
    #[serde(rename = "ok")]
    Ok,
    /// `thrown`
    #[serde(rename = "thrown")]
    Thrown,
    /// `infrastructure`
    #[serde(rename = "infrastructure")]
    Infrastructure,
    /// `not_run`
    #[serde(rename = "not_run")]
    NotRun,
}

impl<'de> Deserialize<'de> for OutcomeKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "ok" => Self::Ok,
            "thrown" => Self::Thrown,
            "infrastructure" => Self::Infrastructure,
            "not_run" => Self::NotRun,
            _ => {
                crate::unknown_value("OutcomeKind", &raw, "infrastructure");
                Self::Infrastructure
            }
        })
    }
}

/// JSON Patch 操作种类：`add` 新增；`replace` 替换；`remove` 删除。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PatchOp {
    /// `add`
    #[serde(rename = "add")]
    Add,
    /// `replace`
    #[serde(rename = "replace")]
    Replace,
    /// `remove`
    #[serde(rename = "remove")]
    Remove,
}

/// 内核请求单元装载一个插件。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PluginLoadRequest {
    /// 插件看到的项目目录。
    #[serde(rename = "directory")]
    pub directory: String,
    /// 生态键。
    #[serde(rename = "ecosystem")]
    pub ecosystem: String,
    /// 插件入口文件。
    #[serde(rename = "entry")]
    pub entry: String,
    /// 授予插件的反向调用授权。
    #[serde(rename = "grants")]
    pub grants: Vec<HookGrant>,
    /// 装载时交给插件的初始化数据。
    #[serde(rename = "init")]
    pub init: serde_json::Map<String, serde_json::Value>,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// 来源作用域，如 `global`。
    #[serde(rename = "scope")]
    pub scope: String,
    /// 入口内容摘要。
    #[serde(rename = "sourceDigest", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub source_digest: Option<String>,
    /// 插件看到的工作树目录。
    #[serde(rename = "worktree")]
    pub worktree: String,
}

crate::object_only!(PluginLoadRequest);

/// 单元对 `plugin/load` 的回复。单元先发 `manifest/report` 再回复，两者走同一条通道，内核按到达顺序处理。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PluginLoadResponse {
    /// 单元内的装载序号。
    #[serde(rename = "loadSeq")]
    pub load_seq: u64,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
}

crate::object_only!(PluginLoadResponse, |map| {
    if let Some(field) = map.get_mut("loadSeq") {
        crate::check_integer(field, "PluginLoadResponse.loadSeq", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 一个插件的 hook 结果。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PluginOutcome {
    /// 决策结果。
    #[serde(rename = "decision", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub decision: Option<HookDecision>,
    /// 失败细节。
    #[serde(rename = "detail", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// 失败说明。
    #[serde(rename = "message", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// 结果种类。
    #[serde(rename = "outcome")]
    pub outcome: OutcomeKind,
    /// 对事件数据的 JSON Patch。
    #[serde(rename = "patch", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub patch: Option<Vec<HookPatch>>,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
}

crate::object_only!(PluginOutcome);

/// 内核请求单元卸载一个插件。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PluginUnloadRequest {
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
}

crate::object_only!(PluginUnloadRequest);

/// 插件经单元发起的反向调用（单元 → 内核通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ServiceCall {
    /// 参数。
    #[serde(rename = "args")]
    pub args: serde_json::Value,
    /// 发起时所在的调用。
    #[serde(rename = "callId")]
    pub call_id: String,
    /// 会话上下文。
    #[serde(rename = "ctx")]
    pub ctx: HookContext,
    /// SDK 方法名。允许的值由 Boundary.schema.json 的 x-cordis-sdk-methods 登记。
    #[serde(rename = "method")]
    pub method: String,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// 服务名。Extension 存量 `client` 方法统一映射到 `sdk` 方法，不新增 `client` 服务。
    #[serde(rename = "service")]
    pub service: String,
    /// 反向调用编号。同一连接内不得复用，结果和取消均按连接代次及此编号配对。
    #[serde(rename = "serviceSeq")]
    pub service_seq: u64,
}

crate::object_only!(ServiceCall, |map| {
    if let Some(field) = map.get_mut("serviceSeq") {
        crate::check_integer(field, "ServiceCall.serviceSeq", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 反向调用的错误。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ServiceErrorBody {
    /// 错误码，如 `grant.missing`。
    #[serde(rename = "code")]
    pub code: String,
    /// 细节。
    #[serde(rename = "detail", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// 说明。
    #[serde(rename = "message")]
    pub message: String,
}

crate::object_only!(ServiceErrorBody);

/// 反向调用的结果（内核 → 单元通知）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ServiceResult {
    /// 失败时的错误。
    #[serde(rename = "error", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub error: Option<ServiceErrorBody>,
    /// 是否成功。
    #[serde(rename = "ok")]
    pub ok: bool,
    /// 对应的反向调用序号。
    #[serde(rename = "serviceSeq")]
    pub service_seq: u64,
    /// 成功时的值。
    #[serde(rename = "value", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
}

crate::object_only!(ServiceResult, |map| {
    if let Some(field) = map.get_mut("serviceSeq") {
        crate::check_integer(field, "ServiceResult.serviceSeq", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 工具调用上下文。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ToolContext {
    /// 工具调用标识。
    #[serde(rename = "callId")]
    pub call_id: String,
    /// 项目目录。
    #[serde(rename = "directory")]
    pub directory: String,
    /// 会话标识。
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// 工作树目录。
    #[serde(rename = "worktree")]
    pub worktree: String,
}

crate::object_only!(ToolContext);

/// 插件声明的一个工具。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ToolDeclaration {
    /// 给模型看的说明。
    #[serde(rename = "description")]
    pub description: String,
    /// 工具名。
    #[serde(rename = "name")]
    pub name: String,
    /// 参数的 JSON Schema。
    #[serde(rename = "parameters")]
    pub parameters: serde_json::Map<String, serde_json::Value>,
}

crate::object_only!(ToolDeclaration);

/// 内核请求单元执行插件工具。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ToolExecuteRequest {
    /// 调用参数。
    #[serde(rename = "args")]
    pub args: serde_json::Map<String, serde_json::Value>,
    /// 预算（毫秒）。
    #[serde(rename = "budgetMs")]
    pub budget_ms: u64,
    /// 调用上下文。
    #[serde(rename = "context")]
    pub context: ToolContext,
    /// 插件标识。
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// 工具名。
    #[serde(rename = "tool")]
    pub tool: String,
}

crate::object_only!(ToolExecuteRequest, |map| {
    if let Some(field) = map.get_mut("budgetMs") {
        crate::check_integer(field, "ToolExecuteRequest.budgetMs", 0, 9007199254740991)?;
    }
    Ok(())
});

/// 单元对 `tool/execute` 的回复。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct ToolExecuteResponse {
    /// 是否为错误结果。
    #[serde(rename = "isError")]
    pub is_error: bool,
    /// 附加元数据。
    #[serde(rename = "metadata", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
    /// 给模型的输出。
    #[serde(rename = "output")]
    pub output: String,
}

crate::object_only!(ToolExecuteResponse);

/// `unit/shutdown` 的参数：空对象，也可以省略 `params`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct UnitShutdownParams {
}

crate::object_only!(UnitShutdownParams);

/// 新 Worker 就绪且已完成插件重载（单元 → 内核通知）。内核据此更新加载状态并补投未确认事件。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct WorkerRebuilt {
    /// 重载失败的插件。与成功名单互斥。
    #[serde(rename = "failedPluginIds")]
    pub failed_plugin_ids: Vec<String>,
    /// 重载成功的插件。
    #[serde(rename = "loadedPluginIds")]
    pub loaded_plugin_ids: Vec<String>,
    /// 本次重建归因的插件。无法归因时省略。
    #[serde(rename = "pluginId", default, deserialize_with = "crate::present", skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
}

crate::object_only!(WorkerRebuilt);

