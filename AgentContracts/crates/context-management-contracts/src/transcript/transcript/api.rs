//! transcript 的业务 trait 接口。

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::BoxFuture;
use crate::SessionId;

use super::{
    AppendReceipt, BoxEntryStream, DeleteReport, EntryInput, EntryRecord, EntryValue, OperationId,
    ReadChunk, ReadParams, ReadStreamParams, Revision, StoreError, SubSessionSummary,
    TranscriptError, TranscriptForkReport, TranscriptForkRequest, TranscriptStoreEnvironment,
    TranscriptSummary, TranscriptTarget, TranscriptTranslateEnvironment,
};

/// `transcript` 插件提供的会话转录端口。
pub trait TranscriptApi: Send + Sync {
    /// 注册候选存储后端（插件级全局注册，无 `session_id`）；注册与选型分两层，会话使用的后端由 `create_transcripts` 选定，同类后端重复注册被拒绝且先注册者生效。唯一的例外是配置指纹相等的幂等重注册（见 `TranscriptStoreBackend::config_fingerprint`）：同样保留先注册者，但返回 `Ok(())`。
    /// # 参数
    /// - `backend`：必选，实现 `TranscriptStoreBackend` 的存储后端（如 JSONL 或 SQLite），注册时对其执行契约校验。
    /// # 返回值
    /// 注册成功返回 `Ok(())`；契约校验失败返回 `ContractViolation`，同类后端（按 `kind()` 判定）重复注册且配置指纹不相等（或任一方缺失）返回 `AlreadyRegistered` 并携带已注册的 `backend_kind`。
    fn register_store(&self, backend: Box<dyn TranscriptStoreBackend>) -> Result<(), StoreError>;

    /// 撤销某个类别的候选后端（插件卸载时调用）；不存在的类别视为已撤销。
    ///
    /// 撤销后该后端不再接收新请求；已登记的会话选型若指向它则一并移除，其余下标前移。
    fn unregister_store(&self, backend_kind: &str) -> Result<(), StoreError>;

