//! session 的数据结构与错误类型。

use crate::context::context_token_meter::{NormalizedTokenUsage, PermissionMode};
use crate::transcript::{OperationId, TranscriptError};
use crate::{SessionId, WorkspaceId};
use core_contracts::ToolCallId;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SessionResponse {
    pub info: SessionInfo,
    pub title: Option<String>,
    pub tag: Option<String>,
    pub metadata: Map<String, Value>,
    pub file_size: Option<u64>,
    pub message_count: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionScope {
    Project,
    All,
}

#[derive(Clone, Debug, Default)]
pub struct ListSessionsParams {
    pub directory: Option<PathBuf>,
    pub workspace_id: Option<WorkspaceId>,
    pub scope: Option<SessionScope>,
    pub path: Option<PathBuf>,
    pub roots: Option<bool>,
    pub start: Option<u64>,
    pub end: Option<u64>,
    pub search: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub include_worktrees: Option<bool>,
    pub exclude_current_session: Option<bool>,
    pub exclude_team: Option<bool>,
    pub include_archived: Option<bool>,
    /// 是否把子代理会话（主转录落在 `{父会话目录}/subagents/agent-{session_id}.jsonl`）一并列出。
    ///
    /// `None` / `Some(false)` 时只列主转录（行为与未加该字段时一致）；`Some(true)` 时子代理会话
    /// 按同一套过滤条件参与筛选，并与主会话合并排序、统一分页。是否属于子代理会话不由文件名
    /// 推断：只统计含 init 条目、且 init 记录的 `sessionId` 与文件一一对应的转录（派发层写入的
    /// 子代理侧链转录没有 init 条目，不算会话）。
    pub with_sub_session: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct SessionLogEntry {
    pub session_id: SessionId,
    pub transcript_path: PathBuf,
    pub cwd: Option<PathBuf>,
    pub title: Option<String>,
    pub first_prompt: Option<String>,
    pub updated_at: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CrossProjectResumeResult {
    SameProject,
    SameRepository,
    DifferentProject {
        directory: PathBuf,
        resume_command: String,
    },
    UnknownProject,
}

#[derive(Clone, Debug)]
pub struct ExportResponse {
    pub file_path: PathBuf,
    pub filename: String,
    pub message_count: usize,
    pub byte_size: u64,
}

#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageId(pub String);

/// 会话消息视图的修订，可用于乐观写入仲裁和精确读取。
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct MessageRevision {
    pub revision_id: String,
}

/// 以当前消息视图中的位置为准，包含首尾。首尾相同表示单条消息。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageRange {
    pub start: MessageId,
    pub end: MessageId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MessageAnchor {
    MessageId(MessageId),
    TranscriptUuid(String),
}

/// 会话分叉的内容形态。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ForkMode {
    /// 完整拷贝一份源会话的上下文数据：新转录自包含，不依赖源会话。
    #[default]
    Clone,
    /// 基于源会话的某个分支：新转录开头写一行指向源会话的基线指针，恢复时先读源会话基线再继续。
    Branch,
}

/// 会话的父子关系类型，持久化在转录 init 条目的 `parentType` 字段。
///
/// 它决定转录的落点形态，因此不能由 `parent_session_id` 是否存在反推：
/// `fork_session` 派生出来的主会话同样带父会话，但它是用户可见、可继续对话的主会话。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParentType {
    /// 无父的普通会话：`{project_dir}/{session_id}.jsonl`。
    #[default]
    Root,
    /// `fork_session` 派生、本身是主会话：`{project_dir}/{session_id}.jsonl`。
    ForkRoot,
    /// 子代理会话（派发层创建 / 继承型分叉 / 团队成员）：
    /// `{project_dir}/{parent_session_id}/subagents/agent-{session_id}.jsonl`。
    Parent,
}

/// `fork_session` 的可选项。
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ForkOptions {
    /// 内容形态，缺省 [`ForkMode::Clone`]。
    pub mode: ForkMode,
    /// 子代理标识：给出时新会话的转录以子代理形态落在**源会话目录**的
    /// `subagents/agent-{目标会话 ID}.jsonl`，不再另建自己的主文件；缺省时是 fork 出来的主会话，
    /// 落自己的主文件 `{project_dir}/{目标会话 ID}.jsonl`。
    ///
    /// 文件名始终用目标会话 ID，保证按会话 ID 能两级反查；`ParentType::Root` 对 fork 无意义，
    /// 实现方按 `ForkRoot` 处理。
    pub agent_id: Option<String>,
    /// 分叉目标消息锚点（uuid 优先）；`None` 时在最新消息处分叉。给出时只保留该消息及之前的上下文。
    pub at_anchor: Option<MessageAnchor>,
    /// 新会话的自定义标题，透传给 session-meta 登记；`None` 时不登记。
    pub custom_title: Option<String>,
    /// `true` 保留完整上下文（clone 复制源文件全部原始记录，含压缩前历史）；
    /// `false` 或 `None` 时只保留最后一个压缩边界之后的上下文。
    pub full: Option<bool>,
    /// `true` 时分叉出来的会话只存在于进程内存：实现方 SHALL NOT 创建转录文件、不写 init 条目，
    /// 会话关闭即消失、不可恢复、不可导出；`false` 或 `None` 时按原形态落盘。
    ///
    /// 不落盘的会话没有可共享的持久化基线，因此只复制模型可见的可达消息（压缩后的视图）：
    /// [`ForkOptions::full`] 对它无意义，[`ForkMode::Branch`] 会被拒绝。
    pub disable_persistence: bool,
}

/// 分叉结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForkOutcome {
    /// 新建的会话 ID（已登记，可立即使用）。
    pub session_id: SessionId,
    /// 实际使用的内容形态。
    pub mode: ForkMode,
    /// 新会话的转录文件路径；[`ForkOptions::disable_persistence`] 为真时不写转录，因此为 `None`。
    pub path: Option<PathBuf>,
    /// 源会话 ID（新会话的父会话）。
    pub parent_session_id: SessionId,
    /// 复制进新转录的记录条数；branch 形态为 0（读时回放源会话基线）。
    pub copied_records: u64,
}

