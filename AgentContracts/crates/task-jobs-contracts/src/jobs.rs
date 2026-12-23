//! 任务注册表端口：长耗时工作脱离当前对话轮次后的登记、观察与终止。
//!
//! 注册表只持有状态、输出文件、终止入口与事件出口，不执行任务本身：执行资源归
//! 各生产方。生产方经 [`TaskJobs`] 登记，模型经工具、终端与 SDK 经 HTTP 和事件观察。

use core_contracts::{CancellationToken, SessionId, TurnId};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc, time::Duration};

/// 注册表分配的任务编号：类型前缀加随机串，URL 安全。
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct JobId(Arc<str>);

impl serde::Serialize for JobId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for JobId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self(String::deserialize(deserializer)?.into()))
    }
}

impl JobId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into().into())
    }

    pub fn from_parts(prefix: &str, suffix: &str) -> Self {
        Self(format!("{prefix}_{suffix}").into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 生产方指定编号的合法形态：1-128 位 ASCII 字母、数字、`-` 或 `_`。
    ///
    /// 编号会用作输出文件名并出现在 HTTP 路径里，因此不接受空白、路径分隔符等字符。
    pub fn is_valid(&self) -> bool {
        !self.0.is_empty()
            && self.0.len() <= 128
            && self.0.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
    }

    /// `task.cancel` 按编号形态分流：会话请求编号中止会话，其余编号查注册表。
    pub fn is_runtime_job(&self) -> bool {
        self.0
            .split_once('_')
            .is_some_and(|(prefix, suffix)| !prefix.is_empty() && !suffix.is_empty())
    }
}

impl std::fmt::Display for JobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// 任务形态。注册表按生产方的显式声明分发终止，不按名字猜测。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum JobKind {
    /// 由注册表经子进程执行器启动并持有句柄的命令类任务。
    Process,
    /// 由生产方驱动、注册表只持有取消闭包的任务。
    Managed,
}

/// 生产方对"如何停止"的显式声明。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Termination {
    /// 终止进程树。
    ProcessTree,
    /// 调用生产方登记的取消闭包。
    CancelClosure,
    /// 该任务没有终止实现。
    Unsupported,
}

/// 输出落盘方式。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutputMode {
    /// 子进程的 stdout/stderr 由启动闭包直接重定向到输出文件，注册表不搬运字节。
    Redirect,
    /// 生产方经 `append` 追加写入。
    Append,
    /// 任务没有输出文件。
    None,
}

/// 判活豁免声明。纯等待型任务（`TaskOutput`）不参与停滞判定。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Liveness {
    /// 活动驱动：输出增长或进度上报视为真实活动。
    #[default]
    ActivityObserved,
    /// 纯等待：豁免判活。
    PureWait,
}

/// 登记请求。
#[derive(Clone)]
pub struct JobSpec {
    pub kind: JobKind,
    /// 展示名：命令文本或任务标题。
    pub label: String,
    /// 归属会话；鉴权与清理的键。
    pub owner: SessionId,
    /// 父会话；事件双路路由。
    pub parent_session_id: Option<SessionId>,
    /// 发起该任务的轮次；回退截断的抑制判定。
    pub owning_turn: Option<TurnId>,
    /// 创建该任务的工具调用；其中的 `attributes` 由工具自定义，注册表原样透传。
    pub tool_call: Option<ToolCallRef>,
    /// 生产方自定义属性；原样并入 `task.started` 与 `task.notification`，注册表不解释。
    pub attributes: serde_json::Map<String, serde_json::Value>,
    /// 本次登记是否为已终态任务的续跑；`task.started` 原样透出。
    pub is_resume: bool,
    /// 生产方指定的任务编号；`None` 时由注册表分配。指定时必须满足 [`JobId::is_valid`]，
    /// 且不能与在册记录重复，否则登记被拒绝。
    pub task_id: Option<JobId>,
    /// 以前台形态登记：任务在前台运行，并可在之后原地转为后台。前台与后台任务在
    /// 登记事件、任务列表与进度上报上一致；区别是完成通知带前台标记，结果已由调用方
    /// 同步取得。
    pub foreground: bool,
    /// 生产方的终止声明。
    pub termination: Termination,
    /// 取消闭包；`Termination::CancelClosure` 时必填。
    pub cancel: Option<CancelFn>,
    pub output: OutputMode,
    /// 单任务输出上限，字节；`None` 取注册表默认值。
    pub output_limit: Option<u64>,
    pub liveness: Liveness,
}

/// 创建该任务的工具调用标识。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ToolCallRef {
    pub tool_use_id: String,
    /// 任务类型；由工具自行填写（如 `local_shell`、`local_agent`）。
    pub task_type: Option<String>,
    /// 发起该任务的轮次；由工具调用上下文带出，供事件关联。
    pub turn_id: Option<TurnId>,
    /// 工具自定义字段；原样透传到事件属性，不能与 [`RESERVED_PROPERTY_KEYS`] 重名。
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub attributes: serde_json::Map<String, serde_json::Value>,
}