    /// 为会话选择后端并初始化转录，在追加 init 条目之前调用；已有转录直接复用，同一会话的并发创建由转录层串行协调，仅初始化成功才登记选型结果。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `working_directory`：必选，会话工作目录，决定转录文件所在项目目录。
    /// - `parent_session_id`：可选父会话。`None` 表示会话自己的主文件
    ///   `{project_dir}/{session_id}.jsonl`；`Some(parent)` 表示子代理会话，转录落父会话目录的
    ///   `subagents/agent-{session_id}.jsonl`。
    /// # 返回值
    /// 成功返回 `Ok(())`；无已注册后端可承接持久化会话返回 `BackendUnavailable`，初始化时 I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn create_transcripts<'a>(
        &'a self,
        session_id: &'a SessionId,
        working_directory: &'a Path,
        parent_session_id: Option<SessionId>,
    ) -> BoxFuture<'a, Result<(), TranscriptError>>;

    /// 追加事件条目，是唯一写入接口：调用方只传条目信息，链字段（`parent_uuid` / `logical_parent_uuid`）由契约层按链构图规则赋值，`uuid` 缺省时由契约层生成并经回执返回。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `entry`：必选，条目信息，不含链字段；`RevertBoundary` 条目携带锚点 `message_id` / `uuid`，由契约层换算 `parent_uuid`。
    /// - `expected_revision`：可选，乐观写入的预期修订，与当前修订不一致时拒绝写入；`None` 时不校验修订。
    /// - `operation_id`：可选，本次追加的幂等键，重复提交返回原回执而不重复写入；`None` 时不做幂等判定。JSONL 后端仅进程内幂等，跨重启幂等仅 SQLite 成立。
    /// # 返回值
    /// 成功返回 `AppendReceipt`（`entry_seq` 等于 `revision`，`receipt_id` 为 `{session_id}:{revision}`）；修订不一致返回 `StaleRevision`，会话未创建或已失效返回 `BackendUnavailable`，删除栅栏后写入返回 `DeleteFenced`，I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn append_entry<'a>(
        &'a self,
        session_id: &'a SessionId,
        entry: EntryInput,
        expected_revision: Option<Revision>,
        operation_id: Option<OperationId>,
    ) -> BoxFuture<'a, Result<AppendReceipt, TranscriptError>>;

    /// 按查询参数读取会话或子代理转录的**原始事件**，是唯一读取接口（子代理转录经 `TranscriptTarget::Agent` 表达）。
    ///
    /// 转录层只负责事件的读取与记录，不做视图映射：`op`（插入 / 删除 / 替换 / 回退 / 压缩）、压缩边界、
    /// 回退边界都按落盘顺序原样返回，编辑历史的视图重放由调用方（`session`）负责。branch 形态的会话
    /// 先把父会话基线拼在本会话记录之前（剔除分支指针与父会话 init），这属于记录拼接、不是视图重放。
    /// # 参数
    /// - `target`：必选，读取目标。`Session` 按会话 ID 定位（实现方可回落到目录扫描）；`SubSession` 只按给定父会话推导 `{父会话目录}/subagents/agent-{session_id}.jsonl`，**不回落扫描**，定位不到即 `BackendUnavailable`；`Agent` 读父会话派生的子代理侧链转录。
    /// - `params`：必选，`select` 条目类型过滤、`key_values` 字段多键联合匹配、`range` 修订区间、`limit` 条数上限、`direction` 只决定从区间哪一端截取 `limit`、`opts` 逐条开关（`skip_file_history_snapshots` 等）。
    /// # 返回值
    /// `EntryRecord` 列表，按落盘（追加）顺序；成功但无匹配（区间无效、无命中、子代理转录文件不存在）返回空列表，损坏行按策略截断/跳过并记录诊断而不整体失败。
    /// 会话未创建、已失效或无后端可路由返回 `BackendUnavailable`，I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`，调用方据此区分暂时读不到历史与确实没有历史。
    fn read_events<'a>(
        &'a self,
        target: &'a TranscriptTarget,
        params: &'a ReadParams,
    ) -> BoxFuture<'a, Result<Vec<EntryRecord>, TranscriptError>>;

    /// 流式读取会话或子代理转录的**原始条目**：按落盘（追加）顺序逐批产出，不做视图重放。
    ///
    /// 与 [`Self::read_events`] 的区别只有交付方式：`read_events` 把记录收齐后返回一份列表（并解析
    /// branch 基线），流式读取按固定大小的读缓冲逐段读取、分批交付，内存与转录大小无关。两者返回的
    /// 都是原始条目。branch 形态的会话（文件首行是分支基线指针）不支持流式读取：基线需要拼接父会话
    /// 记录，实现方 SHALL 返回 `BackendError`，调用方用 `read_events`。
    /// # 参数
    /// - `target`：必选，读取目标，会话主转录或子代理转录。
    /// - `params`：必选，逐条过滤（`select` / `key_values` / 修订区间 / 跳过快照）、本次流出条数上限
    ///   `limit` 与方向 `direction`；由流持有，按值传入。
    /// - `chunk`：必选，分块方式：[`ReadChunk::Single`] 每项恰好一个条目，[`ReadChunk::Batch`] 每项
    ///   最多 `entries` 个条目，[`ReadChunk::Bytes`] 每项按落盘行累计最多 `bytes` 字节（至少一个条目）。
    /// # 返回值
    /// 条目流：`Forward` 从文件开头按追加顺序、`Backward` 从文件尾部按逆序产出；到达区间边界、文件
    /// 耗尽或达到 `limit` 时结束。读取失败以 `Err` 项给出并结束，`Err` 之后不再有项。待落盘的会话按
    /// 空流回答，无后端可路由时以 `BackendUnavailable` 的 `Err` 项结束。
    ///
    /// 本方法没有缺省实现：契约只声明语义；实现方必须按有界缓冲逐段读取，不得先把整份转录读入内存。
    fn read_events_stream<'a>(
        &'a self,
        target: &'a TranscriptTarget,
        params: ReadStreamParams,
        chunk: ReadChunk,
    ) -> BoxEntryStream<'a>;

    /// 耐久性收口：按四步协调协议（取消定时器 → 等待在途 drain → 排空写队列 → 等待非队列跟踪操作）等待该会话写入达到耐久边界。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// # 返回值
    /// 达到耐久边界后返回 `Ok(())`；会话未创建或已失效返回 `BackendUnavailable`，I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn flush<'a>(&'a self, session_id: &'a SessionId)
    -> BoxFuture<'a, Result<(), TranscriptError>>;

    /// 把会话转录迁移到新的工作目录（`cd` 切换工作目录用）：先按 `flush` 的耐久边界落盘，再把该会话的
    /// 转录文件与子代理目录搬到 `to_working_directory` 对应的项目目录。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `to_working_directory`：必选，迁移后的会话工作目录（决定新的项目目录）。
    /// # 返回值
    /// 迁移完成返回 `Ok(())`；会话未创建或已失效返回 `BackendUnavailable`，源转录与目标位置冲突返回
    /// `BackendError`，I/O 失败返回 `IoError`。迁移失败时源转录保持原位（不出现半迁移状态）。
    /// 缺省实现返回 `Err(BackendError)`，表示实现方不支持迁移。
    fn relocate_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
        to_working_directory: &'a Path,
    ) -> BoxFuture<'a, Result<(), TranscriptError>> {
        let _ = to_working_directory;
        Box::pin(async {
            Err(TranscriptError::BackendError {
                session_id: session_id.as_str().to_owned(),
                reason: "relocate_transcript is not supported".into(),
            })
        })
    }

    /// 删除会话转录，顺序固定为置删除标记 → 排空在途写队列 → unlink；标记后该会话的后续写入被拒（`DeleteFenced`），栅栏为进程级内存集合（JSONL）或 DELETE 事务（SQLite），无落盘栅栏条目。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `await_deletion`：必选；`false`（缺省，SDK/HTTP 场景）设置栅栏后立即返回（fire-and-forget），不区分会话是否存在；`true`（CLI 单次进程）等待真实删除完成后返回。
    /// # 返回值
    /// `Ok(DeleteReport)`：`unflushed_count` 为删除时尚未刷新落盘的条目数，`awaited` 回显 `await_deletion`；`file_removed` 仅在删除结果得到确认时有值：`await_deletion` 为 `true` 时为 `Some(true)`（已移除）或 `Some(false)`（会话不存在或删除失败），为 `false` 时为 `None` 表示尚未确认，后台 unlink 完成前不得视为已移除；会话目录删除失败仅告警不影响该值。无后端可路由返回 `Err(BackendUnavailable)`，栅栏或排空失败返回相应 `TranscriptError`。
    fn delete_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
        await_deletion: bool,
    ) -> BoxFuture<'a, Result<DeleteReport, TranscriptError>>;

    /// 列出转录文件自身的摘要（全项目扫描，无 `session_id`，按修改时间顺序扫描）；只提供文件大小 / 消息条数 / 首条 prompt / 时间，标题、标签等元数据已迁至 session_meta 表。
    /// # 参数
    /// - `limit`：可选，返回数量上限；`None` 表示全量扫描。
    /// # 返回值
    /// `Ok(Vec<TranscriptSummary>)`，含 `file_size`、`message_count`、`first_prompt`、`created_at`、`updated_at`；单个文件解析失败时跳过该文件并记录诊断，扫描目录不可读等 I/O 故障返回 `Err(IoError)`。
    fn list_transcripts(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>>;

    /// 列出**子代理会话**的转录摘要（全项目扫描，无 `session_id`）。
    ///
    /// 与 [`Self::list_transcripts`] 的分工：那个方法只覆盖会话自己的主文件
    /// `projects/*/{session_id}.jsonl`，子代理会话的主转录在
    /// `projects/*/{父会话}/subagents/agent-{session_id}.jsonl`，因此不会出现在它的结果里。
    /// 本方法把这些文件也扫一遍，并给出每个摘要的父会话。
    ///
    /// 只有「本会话自己的转录」才算子代理会话：实现方 SHALL 以转录 init 条目（`isMeta` 且
    /// `message.subtype == "init"`）判定，且 init 记录的 `message.sessionId` 必须与文件名里的会话
    /// ID 一致。父会话派生出的**子代理侧链转录**（同一目录下的 `agent-{agent_id}.jsonl`，没有 init
    /// 条目）SHALL NOT 出现在结果里——它是会话内的旁链，不是会话。
    ///
    /// 缺省实现返回空列表：不支持该形态的实现方无需改动，调用方（`with_sub_session`）因此只看到主转录。
    /// # 参数
    /// - `limit`：可选，返回数量上限；`None` 表示全量扫描。
    /// # 返回值
    /// `Ok(Vec<SubSessionSummary>)`，每项含父会话 ID 与该会话自己的摘要，按 `updated_at` 降序；
    /// 单个文件解析失败时跳过并记录诊断，扫描目录不可读等 I/O 故障返回 `Err(IoError)`。
    fn list_sub_transcripts(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<SubSessionSummary>, TranscriptError>> {
        let _ = limit;
        Box::pin(async { Ok(Vec::new()) })
    }

    /// 以目标会话身份派生一个新转录（会话分叉的落盘动作）。
    ///
    /// clone 复制源会话的可达记录到目标文件；branch 不复制记录，只在目标文件头部写一行指向源会话
    /// 的基线指针，读取时先回放源会话基线再继续回放目标会话自身记录。两种形态都会登记目标会话的
    /// 转录位置，使随后的 `create_transcripts` / `append_entry` 直接落在该文件上。
    /// 缺省实现返回 `BackendUnavailable`：不支持派生的实现方无需改动。
    /// # 参数
    /// - `request`：源会话、目标会话、落盘位置与内容形态。
    /// # 返回值
    /// `Ok(TranscriptForkReport)`：目标文件路径、复制记录数与目标会话写入侧的起始修订号；
    /// 源会话无转录、目标位置已有文件或会话 ID / 子代理 ID 非法返回 `BackendError`，
    /// I/O 失败返回 `IoError`，后端不支持派生返回 `BackendUnavailable`。
    fn fork_transcript(
        &self,
        request: TranscriptForkRequest,
    ) -> BoxFuture<'_, Result<TranscriptForkReport, TranscriptError>> {
        Box::pin(async move {
            Err(TranscriptError::BackendUnavailable {
                session_id: request.source_session_id.to_string(),
            })
        })
    }

    /// 列出所有带转录的会话 ID（含子代理形态存放的会话）。
    ///
    /// 子代理形态的会话没有 `{session_id}.jsonl`，因此不在主转录扫描（会话列表）里；它的会话 ID
    /// 落在一级目录名上，本方法把它一并枚举出来，供「父会话有哪些下级」这类查询使用。
    /// 缺省实现返回 `BackendUnavailable`。
    /// # 返回值
    /// 去重后的会话 ID 列表，按字母序；目录不可读时按空列表处理，不报错。
    fn list_session_ids(&self) -> BoxFuture<'_, Result<Vec<SessionId>, TranscriptError>> {
        Box::pin(async move {
            Err(TranscriptError::BackendUnavailable {
                session_id: String::new(),
            })
        })
    }

    /// 注册兼容插槽（插件级全局注册，无 `session_id`）。兼容插槽不承接常规写入，只把主后端没有的历史
    /// 会话接进来：列表取主后端与全部插槽的并集，同一会话以主后端为准；会话路由在主后端都不持有该会话
    /// 时，按注册顺序取第一个能承接的插槽，由它 `transcript_translate` 生成主后端可加载的 v2 会话后，
    /// 转录层按正常会话重新加载。
    /// # 参数
    /// - `backend`：必选，实现 `TranscriptCompatibleBackend` 的兼容插槽。
    /// # 返回值
    /// 注册成功返回 `Ok(())`；契约校验失败返回 `ContractViolation`，同类插槽（按 `kind()` 判定）重复注册且
    /// 配置指纹不相等（或任一方缺失）返回 `AlreadyRegistered`，指纹相等的重复注册幂等且先注册者生效。
    /// 缺省实现返回 `ContractViolation`，表示实现方不支持兼容插槽。
    fn register_compat_store(
        &self,
        backend: Box<dyn TranscriptCompatibleBackend>,
    ) -> Result<(), StoreError> {
        let _ = backend;
        Err(StoreError::ContractViolation {
            reason: "compatible transcript stores are not supported".to_owned(),
        })
    }

    /// 撤销某个类别的兼容插槽（插件卸载时调用）；不存在的类别视为已撤销。缺省实现不做任何事。
    fn unregister_compat_store(&self, backend_kind: &str) -> Result<(), StoreError> {
        let _ = backend_kind;
        Ok(())
    }

    /// 返回会话主转录文件的绝对路径：不创建文件、不改动会话内容；按统一前置规则先做存在性检查
    /// （只在兼容插槽里的会话会先完成翻译导入），再按主后端定位。
    ///
    /// 已落盘的会话返回文件当前所在位置。尚未落盘的会话（实现方把建文件推迟到首次写入时）返回
    /// **将要**落盘的路径：按会话登记时的工作目录与父会话推导，文件此时可能还不存在。
    /// 非文件形态的后端（如 SQLite）返回存放该会话转录的文件路径。
    /// 缺省实现返回 `Ok(None)`，表示实现方不提供转录文件位置。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// # 返回值
    /// `Ok(Some(path))`：转录文件的绝对路径，文件可能尚未创建；`Ok(None)`：会话没有文件形态的转录
    /// （会话不存在、持久化被禁用、没有后端可路由，或会话尚未落盘且缺少推导路径所需的工作目录）。
    /// 会话 ID 非法返回 `BackendError`。
    fn get_transcript_path<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<Option<PathBuf>, TranscriptError>> {
        let _ = session_id;
        Box::pin(async { Ok(None) })
    }

    /// 会话是否持有转录：待落盘的会话、主后端已持有该会话的转录，或兼容插槽能承接该会话都算存在。
    ///
    /// 本方法不是纯读：主后端都不持有该会话而某个插槽能承接时，转录层先按
    /// [`Self::register_compat_store`] 描述的流程把它翻译并导入主后端，再回答 `Ok(true)`，
    /// 之后的读写直接落在主后端上。已删除的会话，以及主后端与插槽都没有的会话回答 `Ok(false)`。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// # 返回值
    /// `Ok(true)`：会话持有转录；`Ok(false)`：没有任何后端或插槽持有该会话，会话 ID 非法同样按不存在
    /// 处理。导入、翻译或 I/O 失败返回相应 `TranscriptError`，不以 `Ok(false)` 掩盖故障。
    /// 缺省实现返回 `Err(BackendError)`，表示实现方不支持存在性检查；判定逻辑由 Core 的转录层实现。
    fn session_exists<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<bool, TranscriptError>> {
        Box::pin(async {
            Err(TranscriptError::BackendError {
                session_id: session_id.as_str().to_owned(),
                reason: "session_exists is not supported".into(),
            })
        })
    }
}

