//! transcript 的数据结构与错误类型。

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::SessionId;
use crate::session::{MessageBlock, MessageId, ParentType};

/// 每会话单调递增的修订序。
pub type Revision = u64;

/// 会话内追加操作的幂等键。
pub type OperationId = String;

pub type AgentId = String;
pub type Uuid = String;

/// 完整条目的 JSON 表示。系统边界通过 `type` 和 `subtype` 二级判别。
pub type EntryValue = Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryBase {
    #[serde(default)]
    pub session_id: String,
}

/// 链式条目共用的会话戳和链信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChainEntryBase {
    #[serde(flatten)]
    pub base: EntryBase,
    #[serde(default)]
    pub uuid: Uuid,
    #[serde(default)]
    pub parent_uuid: Option<Uuid>,
    #[serde(default)]
    pub logical_parent_uuid: Option<Uuid>,
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub is_sidechain: bool,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub user_type: String,
    #[serde(default)]
    pub version: String,
}

/// 转录的逻辑条目类型，含迁移时读取的存量元数据和历史进度条目。
#[derive(Debug, Clone)]
pub enum Entry {
    TranscriptMessage(Box<TranscriptMessage>),
    Summary(SummaryMessage),
    CustomTitle(CustomTitleMessage),
    AiTitle(AiTitleMessage),
    LastPrompt(LastPromptMessage),
    FirstPrompt(FirstPromptMessage),
    TaskSummary(TaskSummaryMessage),
    Tag(TagMessage),
    AgentName(AgentNameMessage),
    AgentColor(AgentColorMessage),
    AgentSetting(AgentSettingMessage),
    PrLink(PrLinkMessage),
    FileHistorySnapshot(FileHistorySnapshotMessage),
    AttributionSnapshot(AttributionSnapshotMessage),
    QueueOperation(QueueOperationMessage),
    InferenceMetrics(InferenceMetricsEntry),
    Mode(ModeEntry),
    WorktreeState(WorktreeStateEntry),
    ContentReplacement(ContentReplacementEntry),
    ThreadGoal(ThreadGoalEntry),
    PendingGoalReplacement(PendingGoalReplacementEntry),
    RevertBoundary(RevertBoundaryEntry),
    CompactBoundary(CompactBoundaryEntry),
    MetadataChanged(MetadataChangedEntry),
    SessionMetadata(SessionMetadataEntry),
    SessionTokensAccumulated(SessionTokensAccumulatedEntry),
    LegacyProgress(LegacyProgressEntry),
    SessionInit(SessionInitEntry),
}

/// 调用方提交的条目。转录层为链式条目分配缺省 UUID 并建立父子关系。
/// 当前元数据写入由 session-meta 承接，迁移条目保留各自的类型。
#[derive(Debug, Clone)]
pub enum EntryInput {
    TranscriptMessage(Box<TranscriptMessageInput>),
    Summary(SummaryMessage),
    CustomTitle(CustomTitleMessage),
    AiTitle(AiTitleMessage),
    LastPrompt(LastPromptMessage),
    FirstPrompt(FirstPromptMessage),
    TaskSummary(TaskSummaryMessage),
    Tag(TagMessage),
    AgentName(AgentNameMessage),
    AgentColor(AgentColorMessage),
    AgentSetting(AgentSettingMessage),
    PrLink(PrLinkMessage),
    FileHistorySnapshot(FileHistorySnapshotMessage),
    AttributionSnapshot(AttributionSnapshotMessage),
    QueueOperation(QueueOperationMessage),
    InferenceMetrics(InferenceMetricsEntry),
    Mode(ModeEntry),
    WorktreeState(WorktreeStateEntry),
    ContentReplacement(ContentReplacementEntry),
    ThreadGoal(ThreadGoalEntry),
    PendingGoalReplacement(PendingGoalReplacementEntry),
    RevertBoundary(RevertBoundaryInput),
    CompactBoundary(ChainEntryInput),
    MetadataChanged(MetadataChangedEntry),
    SessionMetadata(SessionMetadataEntry),
    SessionTokensAccumulated(SessionTokensAccumulatedEntry),
    LegacyProgress(LegacyProgressEntry),
    SessionInit(SessionInitEntryInput),
}

