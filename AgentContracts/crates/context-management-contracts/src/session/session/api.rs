//! session 的业务 trait 接口。

use crate::BoxFuture;
use crate::session::{
    AppendMessageError, CloseReport, CreateSessionParams, CrossProjectResumeResult,
    DeleteMessageError, ExportResponse, ForkError, ForkOptions, ForkOutcome, InsertMessageError,
    ListSessionsParams, Message, MessageId, MessageRange, MessageRevision, MessageView,
    ReplaceMessageError, ResetMessagesError, RewindMessageError, SessionCloseReason,
    SessionDirectory, SessionError, SessionHandle, SessionInfo, SessionLogEntry, SessionResponse,
};
use crate::transcript::AppendReceipt;
use crate::{CancellationToken, SessionId, WorkspaceId};
use std::path::PathBuf;

/// session 的业务接口，覆盖会话的创建、打开、关闭、消息读写与导出。
pub trait SessionApi: Send + Sync {
    /// 创建会话（同步注册 + 异步初始化）：同步把会话上下文登记到进程级注册表并返回句柄，运行时初始化在后台分阶段执行、不阻塞返回，调用方按需等待；创建成功后发布 `session/created`。
    /// # 参数
    /// - `params`：创建参数。`session_id` 为 `None` 时系统分配 `session-<ts>-<rand6>`；`permission_mode` 为 `None` 时回退全局默认权限模式（经白名单校验）；`set_current_as_parent` 为真时把当前会话记为父会话；`dispose_session_id` 为 `Some` 时在创建前销毁该旧会话（切换场景）；`disable_persistence` 为真时不写转录、会话不可恢复。
    /// # 返回值
    /// 已注册到注册表的会话句柄，含会话上下文与代次。参数非法返回 `InvalidInput`，其他失败返回相应 `SessionError`。
    fn create_session(
        &self,
        params: CreateSessionParams,
    ) -> BoxFuture<'_, Result<SessionHandle, SessionError>>;