/// JSONL 和 SQLite 共用的后端契约。
///
/// 后端按会话修订序串行追加，追加和删除负责失效相关读取缓存。
/// JSONL 的幂等键在进程内有效，SQLite 的幂等键跨重启有效。
///
/// 后端以 `'static` 注册并长期驻留：注册接口只接受 `Box<dyn TranscriptStoreBackend>`，
/// `read_events_stream` 的流也会持有后端句柄（`Arc<Self>`）比单次调用更久。
pub trait TranscriptStoreBackend: Send + Sync + 'static {
    /// 返回后端类别标识，是 `register_store` 同类去重的主键。
    /// # 返回值
    /// 后端类别标识（如 `JSONL_BACKEND_KIND` / `SQLITE_BACKEND_KIND`）；`AlreadyRegistered { backend_kind }` 的取值来源于此。
    fn kind(&self) -> &'static str;

    /// 可选的配置指纹；同类后端重复注册时，指纹相等视为幂等重注册，指纹不同或缺失视为冲突。
    ///
    /// 默认 `None`：后端不提供指纹，同类重复注册一律返回 `AlreadyRegistered`（先注册者生效）。提供指纹时，
    /// 它必须完整决定后端的行为（如根目录、刷写间隔）：`register_store` 对同类候选只在两边的指纹都是
    /// `Some` 且相等时返回 `Ok(())`，同样保留先注册的实例——框架因提供方重启而再次 `apply` 后端插件时，
    /// 带着同一配置的重复注册因此是幂等的，而配置变更不会被静默吞掉。
    fn config_fingerprint(&self) -> Option<String> {
        None
    }

    /// 可选的存储环境：主后端据此向兼容插槽提供会话数据根目录与配置根目录。
    /// 缺省 `None` 表示后端不提供，转录层回退到 Core 默认配置。
    fn translation_store_environment(&self) -> Option<TranscriptStoreEnvironment> {
        None
    }

    /// 初始化该后端上的会话转录，已有转录直接复用：JSONL 创建或复用会话文件，SQLite 创建或复用 `session_identity`。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `working_directory`：必选，会话工作目录，决定转录文件所在项目目录。
    /// # 返回值
    /// 成功返回 `Ok(())`；I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn create_transcripts<'a>(
        &'a self,
        session_id: &'a SessionId,
        working_directory: &'a Path,
        parent_session_id: Option<SessionId>,
    ) -> BoxFuture<'a, Result<(), TranscriptError>>;

    /// 接收契约层已填充链字段的完整条目并落盘：同会话串行追加、行序 = 修订序、每条修订 +1，写入后内建失效相关读取缓存。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `entry`：必选，完整条目的 JSON 表示（`EntryValue`）。
    /// - `expected_revision`：可选，乐观写入的预期修订，与当前修订不一致时拒绝写入；`None` 时不校验修订。
    /// - `operation_id`：可选，本次追加的幂等键，重复提交返回原回执而不重复写入；`None` 时不做幂等判定。JSONL 后端仅进程内幂等，SQLite 经唯一索引跨重启幂等。
    /// # 返回值
    /// 成功返回 `AppendReceipt`；修订不一致返回 `StaleRevision`，删除栅栏后写入返回 `DeleteFenced`，I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn append_entry<'a>(
        &'a self,
        session_id: &'a SessionId,
        entry: EntryValue,
        expected_revision: Option<Revision>,
        operation_id: Option<OperationId>,
    ) -> BoxFuture<'a, Result<AppendReceipt, TranscriptError>>;

    /// 按查询参数读取**原始条目记录**，支持正向 / 反向查找语义；倒读为后端优化（JSONL 以行偏移缓存自尾部定位，SQLite 以 `ORDER BY revision DESC` 实现）。
    ///
    /// 后端只负责事件的读取与记录，不做视图映射：`op`、压缩边界、回退边界都按落盘顺序原样返回，
    /// 视图重放由调用方（`session`）负责。
    /// # 参数
    /// - `target`：必选，读取目标，会话主转录或子代理转录。
    /// - `params`：必选，`select` 条目类型过滤、`key_values` 字段多键联合匹配、`range` 修订区间、`limit` 条数上限、`direction` 只决定从区间哪一端截取 `limit`、`opts` 逐条开关。
    /// # 返回值
    /// `EntryRecord` 列表，按落盘（追加）顺序；成功但无匹配（区间无效、无命中）返回空列表，损坏行按策略截断/跳过并记录诊断而不整体失败。
    /// I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`，不得以空列表掩盖故障。
    fn read_events<'a>(
        &'a self,
        target: &'a TranscriptTarget,
        params: &'a ReadParams,
    ) -> BoxFuture<'a, Result<Vec<EntryRecord>, TranscriptError>>;

    /// 流式读取**原始条目记录**：按落盘（追加）顺序逐批产出，不做链视图重放；`params.direction` 同时
    /// 决定从文件哪一端开始与流出方向。句柄以 `Arc` 传入并由流持有，因此流可以比调用本身长，实现方
    /// 可以在流里继续使用后端状态（逐段读取、按行偏移反向扫描）。
    ///
    /// 实现方必须按有界缓冲逐段读取（例如固定大小的读缓冲逐行解析、反向按块回扫，或 SQLite 游标），
    /// 不得先 `read_events` 全量再分块——这会失去流式读取的意义。
    /// # 参数
    /// - `self`：必选，后端的共享句柄；路由方通常持有 `Arc<dyn TranscriptStoreBackend>`，
    ///   无需再借出生命周期足够长的引用。
    /// - `target`：必选，读取目标，会话主转录或子代理转录。
    /// - `params`：必选，逐条过滤、修订区间、条数上限与方向；由流持有，按值传入。
    /// - `chunk`：必选，分块方式：[`ReadChunk::Single`] 每项恰好一个条目，[`ReadChunk::Batch`] 每项
    ///   最多 `entries` 个条目，[`ReadChunk::Bytes`] 每项按落盘行累计最多 `bytes` 字节，
    ///   [`ReadChunk::Full`] 不分块一次读完。
    /// # 返回值
    /// 条目流：`Forward` 从文件开头按追加顺序、`Backward` 从文件尾部按逆序产出；到达区间边界、
    /// 文件耗尽或达到 `limit` 时结束。读取失败以 `Err` 项给出并结束。
    ///
    /// 本方法没有缺省实现：契约只声明语义，由后端按自己的存储形态逐段读取。branch 形态的会话
    /// （文件首行是分支基线指针）SHALL 返回 `BackendError`：基线要拼接父会话记录，不属于单文件流式读取。
    fn read_events_stream<'a>(
        self: Arc<Self>,
        target: &'a TranscriptTarget,
        params: ReadStreamParams,
        chunk: ReadChunk,
    ) -> BoxEntryStream<'a>;

    /// 耐久性收口，语义同 `TranscriptApi::flush` 的四步协调协议：取消定时器 → 等待在途 drain → 排空写队列 → 等待非队列跟踪操作。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// # 返回值
    /// 达到耐久边界后返回 `Ok(())`；I/O 失败返回 `IoError`，后端内部失败返回 `BackendError`。
    fn flush<'a>(&'a self, session_id: &'a SessionId)
    -> BoxFuture<'a, Result<(), TranscriptError>>;

    /// 把该会话的转录与子代理目录迁移到 `to_working_directory` 对应的项目目录（语义同
    /// `TranscriptApi::relocate_transcript`）。JSONL 后端用 `rename`，跨设备（EXDEV）回退为
    /// 复制 + 删除；未实现迁移的后端沿用缺省实现。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `to_working_directory`：必选，迁移后的会话工作目录。
    /// # 返回值
    /// 成功返回 `Ok(())`；目标位置已有该会话转录返回 `BackendError`，I/O 失败返回 `IoError`。
    /// 缺省实现返回 `Err(BackendError)`，表示该后端不支持迁移。
    fn relocate_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
        to_working_directory: &'a Path,
    ) -> BoxFuture<'a, Result<(), TranscriptError>> {
        let _ = to_working_directory;
        Box::pin(async {
            Err(TranscriptError::BackendError {
                session_id: session_id.as_str().to_owned(),
                reason: "relocate_transcript is not supported".into(),
            })
        })
    }

    /// 删除该会话的转录并失效相关读取缓存，顺序不可换：置删除标记 → 排空在途写队列 → unlink；JSONL 置进程级栅栏集合后 unlink，SQLite 执行 DELETE 事务。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `await_deletion`：必选；`false`（缺省，SDK/HTTP 场景）fire-and-forget 立即返回，不区分会话是否存在；`true`（CLI 单次进程）等待真实删除结果。
    /// # 返回值
    /// `Ok(DeleteReport)`：`unflushed_count` 为删除时尚未刷新落盘的条目数，`awaited` 回显 `await_deletion`；`file_removed` 仅在删除结果得到确认时有值：`await_deletion` 为 `true` 时为 `Some(true)`（已移除）或 `Some(false)`（会话不存在或删除失败），为 `false` 时为 `None` 表示尚未确认。置栅栏、排空或 unlink 失败返回 `Err(IoError)` / `Err(BackendError)`。
    fn delete_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
        await_deletion: bool,
    ) -> BoxFuture<'a, Result<DeleteReport, TranscriptError>>;

    /// 扫描本后端存储的全部转录（全项目扫描，无 `session_id`，按修改时间顺序）并返回文件自身摘要，单文件解析失败时跳过该文件并记录诊断。
    /// # 参数
    /// - `limit`：可选，返回数量上限；`None` 表示全量扫描。
    /// # 返回值
    /// `Ok(Vec<TranscriptSummary>)`（文件大小 / 消息条数 / 首条 prompt / 时间）；单文件解析失败跳过并记录诊断，扫描目录不可读等 I/O 故障返回 `Err(IoError)`。
    fn list_transcripts(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>>;

    /// 扫描本后端存储的子代理会话转录并返回摘要，语义同 [`TranscriptApi::list_sub_transcripts`]。
    /// 缺省实现返回空列表：不支持该形态的后端无需改动。
    fn list_sub_transcripts(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<SubSessionSummary>, TranscriptError>> {
        let _ = limit;
        Box::pin(async { Ok(Vec::new()) })
    }

    /// 以目标会话身份派生一个新转录；缺省返回 `BackendUnavailable`（该后端不支持派生）。
    /// # 参数
    /// - `request`：源会话、目标会话、落盘位置与内容形态。
    /// # 返回值
    /// 同 [`TranscriptApi::fork_transcript`]。
    fn fork_transcript(
        &self,
        request: TranscriptForkRequest,
    ) -> BoxFuture<'_, Result<TranscriptForkReport, TranscriptError>> {
        Box::pin(async move {
            Err(TranscriptError::BackendUnavailable {
                session_id: request.source_session_id.to_string(),
            })
        })
    }

    /// 列出该后端所有带转录的会话 ID（含子代理形态）；缺省返回 `BackendUnavailable`。
    fn list_session_ids(&self) -> BoxFuture<'_, Result<Vec<SessionId>, TranscriptError>> {
        Box::pin(async move {
            Err(TranscriptError::BackendUnavailable {
                session_id: String::new(),
            })
        })
    }

    /// 定位会话主转录文件，只做定位：不创建文件、不采纳既有文件、不改动任何状态。
    ///
    /// 定位顺序与 [`Self::read_events`] 的读路径一致：本后端已登记的会话取登记的路径，否则在
    /// 存储根目录下查找同 ID 的既有文件。两者都没有时，如果给出了 `working_directory`，按
    /// [`Self::create_transcripts`] 的落点规则推导出**将要**落盘的路径并返回（文件此时不存在）。
    /// 非文件形态的后端返回存放该会话转录的文件路径。
    /// 缺省实现返回 `Ok(None)`，表示该后端不提供转录文件位置。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `working_directory`：可选，会话工作目录；只在会话尚未落盘时用于推导路径。
    /// - `parent_session_id`：可选父会话；`Some(parent)` 时子代理会话的落点在父会话目录下，语义同
    ///   [`Self::create_transcripts`]。
    /// # 返回值
    /// `Ok(Some(path))`：转录文件的绝对路径，文件可能尚未创建；`Ok(None)`：该后端上找不到会话转录，
    /// 且没有给出推导路径所需的 `working_directory`。会话 ID 或父会话 ID 非法返回 `BackendError`。
    fn transcript_path<'a>(
        &'a self,
        session_id: &'a SessionId,
        working_directory: Option<&'a Path>,
        parent_session_id: Option<&'a SessionId>,
    ) -> BoxFuture<'a, Result<Option<PathBuf>, TranscriptError>> {
        let _ = (session_id, working_directory, parent_session_id);
        Box::pin(async { Ok(None) })
    }
}