/// 分叉失败。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForkError {
    /// 实现方不支持分叉（trait 的缺省实现返回它）。
    Unsupported,
    /// 源会话不存在。
    SessionNotFound,
    /// 锚点在源会话的当前视图里不存在。
    AnchorNotFound,
    /// 入参非法：空会话、子代理 ID 非法、目标会话已被占用等。
    InvalidInput(String),
    /// 落盘或登记失败。
    Persistence(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitTicket {
    pub operation_id: OperationId,
    pub target_revision: MessageRevision,
}

/// 会话消息，按类型区分；变体就是消息的 `type`。
///
/// 序列化以 `type` 判别（`system` / `user` / `assistant` / `tool` / `attachment` /
/// `extension` / `compact_boundary` / `revert_boundary`），供统一信封的载荷擦除与
/// 读侧还原使用；与转录条目的落盘形状互不约束。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    /// 系统消息。
    System(ConversationMessage),
    /// 用户输入。
    User(ConversationMessage),
    /// 模型回复。
    Assistant(ConversationMessage),
    /// 工具结果。
    Tool(ConversationMessage),
    /// 提供方注入的内容，`subtype` 标注提供方类型。
    Attachment(AttachmentMessage),
    /// 扩展提供的内容，`subtype` 标注提供方类型。
    Extension(ExtensionMessage),
    /// 压缩边界，标记历史中压缩发生的位置。
    CompactBoundary(BoundaryMessage),
    /// 回退边界，标记历史中回退发生的位置。
    RevertBoundary(BoundaryMessage),
}

/// 每条消息都有的信息。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MessageHead {
    pub id: MessageId,
    pub uuid: String,
    pub timestamp: String,
    /// 是否写入转录，默认 `true`。
    ///
    /// 为 `false` 时消息只存在于当前进程的消息视图里，不落盘，重启后不再出现。编辑类写入
    /// （替换、插入、删除、回退）的锚点会跳过这些消息，指向它们之前最近一条已持久化的消息。
    pub is_persist: bool,
    /// 是否让上层感知，默认 `false`。
    ///
    /// 为 `true` 时不发布 `message/created` 与 `message/removed` 事件，消息本身仍按
    /// `is_persist` 落盘、仍在消息视图里可见。
    pub is_mute: bool,
    /// 消息的扩展元数据。落盘时平铺到转录条目顶层，读取时把不认识的顶层字段收回这里。
    pub meta: BTreeMap<String, Value>,
}

/// system、user、assistant、tool 消息的内容。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConversationMessage {
    pub head: MessageHead,
    /// 来源的细分，例如 `command`、`hook_result`；普通输入和回复没有。
    pub subtype: Option<String>,
    pub content: Vec<MessageBlock>,
    pub model_response_id: Option<String>,
    pub usage: Option<NormalizedTokenUsage>,
    pub synthesized: bool,
    pub is_api_error: bool,
    pub stop_reason: Option<String>,
}

