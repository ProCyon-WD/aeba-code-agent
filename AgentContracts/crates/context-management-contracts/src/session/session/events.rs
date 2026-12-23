//! session 的事件契约。

use crate::SessionId;
use crate::context::context_token_meter::PermissionMode;
use core_contracts::{AgentId, ModelRef, ToolCallId};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, collections::HashMap, path::PathBuf};

use super::{Message, MessageId, ParentType};

/// 启动会话的来源。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SessionStartSource {
    /// 新建会话。
    #[default]
    New,
    /// 恢复已有会话。
    Resume,
}

/// `session/start` 的载荷：会话启动事实与本次请求的可选元数据。
///
/// 可选字段只描述本次启动请求的上下文；`None` 表示调用方没有声明，不代表默认值。
#[derive(Clone, Debug, Default)]
pub struct SessionStartPayload {
    pub session_id: SessionId,
    pub source: SessionStartSource,
    /// 本次会话生效的权限模式。
    pub permission_mode: Option<PermissionMode>,
    /// 发起会话的 Agent 类型。
    pub agent_type: Option<String>,
    /// 发起会话的 Agent 实例标识。
    pub agent_id: Option<AgentId>,
    /// 是否来自 KIA 仓库。
    pub is_kia_repo: Option<bool>,
    /// 本次会话使用的模型。
    pub model: Option<ModelRef>,
}

/// 触发会话状态恢复的入口。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionRestoreSource {
    Open,
    Resume,
    InternalRestore,
}

/// `session-management/session/state-restored` 的业务属性；会话归属在外层 `session_id`。
///
/// 转录恢复后、SessionStart hook 之前发布。元数据由 session-meta 订阅并回填。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionStateRestoredPayload {
    pub source: SessionRestoreSource,
    /// 会话的工作目录。
    pub cwd: PathBuf,
    /// 会话的创建时刻，Unix 毫秒；转录里没有可靠的创建时间时为 `None`。
    pub created_at: Option<u64>,
    /// 父会话：`Some` 表示本会话由该会话派生（子代理、团队成员、继承型分叉），`None` 是普通主会话。
    ///
    /// 取「转录 init 记录 → 打开时的父会话断言」，与会话查询的 `parentID` 同源；恢复方据此把
    /// 子会话归到父会话下，不必再回读转录。
    pub parent_session_id: Option<SessionId>,
    /// 父子关系形态；旧转录没有记录（`None`）时调用方不得据此推断「非子代理」。
    pub parent_type: Option<ParentType>,
}

/// `session/restored` 在转录加载后发布，携带重建工具结果替换状态所需的会话历史。
#[derive(Clone, Debug)]
pub struct SessionRestoredPayload {
    pub session_id: SessionId,
    pub messages: Vec<Message>,
    pub source: SessionRestoredSource,
    /// 子代理恢复时可读取父级替换状态。
    pub inherited_replacements: Option<HashMap<ToolCallId, String>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionRestoredSource {
    Main,
    Subagent,
}

/// `session-management/session/created` 的业务属性；会话归属在外层 `session_id`。
/// 通过 `emit` 通知**新会话**已登记。
///
/// 恢复已有会话不发布该事件（只发 `session/state-restored`）：订阅方据此触发元数据初值，
/// 恢复重发会让初值覆盖已持久化的元数据。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionCreatedPayload {
    pub cwd: PathBuf,
    /// 创建会话的请求参数（例如 `title`），键是请求里的字段名。
    ///
    /// 会话插件只负责原样转交，不解释这些参数；订阅方（例如 session-meta）按需取用。
    pub params: BTreeMap<String, serde_json::Value>,
    /// 父会话：`Some` 表示本会话由该会话派生（子代理、团队成员、继承型分叉），`None` 是普通主会话。
    ///
    /// 分叉同样有父会话（来源会话），它与 [`Self::parent_type`] 一起表达「谁派生了本会话」；
    /// 与创建请求参数里的同名键不同，这里是会话所有者已确认的事实。
    pub parent_session_id: Option<SessionId>,
    /// 父子关系形态：创建时即确定（带父会话记 [`ParentType::Parent`]，分叉按是否给出子代理标识
    /// 记 [`ParentType::Parent`] 或 [`ParentType::ForkRoot`]，其余记 [`ParentType::Root`]）。
    pub parent_type: ParentType,
}