/// 兼容插槽：由外部插件实现，把历史格式或旧存储里的会话接到当前主后端。
///
/// 插槽不承接常规读写，只提供六件事：列出自己持有的会话、列出自己持有的子代理会话、判断能否承接
/// 某个会话、把该会话翻译并生成主后端可正常加载的 v2 会话、在导入成功后把旧数据交接给主后端、
/// 在会话删除时清掉自己持有的旧数据。主后端优先：列表里同一会话以主后端为准，会话路由只在主后端
/// 都不持有该会话时才回退到插槽。
pub trait TranscriptCompatibleBackend: Send + Sync {
    /// 返回插槽类别标识，是 `register_compat_store` 同类去重的主键。
    /// # 返回值
    /// 插槽类别标识；`AlreadyRegistered { backend_kind }` 的取值来源于此。
    fn kind(&self) -> &'static str;

    /// 可选的配置指纹；同类插槽重复注册时，指纹相等视为幂等重注册，语义同
    /// [`TranscriptStoreBackend::config_fingerprint`]。缺省 `None`。
    fn config_fingerprint(&self) -> Option<String> {
        None
    }

    /// 列出本插槽持有的会话转录摘要。
    /// # 参数
    /// - `limit`：可选，返回数量上限；`None` 表示全量。
    /// # 返回值
    /// `Ok(Vec<TranscriptSummary>)`，摘要语义同 [`TranscriptApi::list_transcripts`]；扫描失败返回 `Err`。
    fn list_transcript(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>>;

    /// 列出本插槽持有的子代理会话转录摘要；语义同 [`TranscriptApi::list_sub_transcripts`]。
    /// 不支持子代理会话形态的插槽使用缺省实现返回空列表。
    /// # 参数
    /// - `limit`：可选，返回数量上限；`None` 表示全量。
    /// # 返回值
    /// `Ok(Vec<SubSessionSummary>)`，含父会话 ID 与该会话自己的摘要；扫描失败返回 `Err`。
    fn list_sub_transcripts(
        &self,
        limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<SubSessionSummary>, TranscriptError>> {
        let _ = limit;
        Box::pin(async { Ok(Vec::new()) })
    }

    /// 本插槽能否承接该会话，即持有它的历史并能翻译。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// # 返回值
    /// 能承接返回 `true`，转录层随后调用 [`Self::transcript_translate`] 生成 v2 会话；否则返回 `false`。
    fn is_compatible(&self, session_id: &SessionId) -> BoxFuture<'_, bool>;

    /// 把历史会话翻译成当前版本（v2）会话并写入主后端可加载的位置；转录层只按成功/失败处理，成功后
    /// 把该会话当作正常会话从主后端重新定位并加载，不在转录层重放条目。
    /// # 参数
    /// - `session_id`：必选，目标会话 ID。
    /// - `session_data_dir`：必选，主后端的会话数据根目录（JSONL 为 `{config_home}/projects`）；
    ///   主后端未提供时回退 Core 默认配置。
    /// - `environment`：必选，翻译所需的环境信息（配置根目录、写入端版本、平台、进程当前目录）。
    /// # 返回值
    /// `Ok(())`：已生成主后端可正常加载的 v2 会话；`Err`：未被承接或翻译、生成失败，例如不持有该会话
    /// 返回 `BackendUnavailable`，I/O 失败返回 `IoError`，其余失败返回 `BackendError`。失败时不应留下
    /// 可被主后端当作完整会话加载的半成品。
    fn transcript_translate<'a>(
        &'a self,
        session_id: &'a SessionId,
        session_data_dir: &'a Path,
        environment: &'a TranscriptTranslateEnvironment,
    ) -> BoxFuture<'a, Result<(), TranscriptError>>;

    /// 导入成功后的交接：把本插槽里该会话的旧数据搬进 `directory`，之后本插槽不再持有该会话
    /// （[`Self::is_compatible`] 对它返回 `false`，[`Self::list_transcript`] 不再列出它）。
    /// `directory` 位于主后端的会话数据目录下，会话切换工作目录时随会话目录一起迁移。
    /// # 参数
    /// - `session_id`：必选，刚完成导入的会话 ID。
    /// - `directory`：必选，主后端为旧数据准备好的目录，调用时已存在；插槽应使用自己的文件名或子目录，
    ///   不改动该目录之外的文件。
    /// # 返回值
    /// `Ok(true)`：旧数据已搬走，本插槽不再持有该会话；`Ok(false)`：本插槽不搬运，仍按原样持有该会话，
    /// 转录层继续用列表合并与删除隐藏处理它。搬运失败返回 `IoError`，此时该会话的转录已在主后端上，
    /// 转录层按仍被插槽持有处理。缺省实现返回 `Ok(false)`。
    fn handover_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
        directory: &'a Path,
    ) -> BoxFuture<'a, Result<bool, TranscriptError>> {
        let _ = (session_id, directory);
        Box::pin(async { Ok(false) })
    }

    /// 删除本插槽里该会话的旧数据：会话被删除且本插槽仍持有它时由转录层调用，不经过翻译与导入。
    /// # 参数
    /// - `session_id`：必选，被删除的会话 ID。
    /// # 返回值
    /// `Ok(true)`：本插槽持有该会话且旧数据已清除；`Ok(false)`：本插槽不持有该会话，或无法清除。
    /// 清除失败返回 `IoError`，转录层按仍被持有处理。缺省实现返回 `Ok(false)`。
    fn delete_transcript<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<bool, TranscriptError>> {
        let _ = session_id;
        Box::pin(async { Ok(false) })
    }
}