/// 调用方可提供 UUID 和写入戳。父级关系由转录层生成。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChainEntryInput {
    pub uuid: Option<Uuid>,
    pub timestamp: String,
    pub is_sidechain: bool,
    pub cwd: String,
    pub user_type: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize)]
pub enum RevertAnchor {
    MessageId(MessageId),
    Uuid(Uuid),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RevertBoundaryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    /// 无锚点时从该边界开启新链。
    pub anchor: Option<RevertAnchor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryType {
    TranscriptMessage,
    Summary,
    CustomTitle,
    AiTitle,
    LastPrompt,
    FirstPrompt,
    TaskSummary,
    Tag,
    AgentName,
    AgentColor,
    AgentSetting,
    PrLink,
    FileHistorySnapshot,
    AttributionSnapshot,
    QueueOperation,
    InferenceMetrics,
    Mode,
    WorktreeState,
    ContentReplacement,
    ThreadGoal,
    PendingGoalReplacement,
    SessionMetadata,
    SessionTokensAccumulated,
    RevertBoundary,
    CompactBoundary,
    /// 操作条目：对消息视图的一次编辑。
    Operation,
    MetadataChanged,
    LegacyProgress,
    SessionInit,
}

/// 消息条目顶层的 `type`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    System,
    User,
    Assistant,
    Attachment,
    Extension,
    /// 对消息视图的一次编辑。
    Operation,
}

/// 转录里的内容块：判别字段是 `type`，与模型的消息协议一致。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MessagePart {
    Text {
        text: String,
    },
    Thinking {
        thinking: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: Value,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_error: bool,
    },
    Image {
        value: Value,
    },
    Document {
        value: Value,
    },
}

/// 用户消息内容：只有一个文本块时写成字符串，其余写成内容块数组。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserContent {
    Text(String),
    Parts(Vec<MessagePart>),
}

/// `type=user` 条目的 `message`：消息协议的用户消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMessage {
    #[serde(default)]
    pub id: MessageId,
    #[serde(default)]
    pub role: String,
    pub content: UserContent,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthesized: bool,
    /// 其余扩展属性：键值对，缺省不写。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, Value>>,
}

/// `type=assistant` 条目的 `message`：消息协议的助手消息，带模型响应的元数据与产出模型。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantMessage {
    #[serde(default)]
    pub id: MessageId,
    /// 固定为 `message`，与消息协议一致。
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub role: String,
    pub content: Vec<MessagePart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<UsagePayload>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_api_error: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_response_id: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthesized: bool,
}

/// `type=system` 条目的 `message`：消息标识与内容块。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMessage {
    #[serde(default)]
    pub id: MessageId,
    pub content: Vec<MessagePart>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synthesized: bool,
}

/// 转录里一次模型响应的 token 用量；字段名与模型协议一致（蛇形）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsagePayload {
    pub input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub output_tokens: u64,
}

/// 消息条目上与来源有关的可选字段，序列化时平铺在条目顶层。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageFlags {
    pub is_meta: Option<bool>,
    pub is_auto_wake_up: Option<bool>,
    pub is_compact_summary: Option<bool>,
    pub tool_use_result: Option<Value>,
    pub is_visible_in_transcript_only: Option<bool>,
    pub entrypoint: Option<String>,
    pub team_name: Option<String>,
    pub agent_name: Option<String>,
    pub prompt_id: Option<String>,
    pub git_branch: Option<String>,
    pub slug: Option<String>,
    pub agent_id: Option<AgentId>,
}

/// 会话消息条目，按顶层 `type` 区分；压缩边界、回退边界和 init 记录是独立条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TranscriptMessage {
    System(SystemEntry),
    User(UserEntry),
    Assistant(AssistantEntry),
    Attachment(ProviderEntry),
    Extension(ProviderEntry),
    /// 操作条目：对消息视图的一次编辑。
    Operation(OperationEntry),
}

/// 操作条目的种类，写在条目顶层 `subtype`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    /// 在锚点消息之前插入新消息。
    Insert,
    /// 删除闭区间。
    Delete,
    /// 替换闭区间。
    Replace,
    /// 回退到锚点消息之前。
    Rewind,
    /// 压缩：替换闭区间，携带压缩边界与摘要。
    Compact,
}