/// 事件属性中由注册表拥有的键；工具的自定义属性不得覆盖。
pub const RESERVED_PROPERTY_KEYS: &[&str] = &[
    "sessionID",
    "task_id",
    "status",
    "description",
    "output_file",
    "summary",
    "usage",
    "tool_use_id",
    "task_type",
    "turn_id",
    "is_resume",
    "last_tool_name",
    "foreground",
    "cancelled",
];

impl ToolCallRef {
    /// 校验自定义属性：键非空、不与保留键重名。返回首个违规的键。
    pub fn validate_attributes(&self) -> Result<(), String> {
        validate_attribute_keys(self.attributes.keys())
    }
}

impl JobSpec {
    /// 校验登记请求上的全部自定义属性（含工具调用上的）。
    pub fn validate_attributes(&self) -> Result<(), String> {
        validate_attribute_keys(self.attributes.keys())?;
        match &self.tool_call {
            Some(call) => call.validate_attributes(),
            None => Ok(()),
        }
    }
}

pub fn validate_attribute_keys<'a>(keys: impl Iterator<Item = &'a String>) -> Result<(), String> {
    for key in keys {
        if key.trim().is_empty() {
            return Err("attribute key must not be empty".to_owned());
        }
        if RESERVED_PROPERTY_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "attribute key `{key}` is reserved by the task registry"
            ));
        }
    }
    Ok(())
}

pub type CancelFn = Arc<dyn Fn(StopCause) + Send + Sync>;

/// 终止发起方。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopCause {
    /// 用户或外部接口发起。
    User,
    /// 系统级联清理（会话关闭、代次关停）。
    System,
}

/// 任务状态。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobStatus {
    /// 前台运行中；已登记并对外可见，可经 `promote` 原地转为后台。
    Foreground,
    Running,
    /// 终止已请求，等待进程退出与输出排干；对外投影为 `Running`。
    Stopping,
    Completed,
    Failed,
    Terminated,
}

impl JobStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Terminated)
    }

    /// `v2 TaskResource.status` 的取值。
    pub fn resource_status(self) -> &'static str {
        match self {
            Self::Foreground | Self::Running | Self::Stopping => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Terminated => "cancelled",
        }
    }
}

/// 终止结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StopResult {
    /// 本次调用受理了终止请求。
    Requested,
    /// 任务已是终态；幂等返回。
    AlreadyTerminal(JobStatus),
    /// 终止已请求过；不重复发信号。
    AlreadyStopping,
}

#[derive(Clone, Debug)]
pub struct ReadOptions {
    /// 起始字节偏移。
    pub offset: u64,
    /// 单次读取上限。
    pub limit: u64,
}