/// attachment 和 extension 消息在界面上显示的片段类型；定义在转录里，条目落盘时要带上它。
pub use crate::transcript::PartKind;

/// attachment 和 extension 消息的内容：`subtype` 标注提供方类型，`content` 是提供方给出的元数据。
/// `content` 为字符串时表示纯文本。
///
/// 界面上的片段由 `part_kind` 和 `content` 按固定规则得到，不需要提供方再注册：`content` 是
/// 对象时，它的字段就是片段的字段；`content` 是字符串且 `part_kind` 为 `Text` 或 `Reasoning`
/// 时，片段的文本就是这段字符串。`part_kind` 为 `None` 的消息不出现在界面上。
///
/// 提供方收集附件时产出的就是这种消息，收集到的附件原样写入会话。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttachmentMessage {
    pub head: MessageHead,
    pub subtype: String,
    pub content: Value,
    /// 在界面上显示为哪种片段；`None` 表示不出现在界面上。
    pub part_kind: Option<PartKind>,
}

/// 扩展消息的内容：与附件消息的结构相同。
pub type ExtensionMessage = AttachmentMessage;

/// 压缩边界和回退边界，只标记历史中的位置。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BoundaryMessage {
    pub head: MessageHead,
}

/// 消息里的内容块。序列化以 `part_type` 判别，取值分别为 `text`、`thinking`、`tool_use`、
/// `tool_result`、`image`、`document`；无法识别的 `part_type` 或字段不全时反序列化失败。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "part_type", rename_all = "snake_case")]
pub enum MessageBlock {
    Text {
        text: String,
    },
    Thinking {
        thinking: String,
    },
    ToolUse {
        id: ToolCallId,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: ToolCallId,
        content: Value,
        #[serde(default)]
        is_error: bool,
    },
    Image {
        value: Value,
    },
    Document {
        value: Value,
    },
}

#[derive(Clone, Debug)]
pub struct MessageView {
    pub revision: MessageRevision,
    pub messages: Vec<Message>,
}

/// 会话的工作目录：可选的工作区标识与当前工作目录。
///
/// `id` 与 `cwd` 至少应有一个存在，由实现方校验；两者都存在时以 `id` 指向的工作区表记录为准。
/// 工作区表尚未落地，`id` 存在而 `cwd` 缺失时的补全统一标记 `TODO(workspace-table)`。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionDirectory {
    /// 工作区标识（工作区表主键）；存在时按表内记录补全 `cwd`。
    pub id: Option<WorkspaceId>,
    /// 当前工作目录（可读写的项目目录）。它是会话的可变属性：`change_cwd`（`cd`）与
    /// `change_current_cwd`（worktree 等临时工作目录切换）改这里；创建会话时的工作目录见
    /// [`SessionContext::original_cwd`]，数据所在的项目目录见 [`SessionContext::session_project_dir`]。
    pub cwd: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct SessionContext {
    pub session_id: SessionId,
    /// 会话的工作目录：其中的 `cwd` 是当前工作目录，读写经 `get_cwd` / `change_cwd` / `get_workspace`。
    pub workspace: SessionDirectory,
    /// 创建会话时的工作目录，不可变（经 `get_create_cwd` 读取）：新建的会话取创建时的主工作
    /// 目录；恢复的会话取转录 init 条目记录的目录（打开会话时读到）。它不随 `change_cwd`
    /// （`cd`）与 `change_current_cwd`（worktree 等临时切换）改变，worktree 退出时据此恢复。工作区
    /// 只有 `id` 时为空路径（`TODO(workspace-table)`：按表补全）。
    pub original_cwd: PathBuf,
    /// 会话数据所在的项目目录（`{data-dir}/projects/<sanitize(工作目录)>`），会话数据目录是它的
    /// `<session_id>` 子目录（见 `get_session_data_dir`），转录与它同级。创建/恢复时由当时的工作
    /// 目录推导；`cd` 在转录迁移成功后经 `change_cwd` 把它与当前工作目录一起更新。worktree 等临时
    /// 切换只经 `change_current_cwd` 改当前工作目录、不动这里，会话数据因此不随 worktree 分裂。
    /// 工作区只有 `id` 时为空路径（`TODO(workspace-table)`：按表补全）。
    pub session_project_dir: PathBuf,
    /// 会话的真实工作目录：新建时取创建目录；恢复时取打开时的工作目录覆写、最后一次 `cd` 的
    /// 目录（转录 `MetadataChanged` 事实）或转录 init 记录的目录。运行期只有 `change_cwd`
    /// （`cd`）改它；worktree 等临时切换只经 `change_current_cwd` 改 [`SessionDirectory::cwd`]，
    /// 不动这里，因此 worktree 进出后仍能读到会话真实所属的目录；经 [`SessionApi::get_session_cwd`]
    /// 读取。事件作用域按它绑定，作用域归属不随 worktree 漂移。工作区只有 `id` 时为空路径
    /// （`TODO(workspace-table)`：按表补全）。
    pub session_cwd: PathBuf,
    pub parent_session_id: Option<SessionId>,
}