/// `type="operation"` 的条目：对消息视图的一次编辑。
///
/// 顶层 `subtype` 是操作种类；`from`/`to` 是持久化区间的起止消息 uuid，`anchor` 是持久化锚点
/// 消息的 uuid，`with` 是替换或插入的新消息。区间内没有持久化消息、也没有持久化新消息时
/// 不写该条目：等价于这次操作的 `is_persist` 为 `false`。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    /// 操作种类。
    pub subtype: OperationKind,
    /// 区间起点消息的 uuid。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Uuid>,
    /// 区间终点消息的 uuid。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Uuid>,
    /// 锚点消息的 uuid：`insert` 插到它之前，`rewind` 保留它之前。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Uuid>,
    /// 替换或插入的新消息。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<EntryValue>,
}

/// `type=user` 条目：链信息、扩展元数据、消息协议的用户消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    #[serde(flatten)]
    pub flags: MessageFlags,
    /// 扩展元数据：平铺在条目顶层。
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: UserMessage,
    /// 真实用户提示：由产生方设置，外部据此决定展示；缺省不写。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_user_prompt: bool,
}

/// `type=assistant` 条目：链信息与消息协议的助手消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    pub message: AssistantMessage,
}

/// system 消息条目；`message` 为空表示只靠 `subtype` 区分的记录（v2 操作记录）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    #[serde(flatten)]
    pub flags: MessageFlags,
    /// 扩展元数据：平铺在条目顶层。
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: Option<SystemMessage>,
}

/// attachment 和 extension 消息在界面上显示为哪种片段，与消息接口返回的 `Part` 类型一一对应。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartKind {
    Text,
    Subtask,
    Reasoning,
    File,
    Tool,
    StepStart,
    StepFinish,
    Snapshot,
    Patch,
    Agent,
    Retry,
    Compaction,
}

/// attachment 和 extension 消息条目：载荷收在内层 `message` 里。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    /// 扩展元数据：平铺在条目顶层（例如 `isMute`）。
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: ProviderMessage,
}

/// attachment 和 extension 的内层消息：`type` 是提供方子类型。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMessage {
    /// 提供方类型。
    #[serde(rename = "type", default)]
    pub provider_type: String,
    /// 提供方给出的元数据。
    pub content: Value,
    /// 在界面上显示的片段类型；不出现在界面上时省略。
    #[serde(rename = "partKind", default, skip_serializing_if = "Option::is_none")]
    pub part_kind: Option<PartKind>,
    /// 消息标识；缺省不写。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<Uuid>,
}

/// 调用方提供的消息条目，按顶层 `type` 区分；链信息和扩展元数据平铺在条目顶层。
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TranscriptMessageInput {
    System(SystemEntryInput),
    User(UserEntryInput),
    Assistant(AssistantEntryInput),
    Attachment(ProviderEntryInput),
    Extension(ProviderEntryInput),
    /// 操作条目：对消息视图的一次编辑。
    Operation(OperationEntryInput),
}

/// 调用方提供的操作条目；链信息和操作载荷平铺在条目顶层。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    /// 操作种类，写在条目顶层 `subtype`。
    pub subtype: OperationKind,
    /// 区间起点消息的 uuid。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Uuid>,
    /// 区间终点消息的 uuid。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Uuid>,
    /// 锚点消息的 uuid：`insert` 插到它之前，`rewind` 保留它之前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Uuid>,
    /// 替换或插入的新消息。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<EntryValue>,
}

/// 调用方提供的 `type=user` 条目。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    #[serde(flatten)]
    pub flags: MessageFlags,
    /// 扩展元数据：序列化时平铺到条目顶层，不写成嵌套对象；不得包含 `type`。
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: UserMessage,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_user_prompt: bool,
}

/// 调用方提供的 `type=assistant` 条目。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    pub message: AssistantMessage,
}

/// 调用方提供的 system 消息条目；`message` 为空表示只靠 `subtype` 区分的记录。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    #[serde(flatten)]
    pub flags: MessageFlags,
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: Option<SystemMessage>,
}

/// 调用方提供的 attachment 和 extension 消息条目。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    #[serde(flatten)]
    pub meta: BTreeMap<String, Value>,
    pub message: ProviderMessage,
}
/// `type="system"` 且 `subtype="init"` 的条目：会话创建时的身份信息，不进入会话视图。
/// 工作目录和应用版本取自链信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInitEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
    /// 权限模式的名称；缺失时为 `None`。
    pub permission_mode: Option<String>,
    pub workspace_id: Option<String>,
    pub parent_session_id: Option<String>,
    /// 父子关系类型；旧数据缺 `parentType` 时为 `None`（按「未记录」处理）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_type: Option<ParentType>,
}