#[derive(Clone, Debug)]
pub struct ReadResult {
    pub status: JobStatus,
    pub output: Vec<u8>,
    /// 已读到的偏移；下次读取从这里继续。
    pub next_offset: u64,
    /// 本次读取因上限截断。
    pub truncated: bool,
    pub output_file: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct JobView {
    pub id: JobId,
    pub kind: JobKind,
    pub label: String,
    pub owner: SessionId,
    pub status: JobStatus,
    pub tool_call: Option<ToolCallRef>,
    pub output_file: Option<PathBuf>,
    /// 输出已被容量守卫截断。
    pub truncated: bool,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub summary: Option<String>,
}

/// 进度上报。
#[derive(Clone, Debug, Default)]
pub struct ProgressReport {
    pub description: Option<String>,
    pub last_tool_name: Option<String>,
    pub usage: Option<Usage>,
    pub summary: Option<String>,
    /// 工具自定义字段；原样并入 `task.progress`，非法键会使整条上报被忽略。
    pub attributes: serde_json::Map<String, serde_json::Value>,
}

impl ProgressReport {
    /// 校验自定义属性；上报字段与注册表拥有的键都不能被覆盖。
    pub fn validate_attributes(&self) -> Result<(), String> {
        validate_attribute_keys(self.attributes.keys())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub total_tokens: u64,
    pub tool_uses: u64,
    pub duration_ms: u64,
}

/// 登记与读取的错误。
#[derive(Clone, Debug, thiserror::Error)]
pub enum JobsError {
    #[error("task {0} was not found")]
    NotFound(JobId),
    #[error("task spec is invalid")]
    InvalidSpec,
    #[error("session task quota exceeded")]
    QuotaExceeded,
    #[error("task output file is unavailable")]
    OutputUnavailable,
    #[error("task {0} cannot be stopped")]
    UnsupportedType(JobId),
    #[error("task registry is unavailable")]
    Unavailable,
}

/// 任务注册表端口。
pub trait TaskJobs: Send + Sync + 'static {
    /// 登记并启动。准入在启动之前完成：返回即表示记录已提交、启动成功。
    fn start(&self, spec: JobSpec, launch: JobLaunch<'_>) -> Result<JobId, JobsError>;
    /// 前台任务原地转后台，沿用编号。
    fn promote(&self, id: &JobId) -> Result<(), JobsError>;
    fn append(&self, id: &JobId, chunk: &[u8]) -> Result<u64, JobsError>;
    fn report_progress(&self, id: &JobId, progress: ProgressReport);
    /// 生产方结算；首个终态生效，迟到结果丢弃。
    fn finish(&self, id: &JobId, status: Terminal, summary: Option<String>);
    /// 读取方已经把终态交给模型；之后到达的完成通知不再作为新输入投递。
    ///
    /// 幂等：对不存在、未终态或已确认的记录都返回 `false`，不视为错误。
    fn acknowledge(&self, id: &JobId) -> bool;
    fn read(&self, id: &JobId, options: ReadOptions) -> Result<ReadResult, JobsError>;
    fn stop(&self, id: &JobId, cause: StopCause) -> Result<StopResult, JobsError>;
    /// 列出会话的任务；不含前台登记。
    fn list(&self, owner: &SessionId) -> Vec<JobView>;
    /// 列出全部会话的任务；不含前台登记。供不带会话过滤的列表接口使用。
    fn list_all(&self) -> Vec<JobView>;
    fn get(&self, id: &JobId) -> Option<JobView>;
    /// 会话关闭时终止该会话全部存活任务并移除记录。
    fn cleanup_session(&self, owner: &SessionId);
}

/// 终态。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Terminal {
    Completed,
    Failed,
    /// 因可重试的错误中断（限流、接口错误、未产出请求的响应）；按失败结算。
    Interrupted,
}

/// 生产方的启动闭包。
pub type JobLaunch<'a> = Box<dyn FnOnce(LaunchContext) -> Result<(), JobsError> + Send + 'a>;

/// 启动闭包拿到的资源与信号。
pub struct LaunchContext {
    /// 注册表预创建的输出文件路径；`OutputMode::None` 时为 `None`。
    pub output_path: Option<PathBuf>,
    /// 任务取消信号；启动闭包应把它与调用方取消融合。
    pub cancellation: CancellationToken,
    /// 进程类任务把句柄交还注册表，由注册表负责等待退出与输出排干。
    pub process: ProcessRegistration,
}

/// 进程句柄登记入口。
#[derive(Clone)]
pub struct ProcessRegistration(Arc<dyn Fn(ProcessHandle) + Send + Sync>);

impl ProcessRegistration {
    pub fn new(sink: impl Fn(ProcessHandle) + Send + Sync + 'static) -> Self {
        Self(Arc::new(sink))
    }

    pub fn register(&self, handle: ProcessHandle) {
        (self.0)(handle);
    }
}

/// 注册表接受的进程句柄：等待退出与终止。
pub type ProcessHandle = Arc<dyn ProcessRange>;

pub trait ProcessRange: Send + Sync + 'static {
    /// 等待进程退出；返回退出码。
    fn wait(&self) -> futures_util::future::BoxFuture<'_, std::io::Result<Option<i32>>>;
    /// 终止进程树。
    fn terminate(&self) -> futures_util::future::BoxFuture<'_, std::io::Result<()>>;
}

/// 一次任务事件的出口负载。
#[derive(Clone, Debug)]
pub struct JobEvent {
    pub event_type: JobEventType,
    pub session_id: SessionId,
    pub parent_session_id: Option<SessionId>,
    pub task_id: JobId,
    pub properties: serde_json::Value,
    /// 读取方已收集终态。完成事件仍对外发布，但不应再作为新输入投递给模型。
    pub acknowledged: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobEventType {
    Started,
    Progress,
    Notification,
}

/// 事件出口；发布失败只记录，不影响任务。
pub type JobEvents = Arc<dyn Fn(JobEvent) + Send + Sync>;

/// 注册表的配置。
#[derive(Clone, Debug)]
pub struct TaskJobsConfig {
    /// 后台能力总开关；关闭时 `start` 返回 `JobsError::Unavailable`，已运行任务不受影响。
    pub enabled: bool,
    /// 每会话存活任务上限。
    pub max_running_per_session: usize,
    /// 单任务输出文件上限，字节。
    pub output_limit: u64,
    /// 终止进程时的等待上限。
    pub termination_grace: Duration,
    /// 输出文件的根目录；每个任务在其中按编号建文件。
    pub output_root: PathBuf,
}

impl Default for TaskJobsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_running_per_session: 10,
            output_limit: 5 * 1024 * 1024 * 1024,
            // 单任务停止 SIGTERM 后最多等 5s 再强杀。
            termination_grace: Duration::from_secs(5),
            output_root: std::env::temp_dir(),
        }
    }
}