/// 会话完成 dispose 后通过 `emit` 发布 `session/next/closed`。
///
/// 对外 SSE 事件名是 `session.deleted`：会话关闭后不再可用，沿用它兼容既有客户端。
/// 载荷带上关闭时的工作目录与关闭原因，订阅方（例如 SessionEnd hook）不必再回读已注销的会话。
///
/// 关闭原因按 Core 中实际触发关闭的路径划分，不是对外约定的固定词表；`as_str` 给出 hook 输入的字符串形式。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionCloseReason {
    /// 调用方主动关闭（用户退出、关闭会话命令等）。
    UserRequest,
    /// 切换到新会话时销毁旧会话。
    Switch,
    /// 删除会话前关闭。
    Delete,
    /// 进程或服务退出时回收会话。
    Shutdown,
    /// 无法归类的原因（缺省取值）。
    #[default]
    Other,
}

impl SessionCloseReason {
    /// 对外的字符串取值，供 hook 输入与配置匹配使用。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UserRequest => "user_request",
            Self::Switch => "switch",
            Self::Delete => "delete",
            Self::Shutdown => "shutdown",
            Self::Other => "other",
        }
    }
}

/// `session-management/session/next/closed` 的业务属性；会话归属在外层 `session_id`。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionClosedPayload {
    /// 关闭时会话的当前工作目录（[`SessionDirectory::cwd`](crate::session::SessionDirectory::cwd)）；
    /// 工作区只有标识、尚未按 ID 补全时为 `None`。
    pub cwd: Option<PathBuf>,
    /// 关闭原因。
    pub reason: SessionCloseReason,
    /// 父会话：`Some` 表示本会话由该会话派生（子代理、团队成员、继承型分叉），`None` 是普通主会话。
    ///
    /// 关闭时注册表条目即将移除，订阅方（子代理收尾、公共事件投影、诊断）据此在收尾路径上
    /// 仍能知道会话挂在谁下面，不必回读转录。
    pub parent_session_id: Option<SessionId>,
    /// 父子关系形态；旧转录没有记录（`None`）时调用方不得据此推断「非子代理」。
    pub parent_type: Option<ParentType>,
}

/// 会话删除完成（元数据与转录都已移除）后通过 `parallel` 发布 `session/next/deleted`。
///
/// 通知型事件：订阅方没有决策可返回，发布方在删除返回前等待全部订阅方执行完成。
/// 对外 SSE 事件名是 `session.next.deleted`。
/// `session-management/session/next/deleted` 的业务属性：只带父子关系事实，会话归属在外层 `session_id`。
///
/// 删除已生效，会话的转录与元数据都不在了；父会话与形态是发布方在删除前记下的最后一份事实，
/// 供订阅方清理挂在该会话下面的记录。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionDeletedPayload {
    /// 父会话：`Some` 表示本会话由该会话派生（子代理、团队成员、继承型分叉），`None` 是普通主会话。
    pub parent_session_id: Option<SessionId>,
    /// 父子关系形态；旧转录没有记录（`None`）时调用方不得据此推断「非子代理」。
    pub parent_type: Option<ParentType>,
}

/// `session-management/message/created` 的业务属性；会话归属在外层 `session_id`。
/// 会话插件在一条消息持久化成功并进入视图后发布。
///
/// `message` 是进入视图的那条消息，`message_id` 与 `uuid` 是它的标识；订阅方不必再回读会话。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MessageCreatedPayload {
    pub message_id: MessageId,
    pub uuid: String,
    pub message: Message,
}

pub type OnSessionCreated = fn(core_domain_events::EventEnvelope<SessionCreatedPayload>);
pub type OnSessionStateRestored =
    fn(core_domain_events::EventEnvelope<SessionStateRestoredPayload>);
pub type OnSessionRestored = fn(SessionRestoredPayload);
pub type OnSessionClosed = fn(core_domain_events::EventEnvelope<SessionClosedPayload>);
pub type OnMessageCreated = fn(core_domain_events::EventEnvelope<MessageCreatedPayload>);

/// 会话活动来源：工具执行或模型调用。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionActivityReason {
    /// 工具执行阶段。
    ToolExec,
    /// 模型 API 调用编排。
    ApiCall,
}

/// `session/activity-started` / `session/activity-stopped` 的载荷，经 `emit` 分发。
#[derive(Clone, Debug)]
pub struct SessionActivityPayload {
    pub session_id: SessionId,
    pub reason: SessionActivityReason,
}