/// 调用方提供的 init 条目。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInitEntryInput {
    #[serde(flatten)]
    pub chain: ChainEntryInput,
    /// 权限模式的名称；缺失时为 `None`。
    pub permission_mode: Option<String>,
    pub workspace_id: Option<String>,
    pub parent_session_id: Option<String>,
    /// 父子关系类型；调用方没有记录时为 `None`。
    pub parent_type: Option<ParentType>,
}

/// `type="system"` 且 `subtype="revert_boundary"` 的条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevertBoundaryEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
}

/// `type="system"` 且 `subtype="compact_boundary"` 的条目。
/// `parent_uuid` 恒为空，`logical_parent_uuid` 指向压缩前的链尾。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactBoundaryEntry {
    #[serde(flatten)]
    pub chain: ChainEntryBase,
}

/// 元数据事件的来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetadataEventSource {
    /// 运行期写入。
    Set,
    /// 删除该键（墓碑）。
    Delete,
    /// 旧格式元数据条目的迁移投影。
    LegacyImport,
}

/// `type="system"` 且 `subtype="metadata_changed"` 的条目：`session-meta` 的元数据事实。
///
/// 事实只追加不覆盖：同一 `(plugin_name, name)` 的最新事件决定当前值，`value` 为 `None`
/// 表示删除该键。事件本身的 `transcript_revision` 就是它在转录中的修订（读取时由
/// `EntryRecord::revision` 给出），`metadata_projection_revision` 是该事件生效后的投影辅助序号。
///
/// 辅助序号由写入方在落盘前按当时的投影水位估算，并发下允许重复或跳跃，不承担排序职责：
/// 事实先后一律以事件所在的 `transcript_revision` 为准。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataChangedEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    /// 写入方插件名。
    pub plugin_name: String,
    /// 字段名。
    pub name: String,
    /// 新值；`None` 表示删除该键。
    pub value: Option<Value>,
    /// 本次事实是否为删除；与 `value: Some(Value::Null)`（写入显式 null）区分。
    #[serde(default)]
    pub deleted: bool,
    /// 变更来源。
    pub source: MetadataEventSource,
    /// 该事件生效后的元数据投影辅助序号（从 1 起算，并发下可能重复）。
    ///
    /// 仅供诊断与乐观校验；事实先后与排序请用事件所在的 transcript 修订。
    pub metadata_projection_revision: u64,
    /// 写入方声明的预期元数据投影辅助序号；`None` 表示不做并发检查（best-effort）。
    pub expected_metadata_projection_revision: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppendReceipt {
    /// 与修订序相同。
    pub entry_seq: u64,
    pub revision: Revision,
    /// 采用 `{session_id}:{revision}` 格式。
    pub receipt_id: String,
    /// 追加时采用的 UUID。调用方未传入时由契约层生成。
    pub uuid: Uuid,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum TranscriptError {
    StaleRevision {
        expected: Revision,
        actual: Revision,
    },
    DeleteFenced {
        session_id: String,
    },
    BackendUnavailable {
        session_id: String,
    },
    IoError {
        session_id: String,
        reason: String,
    },
    BackendError {
        session_id: String,
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryRecord {
    pub revision: Revision,
    pub entry: EntryValue,
    pub operation_id: Option<OperationId>,
    /// 该条目落盘的写入时刻（epoch 毫秒）；`0` 表示后端没有记录。
    ///
    /// 会话恢复用首条条目的这个时刻作为「原始创建时间」，因此实现应按条目真实的写入时刻
    /// 返回，而不是读取时的当前时间。
    pub created_at: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ReadRange {
    pub from: Revision,
    /// 含上界。`None` 表示读到当前修订。
    pub to: Option<Revision>,
    pub limit: Option<u32>,
}

/// 同时匹配所有键值条件。
#[derive(Debug, Clone)]
pub struct KvFilter {
    pub key_values: Vec<(String, Value)>,
}

#[derive(Debug, Clone, Default)]
pub struct ReadOptions {
    /// 为 `true` 时丢弃文件历史快照条目（`EntryType::FileHistorySnapshot`）。
    pub skip_file_history_snapshots: bool,
}

/// 会话主转录或子代理转录。
///
/// 三个变体的区别只在定位方式：`Session` 按会话 ID 定位（实现方可回落到目录扫描），
/// `SubSession` 只按给定父会话推导一个确定的路径，`Agent` 定位父会话派生的子代理转录（侧链）。
#[derive(Debug, Clone)]
pub enum TranscriptTarget {
    Session(SessionId),
    /// 已知父会话的子代理会话：`{父会话所在项目目录}/{parent_session_id}/subagents/agent-{session_id}.jsonl`。
    ///
    /// 与 [`Self::Session`] 的区别是**不回落到全项目目录扫描**：定位不到该文件时实现方返回
    /// `BackendUnavailable`，调用方据此判定「这条会话不属于该父会话」。父会话自身也可以是子代理
    /// 会话（嵌套派发），因此项目目录要沿父会话的落点两级回退取，而不是直接取父目录的上一级。
    SubSession {
        session_id: SessionId,
        parent_session_id: SessionId,
    },
    Agent {
        session_id: SessionId,
        agent_id: AgentId,
        explicit_path: Option<PathBuf>,
    },
}

/// 决定从区间哪一端截取有限数量的记录。结果按修订升序。
#[derive(Debug, Clone, Copy, Default)]
pub enum ReadDirection {
    #[default]
    Forward,
    Backward,
}

#[derive(Debug, Clone, Default)]
pub struct ReadParams {
    pub select: Option<Vec<EntryType>>,
    pub key_values: Option<KvFilter>,
    pub range: ReadRange,
    pub limit: Option<u32>,
    pub direction: ReadDirection,
    pub opts: ReadOptions,
}

/// 从转录文件得出的摘要。时间戳单位为 epoch 毫秒。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSummary {
    pub session_id: SessionId,
    pub file_size: u64,
    pub message_count: u64,
    pub first_prompt: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
}

/// 子代理会话的转录摘要：`summary` 所在的文件挂在 `parent_session_id` 的会话目录下
/// （`{父会话目录}/subagents/agent-{session_id}.jsonl`），不是主转录。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubSessionSummary {
    /// 父会话 ID：取自转录 init 条目，init 缺失时取所属会话目录名。
    pub parent_session_id: SessionId,
    /// 子代理会话自己的摘要。
    pub summary: TranscriptSummary,
}

/// 主后端提供的会话存储环境：供兼容插槽翻译时定位新会话数据的落点与根目录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptStoreEnvironment {
    /// Core 配置根目录（JSONL 为 `config_home`）。
    pub config_home: PathBuf,
    /// 会话数据根目录（JSONL 为 `{config_home}/projects`，会话数据目录位于其下）。
    pub session_data_dir: PathBuf,
}

/// 兼容插槽翻译时传入的运行环境信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptTranslateEnvironment {
    /// Core 配置根目录。
    pub config_home: PathBuf,
    /// Core 写入端版本。
    pub app_version: String,
    /// 运行平台（`std::env::consts::OS`）。
    pub platform: String,
    /// Core 进程当前工作目录；取不到时为 `None`。
    pub process_cwd: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum StoreError {
    ContractViolation { reason: String },
    AlreadyRegistered { backend_kind: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteReport {
    pub session_id: String,
    pub unflushed_count: u32,
    /// 转录文件是否已移除。`None` 表示尚未确认：`await_deletion` 为 `false` 时后台仍在排空写队列或 unlink，不得视为已移除；
    /// `Some(true)` 已确认移除，`Some(false)` 已确认未移除（会话不存在或删除失败）。
    pub file_removed: Option<bool>,
    /// 是否等待删除完成，由 `delete_transcript` 的 `await_deletion` 指定。
    pub awaited: bool,
}

/// 压缩摘要条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryMessage {
    pub leaf_uuid: Uuid,
    pub summary: String,
}

/// 用户自定义标题条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomTitleMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub custom_title: String,
}

/// AI 生成标题条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTitleMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub ai_title: String,
}