#[derive(Clone, Debug, Default)]
pub struct CreateSessionParams {
    pub session_id: Option<SessionId>,
    pub cwd: Option<PathBuf>,
    pub workspace_id: Option<WorkspaceId>,
    pub parent_session_id: Option<SessionId>,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub permission: Option<Value>,
    pub permission_mode: Option<PermissionMode>,
    pub set_current_as_parent: bool,
    pub dispose_session_id: Option<SessionId>,
    pub disable_persistence: bool,
    /// 创建会话的请求参数，原样进入 `session/created` 事件；会话插件不解释它们。
    pub params: std::collections::BTreeMap<String, Value>,
}

#[derive(Clone, Debug)]
pub struct SessionHandle {
    pub context: SessionContext,
    pub generation: u64,
}

#[derive(Clone, Debug)]
pub struct CloseReport {
    pub hooks_elapsed: Option<Duration>,
    pub mcp_disconnect_failures: Vec<String>,
    pub skipped_resources: Vec<String>,
    pub disposed: bool,
}

#[derive(Clone, Debug)]
pub struct SessionInfo {
    pub id: SessionId,
    pub directory: PathBuf,
    pub project_id: String,
    pub version: Option<String>,
    pub time: SessionTime,
    pub parent_id: Option<SessionId>,
    /// 父子关系类型：`Some(Parent)` 即子代理会话；`Some(ForkRoot)` 是 `fork_session` 派生出来的
    /// 普通主会话。`None` 表示没有记录（旧数据、没有 init 条目），调用方不得据此推断「非子代理」。
    ///
    /// 它与 [`Self::parent_id`] 是两条独立事实：`fork_root` 同样有父会话，因此「有父会话」不等于
    /// 「是子代理会话」。
    pub parent_type: Option<ParentType>,
}

#[derive(Clone, Debug, Default)]
pub struct SessionTime {
    pub created: Option<u64>,
    pub updated: Option<u64>,
    /// 归档会话的转录文件修改时间。
    pub archived: Option<String>,
}

#[derive(Clone, Debug)]
pub enum SessionError {
    InvalidInput(String),
    /// 会话已存在（重复创建）。
    AlreadyExists,
    NotFound,
    StaleRevision {
        expected: MessageRevision,
        actual: MessageRevision,
    },
    PersistenceDisabled,
    PersistenceFenced,
    FileAlreadyExists(PathBuf),
    Transcript(TranscriptError),
    CloseIncomplete(CloseReport),
    Internal(String),
}

/// 适用于消息写入的公共失败原因。
#[derive(Clone, Debug)]
pub enum MessageWriteError {
    SessionNotFound,
    StaleRevision {
        expected: MessageRevision,
        actual: MessageRevision,
    },
    PersistenceDisabled,
    PersistenceFenced,
    Transcript(TranscriptError),
    Internal(String),
}

#[derive(Clone, Debug)]
pub enum AppendMessageError {
    InvalidMessage(String),
    Write(MessageWriteError),
}

#[derive(Clone, Debug)]
pub enum ReplaceMessageError {
    InvalidRange(MessageRange),
    InvalidMessage(String),
    Write(MessageWriteError),
}

#[derive(Clone, Debug)]
pub enum InsertMessageError {
    AnchorNotFound(MessageId),
    InvalidMessage(String),
    Write(MessageWriteError),
}

#[derive(Clone, Debug)]
pub enum DeleteMessageError {
    InvalidRange(MessageRange),
    Write(MessageWriteError),
}

#[derive(Clone, Debug)]
pub enum RewindMessageError {
    AnchorNotFound(MessageId),
    Write(MessageWriteError),
}

#[derive(Clone, Debug)]
pub struct ResetMessagesError(pub MessageWriteError);
