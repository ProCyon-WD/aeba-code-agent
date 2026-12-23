//! context 的业务 trait 接口。

use crate::BoxFuture;
use crate::SessionId;
use crate::context::NormalizedTokenUsage;
use crate::context::QuerySource;
use crate::context::{
    ContextCommandArgs, ContextContext, ContextData, RequestContext, RequestContextOption,
    ViewError,
};
use crate::session::MessageRevision;
use core_contracts::ModelRef;

/// context 的会话级接口，管理会话上下文访问句柄的生命周期。
pub trait ContextApi: ContextContextApi {
    /// 创建此会话的上下文访问句柄：按 `session_id` 调用 session 插件创建会话，合法调用方为 agentloop（会话启动时经本入口创建）。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 创建成功返回上下文访问句柄，含 context 插件的上下文状态（分段缓存会话作用域、缓存安全参数等）与 session 插件创建的会话上下文；会话已存在返回 `SessionAlreadyExists`，内部失败返回 `Internal`。
    fn create_session_context<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<ContextContext, ViewError>>;

    /// 读取已创建的上下文访问句柄。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 已创建的上下文访问句柄；未创建时返回 `None`。读取失败时返回 `ViewError`。
    fn get_session_context<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<Option<ContextContext>, ViewError>>;

    /// 释放此会话的上下文。重复删除可成功。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 成功返回 `Ok(())`；释放失败时返回 `ViewError`。
    fn delete_session_context<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<(), ViewError>>;
}

/// 按会话修订读取请求快照、用量与上下文分析的接口。
pub trait ContextContextApi: Send + Sync {
    /// 组装完整请求上下文：先读取会话消息与工具清单，发布 `pre/context` 让订阅方改写装配输入
    /// 或直接返回上下文；再按（可能改写后的）输入组装，应用调用方的请求级覆盖项，最后发布
    /// `post/context` 让订阅方经 `Final` 覆盖系统提示、追加附件或覆写工具清单。
    ///
    /// 系统提示按固定替换链求值：`context-prompt` 的组装结果是基线，[`Self::set_system_prompt`] 登记的非空替换整体取代基线，[`Self::append_system_prompt`] 登记的非空追加段再追加在末尾；两个登记项互相独立，均未登记时基线原样返回。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `revision`：目标消息修订；`None` 时取会话当前最新修订。
    /// - `model`：本次请求使用的模型，贯穿 pre/post payload 与工具清单查询。
    /// - `query_source`：本次请求的来源标签（主线程 / 子代理 / compact 等），贯穿 pre/post payload。
    /// - `option`：仅对当次请求生效的覆盖项；`None` 时按默认组装，不登记任何状态。
    /// # 返回值
    /// 请求快照，含会话 ID、修订、模型、系统提示段、有效消息与工具清单；会话不存在返回 `SessionNotFound`，修订不可解析返回 `InvalidRevision`，内部视图构建失败返回 `Internal`。
    fn get_request_context<'a>(
        &'a self,
        session_id: &'a SessionId,
        revision: Option<MessageRevision>,
        model: ModelRef,
        query_source: QuerySource,
        option: Option<RequestContextOption>,
    ) -> BoxFuture<'a, Result<RequestContext, ViewError>>;

    /// 读取指定会话修订中最近一次模型响应记录的用量。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `revision`：目标修订；`None` 时取会话的最新修订。
    /// # 返回值
    /// 最近一次模型响应的用量；该修订尚无模型响应时返回 `None`。读取失败时返回 `ViewError`。
    fn get_usage<'a>(
        &'a self,
        session_id: &'a SessionId,
        revision: Option<MessageRevision>,
    ) -> BoxFuture<'a, Result<Option<NormalizedTokenUsage>, ViewError>>;

    /// 对指定修订做 /context 深度统计：系统提示词 / 工具定义 / 记忆文件 / 技能四分类与消息分项并行计量，fail-open——任一分类统计失败回退本地粗估，不阻塞整体报告。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `revision`：目标修订；`None` 时取会话的最新修订。
    /// - `model`：参与计量的模型，用于解析有效上下文窗口。
    /// # 返回值
    /// `ContextData`：分类列表（系统提示词 / 工具 / 记忆 / 技能 / 消息等）、总量、窗口上限、占比、自动压缩阈值与开关、消息分项、API 用量，以及记忆文件 / MCP 工具 / 自定义 agent / 技能明细。会话或修订定位失败返回 `ViewError`。
    fn analyze_context<'a>(
        &'a self,
        session_id: &'a SessionId,
        revision: Option<MessageRevision>,
        model: ModelRef,
    ) -> BoxFuture<'a, Result<ContextData, ViewError>>;

    /// `/context` 命令入口：命令注册、参数解析与总体编排归 context 插件；计量数字由
    /// context-token-meter 提供。命令本身无参数，分析结果与 [`Self::analyze_context`] 一致。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `args`：已解析的命令参数。
    /// - `model`：参与计量的模型。
    /// # 返回值
    /// `/context` 报告；会话不存在或统计失败时返回 `ViewError`。
    fn run_context_command<'a>(
        &'a self,
        session_id: &'a SessionId,
        args: ContextCommandArgs,
        model: ModelRef,
    ) -> BoxFuture<'a, Result<ContextData, ViewError>>;

    /// 设置会话级系统提示词替换：非空时取代 `context-prompt` 组装出的全部系统提示段，
    /// 由后续 `get_request_context` 生效；`None`（含空白文本）清除替换，回到默认组装。
    ///
    /// 替换链只影响系统提示，不改动会话消息与工具清单；已写入会话的历史不会被改写。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `system_prompt`：替换用的系统提示词正文；`None` 表示清除。
    /// # 返回值
    /// 成功返回 `Ok(())`；会话不存在返回 `SessionNotFound`，内部失败返回 `Internal`。
    fn set_system_prompt<'a>(
        &'a self,
        session_id: &'a SessionId,
        system_prompt: Option<String>,
    ) -> BoxFuture<'a, Result<(), ViewError>>;

    /// 设置会话级系统提示词追加段：非空时追加在 `context-prompt` 组装出的系统提示段之后，
    /// 与 [`Self::set_system_prompt`] 的替换互相独立；`None`（含空白文本）清除追加。
    ///
    /// 追加只影响系统提示，不改动会话消息与工具清单；已写入会话的历史不会被改写。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `append_system_prompt`：追加的系统提示词正文；`None` 表示清除。
    /// # 返回值
    /// 成功返回 `Ok(())`；会话不存在返回 `SessionNotFound`，内部失败返回 `Internal`。
    fn append_system_prompt<'a>(
        &'a self,
        session_id: &'a SessionId,
        append_system_prompt: Option<String>,
    ) -> BoxFuture<'a, Result<(), ViewError>>;
}