/// 最近用户提示条目（截断 200 字符）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastPromptMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub last_prompt: String,
}

/// 首个有意义用户提示条目（只写一次）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirstPromptMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub first_prompt: String,
}

/// codeagent ps 滚动快照条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSummaryMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub summary: String,
    pub timestamp: String,
}

/// 标签条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub tag: String,
}

/// 代理名称条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentNameMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub agent_name: String,
}

/// 代理颜色条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentColorMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub agent_color: String,
}

/// 代理设置条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSettingMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub agent_setting: String,
}

/// PR 链接条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrLinkMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub pr_number: u32,
    pub pr_url: String,
    pub pr_repository: String,
    pub timestamp: String,
}

/// 文件历史快照条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHistorySnapshotMessage {
    pub message_id: Uuid,
    pub snapshot: FileHistorySnapshot,
    pub is_snapshot_update: bool,
}

/// 文件归因快照条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributionSnapshotMessage {
    pub message_id: Uuid,
    pub surface: String,
    pub file_states: HashMap<String, FileAttributionState>,
    pub prompt_count: Option<u32>,
    pub prompt_count_at_last_commit: Option<u32>,
    pub permission_prompt_count: Option<u32>,
    pub permission_prompt_count_at_last_commit: Option<u32>,
    pub escape_count: Option<u32>,
    pub escape_count_at_last_commit: Option<u32>,
}