    /// 恢复已有会话：同步完成转录定位、历史消息加载、中断检测修复与状态回填后才返回，区别于 `create_session` 的先就绪后加载；恢复过程中发布 `session/state-restored`（元数据缓存、文件历史等由订阅方重建）。恢复不是新建，不发布 `session/created`；已登记的会话重复打开时直接返回句柄，不发布任何事件。
    /// # 参数
    /// - `session_id`：要打开的会话 ID。
    /// - `cwd`：工作目录覆写；`None` 时沿用转录记录中的目录。
    /// - `parent_session_id`：父会话断言；`Some` 表示这条会话挂在**该父会话目录**的 `subagents/`
    ///   下，实现方 SHALL 只在 `{父会话主转录所在项目目录}/{parent_session_id}/subagents/agent-{session_id}.jsonl`
    ///   定位，定位不到即 `NotFound`，**不回落**按会话 ID 的全局扫描；`None` 时与变更前一致
    ///   （先主文件、再全局扫描子代理落点）。它是事实断言而不是提示：父子关系由落点直接给出，
    ///   不需要读 init 条目再校验。
    /// # 返回值
    /// 会话句柄。转录文件不存在时返回 `NotFound`（不创建新会话、不登记注册表），其他失败返回相应 `SessionError`。
    /// 已登记的会话重复打开时幂等返回其句柄，忽略 `cwd` 覆写与父会话断言。
    fn open_session<'a>(
        &'a self,
        session_id: &'a SessionId,
        cwd: Option<PathBuf>,
        parent_session_id: Option<&'a SessionId>,
    ) -> BoxFuture<'a, Result<SessionHandle, SessionError>>;

    /// 读取会话的当前工作目录。cwd 为会话自身属性，直接取注册表中该会话工作区的 `cwd`。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：当前工作目录；会话不存在返回 `Err(NotFound)`；工作区只有 `id`、`cwd` 需按工作区表
    /// 补全时返回 `Err(Internal)`（`TODO(workspace-table)`：接入工作区表后改为查表）。
    fn get_cwd(&self, session_id: &SessionId) -> Result<PathBuf, SessionError>;

    /// 读取会话的真实工作目录（`SessionContext::session_cwd`）：新建时取创建目录；恢复时取打开
    /// 时的工作目录覆写、最后一次 `cd` 的目录或转录 init 记录的目录。运行期只有 `change_cwd`
    /// （`cd`）改它；worktree 的临时切换（`change_current_cwd`）只改 [`Self::get_cwd`] 返回的当前
    /// 工作目录，不改这里。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：真实工作目录；会话不存在返回 `Err(NotFound)`；工作区只有 `id`、真实目录未知时按
    /// [`Self::get_cwd`] 的缺省规则回退。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn get_session_cwd(&self, session_id: &SessionId) -> Result<PathBuf, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "get_session_cwd is not supported".into(),
        ))
    }

    /// 变更会话的工作目录：更新会话工作区的 `cwd`、`SessionContext::session_cwd`（会话的真实工作
    /// 目录）与 `SessionContext::session_project_dir`（会话数据所在的项目目录，随数据迁到新工作目录
    /// 对应目录），返回变更前的工作目录；调用方（如 session-meta-cwd）应在转录迁移成功后调用，这样
    /// `get_session_data_dir` 与磁盘上的实际位置一致。
    ///
    /// worktree 等临时工作目录切换只改当前工作目录、不搬会话数据，因此不得走本方法，走
    /// [`Self::change_current_cwd`]。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `target_dir`：新的工作目录。
    /// # 返回值
    /// `Ok`：变更前的工作目录；会话不存在返回 `Err(NotFound)`；变更前没有可用 `cwd`（工作区只有
    /// `id`）返回 `Err(InvalidInput)`（`TODO(workspace-table)`）。
    fn change_cwd(
        &self,
        session_id: &SessionId,
        target_dir: PathBuf,
    ) -> Result<PathBuf, SessionError>;

    /// 变更会话的当前工作目录（运行时目录）：只更新会话工作区的 `cwd`（[`Self::get_cwd`] 的值），
    /// 返回变更前的工作目录；不修改 `SessionContext::session_cwd`（会话的真实工作目录）、
    /// `original_cwd`（创建时的工作目录）与 `session_project_dir`（会话数据所在的项目目录），也不
    /// 迁移会话数据。worktree 等临时工作目录切换走本方法。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `target_dir`：新的当前工作目录。
    /// # 返回值
    /// `Ok`：变更前的当前工作目录；会话不存在返回 `Err(NotFound)`；变更前没有可用 `cwd`（工作区只有
    /// `id`）返回 `Err(InvalidInput)`（`TODO(workspace-table)`）。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn change_current_cwd(
        &self,
        session_id: &SessionId,
        target_dir: PathBuf,
    ) -> Result<PathBuf, SessionError> {
        let _ = (session_id, target_dir);
        Err(SessionError::Internal(
            "change_current_cwd is not supported".into(),
        ))
    }

    /// 读取会话的工作目录：`id` 与 `cwd` 的当前值。工作区只有 `id`、需要按工作区表补全 `cwd` 时，
    /// 先返回注册表内的已知值并标记 `TODO(workspace-table)`。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：会话的工作目录；会话不存在返回 `Err(NotFound)`。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn get_workspace(&self, session_id: &SessionId) -> Result<SessionDirectory, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "get_workspace is not supported".into(),
        ))
    }

    /// 读取会话工作区的标识。工作区没有标识（只按目录登记）时返回 `Ok(None)`。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：工作区标识；会话不存在返回 `Err(NotFound)`。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn get_workspace_id(
        &self,
        session_id: &SessionId,
    ) -> Result<Option<WorkspaceId>, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "get_workspace_id is not supported".into(),
        ))
    }

    /// 读取会话创建时的工作目录（不可变）：新建的会话取创建时的主工作目录；恢复的会话取转录
    /// init 条目记录的目录（打开会话时读到）。它不随 `change_cwd`（`cd`）与 `change_current_cwd`
    /// （worktree 等临时切换）改变，与 [`Self::get_cwd`] 返回的当前工作目录（可被 worktree 临时
    /// 切换）、`session_cwd`（真实工作目录，只有 `cd` 改）、[`Self::get_session_data_dir`] 派生
    /// 数据目录所用的 `session_project_dir` 一起构成会话的四个工作目录。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：创建时的工作目录；会话不存在返回 `Err(NotFound)`；工作区只有 `id`、创建目录未知时
    /// 返回 `Err(Internal)`（`TODO(workspace-table)`：接入工作区表后改为查表）。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn get_create_cwd(&self, session_id: &SessionId) -> Result<PathBuf, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "get_create_cwd is not supported".into(),
        ))
    }

    /// 读取会话数据的存储目录：`SessionContext::session_project_dir` 下的 `<session_id>` 子目录，
    /// 即 `<data-dir>/projects/<sanitize(工作目录)>/<session_id>/`。`<data-dir>/projects` 是全部
    /// 转录与会话目录的根，`<session_id>/` 是该会话自己的数据目录（子代理转录等），会话转录本身
    /// 是与它同级的 `<session_id>.jsonl`。
    ///
    /// 位置随 `session_project_dir` 走：`cd` 把转录与会话目录迁到新工作目录的项目目录之后经
    /// `change_cwd` 更新该字段，本方法随即返回新位置；worktree 等临时切换只经
    /// `change_current_cwd` 改当前工作目录、不动它，因此返回的目录不变。这是三个工作目录查询里唯一返回存储路径的方法（[`Self::get_cwd`] 与
    /// [`Self::get_create_cwd`] 返回登记的工作目录本身）：结果是**绝对路径**，配置根目录相对时
    /// 先取绝对形式。本方法只做路径运算，不创建目录，也不校验目录是否已存在。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok`：会话数据目录的路径；会话不存在返回 `Err(NotFound)`；工作区只有 `id`、
    /// `session_project_dir` 需按工作区表补全时返回 `Err(Internal)`（`TODO(workspace-table)`：接入
    /// 工作区表后改为查表）。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn get_session_data_dir(&self, session_id: &SessionId) -> Result<PathBuf, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "get_session_data_dir is not supported".into(),
        ))
    }

    /// 会话是否禁用了持久化（`disable_persistence`）。禁用的会话不写转录，因此不存在可迁移的
    /// 转录文件——调用方（如 session-meta-cwd 的 `cd`）据此区分"没有转录"与"转录后端不可用"。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok(true)`：会话禁用持久化；`Ok(false)`：会话持久化；会话不存在返回 `Err(NotFound)`。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作。
    fn is_persistence_disabled(&self, session_id: &SessionId) -> Result<bool, SessionError> {
        let _ = session_id;
        Err(SessionError::Internal(
            "is_persistence_disabled is not supported".into(),
        ))
    }

    /// 关闭会话：租约引用计数归零后触发 dispose（标记 disposed → SessionEnd hooks → MCP 断连 → 状态清理 → 注册表删除），引用计数未归零时不触发 dispose；空闲回收等 fire-and-forget 调用方也应消费其结果。
    /// # 参数
    /// - `session_id`：要关闭的会话 ID。
    /// - `reason`：关闭原因，随 `session/next/closed` 交给订阅方；`None` 时按 [`SessionCloseReason::Other`] 处理。
    /// # 返回值
    /// 收尾报告，含 SessionEnd hooks 耗时、MCP 断连失败列表、跳过的资源与是否已 dispose。MCP 断连失败等导致资源残留的部分失败时返回 `CloseIncomplete` 并附带报告；SessionEnd hooks 超时（`CODEAGENT3_SESSIONEND_HOOKS_TIMEOUT_MS`）不阻塞 dispose。
    fn close_session<'a>(
        &'a self,
        session_id: &'a SessionId,
        reason: Option<SessionCloseReason>,
    ) -> BoxFuture<'a, Result<CloseReport, SessionError>>;

    /// 删除会话：关闭它、删除它的元数据，再删除它的转录文件。前一步失败时后面的步骤不再执行。
    /// # 参数
    /// - `session_id`：要删除的会话 ID。
    /// # 返回值
    /// 删除成功返回 `Ok(())`；会话不存在返回 `NotFound`，其他失败返回相应 `SessionError`。
    fn delete_session<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<(), SessionError>>;

    /// 列出会话：先按转录文件的 stat 信息（大小、修改时间）排序分页，再以 head/tail 各 64KB 的 lite 读取富化，标题、tag 等字段取自会话元数据；仅内容搜索命中时才全量加载转录。
    /// # 参数
    /// - `params`：筛选与分页参数。`scope` 取 `Project` 或 `All`；`search` 为关键词，按标题、tag、branch、summary 逐字段包含匹配；`include_archived` 为 `Some(true)` 时可见归档会话，缺省过滤 `tag: archived`；`with_sub_session` 为 `Some(true)` 时把子代理会话（主转录挂在父会话目录的 `subagents/` 下）一并列出，与主会话按同一套条件过滤后合并排序、统一分页，缺省只列主转录；`directory`、`workspace_id`、`path`/`roots`、`start`/`end`、`include_worktrees`、`exclude_current_session`、`exclude_team` 等其余可选项为 `None` 时不生效，`limit`/`offset` 控制分页（`offset` 缺省 0）。
    /// # 返回值
    /// 会话响应列表，含转录文件大小与消息数。参数非法返回 `InvalidInput`，其他失败返回相应 `SessionError`。
    fn list_sessions(
        &self,
        params: ListSessionsParams,
    ) -> BoxFuture<'_, Result<Vec<SessionResponse>, SessionError>>;

    /// 读取单个会话的详细信息：元数据全量视图加转录摘要提供的文件大小与消息数；仅读取转录 head/tail 各 64KB 提取元数据，不全文加载。子代理会话同样按会话 ID 定位。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 会话响应，含基础信息、标题、标签、元数据、文件大小与消息数；标题按 customTitle > aiTitle > firstPrompt > `(session)` 回退。会话不存在时返回 `NotFound`。
    fn get_session<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<SessionResponse, SessionError>>;

    /// 按父会话读取子代理会话的详细信息：`parent_session_id` 是**事实断言**，不是提示——实现方只在
    /// 该父会话目录的 `subagents/agent-{session_id}.jsonl` 定位，定位不到、或该转录记录的父会话不是
    /// `parent_session_id` 时返回 `NotFound`，不得回落到按会话 ID 的全局扫描。
    ///
    /// 未登记会话要经转录读取 init 条目判定父子关系，因此重实现方通常需要转录端口的
    /// [`TranscriptTarget::SubSession`](crate::transcript::TranscriptTarget) 目标。
    /// # 参数
    /// - `session_id`：目标子代理会话 ID。
    /// - `parent_session_id`：父会话 ID。
    /// # 返回值
    /// 同 [`Self::get_session`]；不属于该父会话时返回 `NotFound`。缺省实现忽略父会话提示、直接按
    /// 会话 ID 定位（见 [`Self::get_session`]），用于不支持该形态的实现方。
    fn get_sub_session<'a>(
        &'a self,
        session_id: &'a SessionId,
        parent_session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<SessionResponse, SessionError>> {
        let _ = parent_session_id;
        self.get_session(session_id)
    }

    /// 代理式会话检索：先按标题、tag、branch、summary 等字段对候选日志预过滤（匹配不足时用最近日志补位至 100 条，每会话转录摘录不超过 2000 字符），再由小模型按语义相关性排序。
    /// # 参数
    /// - `query`：检索词。
    /// - `logs`：候选会话日志条目。
    /// - `signal`：取消令牌；触发时中止小模型调用，`None` 表示不可取消。
    /// # 返回值
    /// 按相关性排序的会话日志条目。`query` 或 `logs` 为空返回 `InvalidInput`；小模型调用失败或返回非 JSON、转录加载失败时不报错，返回空列表并记 warn，不阻塞列表展示。
    fn agentic_session_search<'a>(
        &'a self,
        query: &'a str,
        logs: &'a [SessionLogEntry],
        signal: Option<CancellationToken>,
    ) -> BoxFuture<'a, Result<Vec<SessionLogEntry>, SessionError>>;

    /// 跨项目恢复判定：比较会话原项目目录与恢复目标目录，目标属于其他项目时判定为跨项目并生成目录切换与恢复命令提示。
    /// # 参数
    /// - `session_id`：待恢复的会话 ID。
    /// - `new_cwd`：恢复时使用的新工作目录。
    /// # 返回值
    /// `Ok(SameProject)`：目标目录与会话原目录一致；`Ok(DifferentProject)`：属于其他项目，附项目目录与 `cd <path>` 加 `<BRAND> --sessions <sid>` 形式的恢复命令；`Ok(SameRepository)`：同仓库 worktree（参考实现中该分支不可达，为已知限制）；`Ok(UnknownProject)`：无法判定。会话不存在返回 `Err(NotFound)`，仓库信息查询失败返回 `Err(Internal)`。
    fn check_cross_project_resume(
        &self,
        session_id: &SessionId,
        new_cwd: &std::path::Path,
    ) -> Result<CrossProjectResumeResult, SessionError>;

    /// 导出会话为纯文本文件：按文件顺序加载全部消息（不走对话链回放，避免链断裂丢失早期消息）逐条渲染，以独占创建方式写文件、不覆盖已有文件；默认不追加子代理转录（`CODEAGENT3_EXPORT_SUBAGENTS` 控制）。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `filename`：导出文件名；`None` 时由会话标题生成并补 `.txt` 后缀。
    /// # 返回值
    /// 导出结果，含文件路径、文件名、消息数与字节数。目标文件已存在返回 `FileAlreadyExists`，其他失败返回相应 `SessionError`。
    fn export_session<'a>(
        &'a self,
        session_id: &'a SessionId,
        filename: Option<&'a str>,
    ) -> BoxFuture<'a, Result<ExportResponse, SessionError>>;

    /// 读取会话的消息视图。pendingRevert 窗口期内返回按 boundary 回溯过滤后的视图，不展示被回退的消息，且不恢复孤儿侧链。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `revision`：目标修订；`None` 时读取最新修订，指定时返回该修订的精确快照。
    /// # 返回值
    /// 消息视图，含所用修订与消息列表。失败时返回 `SessionError`。
    fn get_session_messages(
        &self,
        session_id: &SessionId,
        revision: Option<&MessageRevision>,
    ) -> Result<MessageView, SessionError>;

    /// 追加消息，持久化经 transcript 承接，写入后会话消息修订递增。指定预期修订时，与当前修订不一致将拒绝写入。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `message`：要追加的消息。
    /// - `expected_revision`：乐观写入的预期修订；`None` 时不校验修订。
    /// # 返回值
    /// 追加回执，含条目序号、写入后的修订与回执 ID。消息无效返回 `InvalidMessage`，修订过期返回 `Write(StaleRevision)`。
    fn append_message<'a>(
        &'a self,
        session_id: &'a SessionId,
        message: Message,
        expected_revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<AppendReceipt, AppendMessageError>>;

    /// 用新消息替换区间内的消息，持久化经 transcript 承接；pendingRevert 窗口期内不能越过 boundary 截断点。指定预期修订时，与当前修订不一致将拒绝写入。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `range`：被替换的消息区间，包含首尾。
    /// - `messages`：替换后的新消息。
    /// - `expected_revision`：乐观写入的预期修订；`None` 时不校验修订。
    /// # 返回值
    /// 追加回执。区间无效返回 `InvalidRange`，消息无效返回 `InvalidMessage`，修订过期返回 `Write(StaleRevision)`。
    fn replace_message<'a>(
        &'a self,
        session_id: &'a SessionId,
        range: MessageRange,
        messages: Vec<Message>,
        expected_revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<AppendReceipt, ReplaceMessageError>>;

    /// 插入消息，持久化经 transcript 承接；pendingRevert 窗口期内不能越过 boundary 截断点。指定锚点时从该消息前插入，锚点为 `None` 时按顺序追加到末尾。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `before_message_id`：插入锚点，新消息插入到该消息之前；`None` 时追加到末尾。
    /// - `messages`：要插入的消息。
    /// - `expected_revision`：乐观写入的预期修订；`None` 时不校验修订。
    /// # 返回值
    /// 追加回执。锚点不存在返回 `AnchorNotFound`，消息无效返回 `InvalidMessage`，修订过期返回 `Write(StaleRevision)`。
    fn insert_message<'a>(
        &'a self,
        session_id: &'a SessionId,
        before_message_id: Option<MessageId>,
        messages: Vec<Message>,
        expected_revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<AppendReceipt, InsertMessageError>>;

    /// 删除区间内的消息，持久化经 transcript 承接；pendingRevert 窗口期内不能越过 boundary 截断点。指定预期修订时，与当前修订不一致将拒绝写入。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `range`：要删除的消息区间，包含首尾。
    /// - `expected_revision`：乐观写入的预期修订；`None` 时不校验修订。
    /// # 返回值
    /// 追加回执。区间无效返回 `InvalidRange`，修订过期返回 `Write(StaleRevision)`。
    fn delete_message<'a>(
        &'a self,
        session_id: &'a SessionId,
        range: MessageRange,
        expected_revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<AppendReceipt, DeleteMessageError>>;

    /// 回退消息，移除指定消息及其之后的全部消息。指定预期修订时，实际修订发生变化将拒绝写入。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `message_id`：回退锚点，从该消息起移除。
    /// - `expected_revision`：乐观写入的预期修订；`None` 时不校验修订。
    /// # 返回值
    /// 追加回执。锚点不存在返回 `AnchorNotFound`，修订过期返回 `Write(StaleRevision)`。
    fn rewind_message<'a>(
        &'a self,
        session_id: &'a SessionId,
        message_id: MessageId,
        expected_revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<AppendReceipt, RewindMessageError>>;

    /// 重置会话消息：向转录追加 reset 条目并重建内存消息视图，被重置的历史仍可在转录中回溯。会话 ID 保持不变，不发布 `session/created`；被清空的消息也不逐条发布 `message/removed`，调用方需要以返回的会话信息为准重新读取。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 重置后的会话信息。写入失败返回 `ResetMessagesError`（内部为消息写入错误）。
    fn reset_messages<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<SessionInfo, ResetMessagesError>>;

    /// 从源会话分叉出新会话：按 [`ForkOptions::mode`] 复制上下文或写入基线指针，新身份同步登记后立即可用；源会话只读，不受影响。分叉成功后新会话按新建语义发布 `session/created`。
    ///
    /// `options.disable_persistence` 为真时新会话只存在于进程内存：不创建转录文件、不写 init 条目，
    /// 会话关闭即消失；它只复制模型可见的可达消息，`full` 不生效，`Branch` 被拒绝（`InvalidInput`）。
    /// # 参数
    /// - `session_id`：被分叉的源会话 ID。
    /// - `options`：内容形态（clone / branch）、子代理 ID、分叉锚点、自定义标题、是否保留完整上下文与是否禁用持久化。
    /// # 返回值
    /// 新会话 ID 与其转录位置（已同步登记，可立即使用；不落盘时为 `None`）。源会话不存在返回 `SessionNotFound`，
    /// 锚点不存在返回 `AnchorNotFound`，源转录为空、子代理 ID 非法或目标 ID 已被占用返回 `InvalidInput`。
    /// 缺省实现返回 `Unsupported`。
    fn fork_session<'a>(
        &'a self,
        session_id: &'a SessionId,
        options: ForkOptions,
    ) -> BoxFuture<'a, Result<ForkOutcome, ForkError>> {
        let _ = (session_id, options);
        Box::pin(async { Err(ForkError::Unsupported) })
    }

    /// 列出以该会话为父会话的下级会话（`parent_id == session_id`）：含 fork 分叉会话、子 agent 会话与 `/clear` 设置的前身会话。
    /// # 参数
    /// - `session_id`：父会话 ID。
    /// # 返回值
    /// 下级会话列表；父会话不存在时返回 `SessionNotFound`。缺省实现返回 `Unsupported`。
    fn list_children<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<Vec<SessionResponse>, ForkError>> {
        let _ = session_id;
        Box::pin(async { Err(ForkError::Unsupported) })
    }

    /// 会话是否存在：进程内登记的会话（含禁用持久化的会话）直接存在；未登记的会话按转录判定，
    /// 由转录端口回答，只存在于兼容插槽里的历史会话此时被翻译并导入主后端。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// `Ok(true)`：会话存在；`Ok(false)`：会话不存在，会话 ID 非法同样按不存在处理。
    /// 转录后端或插槽导入失败返回 `SessionError::Transcript`。
    /// 缺省实现返回 `Err(Internal)`，表示实现方不支持该操作；判定逻辑由 Core 的会话层实现。
    fn session_exists<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<bool, SessionError>> {
        let _ = session_id;
        Box::pin(async {
            Err(SessionError::Internal(
                "session_exists is not supported".into(),
            ))
        })
    }
}
