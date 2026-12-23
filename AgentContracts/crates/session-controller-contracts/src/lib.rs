//! session_controller 单元的用户输入提交端口。
//!
//! `UserPromptSubmitWaterfall` 在受理一条用户输入、转交 Agent Runtime 之前派发：
//! 监听方可返回 `Block` 否决本轮提交（不发起模型请求），或 `Continue` 放行。
//! 仅用户提交触发；子代理派发不经过该入口。

use std::collections::BTreeMap;

use cordis_rs::Event;
use core_contracts::SessionId;
use std::path::PathBuf;

/// 会话启动来源。沿用 3.x 声明式 Hook 的词表，不包含新版 Claude 才引入的 fork。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionStartSource {
    Startup,
    Resume,
    Clear,
    Compact,
}

/// 本次进程的启动命令事实，供会话准备事件携带。
///
/// `CommandIntent` 属于 cmdline 契约；这里保存其可共享的投影，避免 session-controller
/// 依赖命令层类型，也避免把原始参数无限期暴露给业务监听方。
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StartupContext {
    /// 命令框架识别到的命令 ID（例如 headless.print）。
    pub command_id: String,
    /// 已解析选项名到值的映射。
    pub options: BTreeMap<String, OptionValue>,
}

/// 启动选项值。仅保留布尔 flag 与文本值两种通用形态。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OptionValue {
    Present,
    Text(String),
}

/// 一次用户输入提交的上下文。
#[derive(Clone, Debug)]
pub struct UserPromptSubmitInput {
    /// 目标会话。
    pub session_id: SessionId,
    /// 本轮原始用户输入文本。
    pub prompt: String,
    /// 会话当前工作目录。
    pub cwd: PathBuf,
}

/// 提交准入决定。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UserPromptSubmitDecision {
    /// 放行，继续受理并发起本轮。
    Continue,
    /// 否决本轮提交，不发起模型请求。
    Block { reason: String },
}

/// 用户输入提交准入 waterfall：`session-controller/user_prompt.submit`。
///
/// 链尾默认 `Continue`；任一监听方返回 `Block` 即短路否决。
pub struct UserPromptSubmitWaterfall;

impl Event for UserPromptSubmitWaterfall {
    const NAME: &'static str = "session-controller/user_prompt.submit";
    type Args = UserPromptSubmitInput;
    type Output = UserPromptSubmitDecision;
}

/// 会话准备完成的屏障输入。
#[derive(Clone, Debug)]
pub struct SessionReadyInput {
    /// 目标会话；进程级初始化（如 --init-only）尚无会话时为 None。
    pub session_id: Option<SessionId>,
    /// 会话当前工作目录；无会话时为进程工作目录。
    pub cwd: PathBuf,
    /// 会话启动来源。
    pub source: SessionStartSource,
    /// 当前活动模型，若已确定。
    pub model: Option<String>,
    /// Agent 类型，若已确定。
    pub agent_type: Option<String>,
    /// 本次进程启动命令事实。
    pub startup: StartupContext,
}

/// 会话准备屏障决定。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SessionReadyDecision {
    /// 继续受理输入或转交 Agent Runtime。
    Continue,
    /// 阻止本轮继续；对 --init-only 场景，命令层应按失败退出。
    Block { reason: String },
}

/// 会话准备屏障：`session-controller/session.ready`。
///
/// 在首次用户输入受理或首次转交 Runtime 前派发；链尾默认 Continue。
/// 事件只提供会话与启动事实，不承载具体插件语义（例如 Setup Hook 由 hook-management 自行判断）。
pub struct SessionReadyWaterfall;

impl Event for SessionReadyWaterfall {
    const NAME: &'static str = "session-controller/session.ready";
    type Args = SessionReadyInput;
    type Output = SessionReadyDecision;
}