/// 排队命令操作条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueOperationMessage {
    #[serde(flatten)]
    pub base: EntryBase,
    pub operation: QueueOperation,
    pub timestamp: String,
    pub content: Option<String>,
}

/// 排队操作类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QueueOperation {
    Enqueue,
    Dequeue,
    Peek,
}

/// 推理指标条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InferenceMetricsEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub timestamp: String,
    pub ttft_ms: u64,
    pub inference_duration_ms: u64,
    pub model: String,
    pub message_id: String,
    pub request_seq: u32,
    pub usage: Option<InferenceUsage>,
    pub stop_reason: Option<String>,
    pub retry_count: Option<u32>,
}

/// 推理用量
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InferenceUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_input_tokens: Option<u64>,
    pub cache_creation_input_tokens: Option<u64>,
}

/// 模式条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModeEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub mode: SessionMode,
}

/// 会话模式
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionMode {
    Coordinator,
    Normal,
}

/// worktree 状态条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeStateEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub worktree_session: Option<PersistedWorktreeSession>,
}

/// 持久化 worktree 会话状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWorktreeSession {
    pub original_cwd: String,
    pub worktree_path: String,
    pub worktree_name: String,
    pub worktree_branch: Option<String>,
    pub original_branch: Option<String>,
    pub original_head_commit: Option<String>,
    pub session_id: String,
    pub tmux_session_name: Option<String>,
    pub hook_based: Option<bool>,
}

/// 内容替换条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentReplacementEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub agent_id: Option<AgentId>,
    pub replacements: Vec<ContentReplacementRecord>,
}

/// 内容替换记录
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentReplacementRecord {
    pub kind: String,
    pub tool_use_id: String,
    pub replacement: String,
}

/// 线程目标条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadGoalEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub thread_goal: Option<ThreadGoal>,
}

/// 待处理目标替换条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingGoalReplacementEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub pending_goal_replacement: Option<PendingGoalReplacement>,
}

/// 会话元数据条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMetadataEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub metadata: serde_json::Value,
}

/// 累计 token 条目（revert 追加的 token 补偿）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTokensAccumulatedEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub accumulated_tokens: u64,
}

/// 历史遗留 progress 条目（PR #24099 前，解析需容忍）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyProgressEntry {
    #[serde(flatten)]
    pub base: EntryBase,
    pub progress: serde_json::Value,
}

/// 文件历史快照
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHistorySnapshot {
    pub message_id: Uuid,
    pub tracked_file_backups: HashMap<String, serde_json::Value>,
    /// 文件路径 → 最近读取时间（毫秒）；旧快照缺省为空。
    #[serde(default)]
    pub read_history: HashMap<String, u64>,
    pub timestamp: String,
    pub checkpoint_id: Option<Uuid>,
    pub checkpoint_reason: Option<String>,
    pub checkpoint_label: Option<String>,
    pub checkpoint_step_id: Option<String>,
    pub conversation_cut_message_id: Option<Uuid>,
    pub step_index: Option<u32>,
}

/// 文件归因状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileAttributionState {
    pub content_hash: String,
    pub codeagent_contribution: f64,
    pub mtime: u64,
}

/// 线程目标
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadGoal {
    pub thread_id: String,
    pub goal_id: String,
    pub objective: String,
    pub status: ThreadGoalStatus,
    pub token_budget: Option<u64>,
    pub checkpoint_policy: Option<GoalCheckpointPolicy>,
    pub tokens_used: u64,
    pub time_used_seconds: u64,
    pub turns_evaluated: u32,
    pub consecutive_completion_rejections: Option<u32>,
    pub consecutive_evaluation_failures: Option<u32>,
    pub latest_evaluation: Option<GoalLatestEvaluation>,
    pub created_at: u64,
    pub updated_at: u64,
    /// 目标的版本号：每次写入加一，用于并发控制；旧数据没有这个字段时按 0 读取。
    #[serde(default)]
    pub revision: u64,
}

/// 线程目标状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThreadGoalStatus {
    Active,
    Paused,
    BudgetLimited,
    Complete,
}

/// 目标检查点策略
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCheckpointPolicy {
    pub stage_boundary_pause: bool,
    pub source: String,
}

/// 待处理目标替换
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingGoalReplacement {
    pub existing_goal_id: String,
    pub objective: String,
    pub token_budget: Option<u64>,
    pub checkpoint_policy: Option<GoalCheckpointPolicy>,
}

/// 目标最新评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalLatestEvaluation {
    pub result: String,
    pub reason: String,
    pub evaluated_at: u64,
}

/// fork 目标文件的内容形态。
#[derive(Clone, Debug)]
pub enum TranscriptForkContent {
    /// 把源会话的内容复制进目标文件，目标文件自包含、不依赖源会话。
    Clone {
        /// `true`：复制源文件全部原始记录（含 op 与元数据，保留回退死分支）；
        /// `false`：从最后一个压缩边界开始复制——边界的边界消息与摘要作为头部内容条目落盘，
        /// 边界之后的记录（含 op 与元数据）原样保留，压缩前的历史不进入拷贝。没有压缩边界时
        /// 等同于 `true` 的内容范围。
        full: bool,
        /// 只保留修订号不大于该值的记录（`None` 表示保留到末尾），用于在锚点处分叉。
        cut: Option<Revision>,
    },
    /// 不复制记录：目标文件头部写一行指向源会话的基线指针，读取时先回放源会话基线。
    Branch {
        /// 源会话的基线边界：只取修订号小于该值的源记录（缺省为源会话当前修订）。
        cut: Revision,
    },
}

/// fork 目标文件的落盘位置。
#[derive(Clone, Debug)]
pub enum TranscriptForkLocation {
    /// 目标会话自己的主转录：`{project_dir}/{target_session_id}.jsonl`。
    SessionFile,
    /// 子代理形态：`{project_dir}/{target_session_id}/subagents/agent-{agent_id}.jsonl`。
    ///
    /// 文件落在目标会话自己的会话目录下，因此目标会话 ID 仍可从磁盘路径反查（重启后依旧能恢复），
    /// 同时它不出现在主转录扫描（会话列表）里，行为与子代理转录一致。
    AgentFile {
        /// 子代理 ID，必须落在 `[0-9a-fA-F-]` 内。
        agent_id: String,
    },
}

/// 一次 fork 请求。
#[derive(Clone, Debug)]
pub struct TranscriptForkRequest {
    /// 被 fork 的源会话。
    pub source_session_id: SessionId,
    /// 新建的目标会话。
    pub target_session_id: SessionId,
    /// 目标文件的落盘位置。
    pub location: TranscriptForkLocation,
    /// 目标文件的内容形态。
    pub content: TranscriptForkContent,
}

/// fork 结果。
#[derive(Clone, Debug)]
pub struct TranscriptForkReport {
    /// 目标会话 ID（回显请求）。
    pub session_id: SessionId,
    /// 目标转录文件路径。
    pub path: PathBuf,
    /// 复制进目标文件的记录条数；branch 形态恒为 0。
    pub copied_records: u64,
    /// 目标会话写入侧的起始修订号（= 基线占用的修订上界），保证父子修订不重复。
    pub baseline_revision: Revision,
}
