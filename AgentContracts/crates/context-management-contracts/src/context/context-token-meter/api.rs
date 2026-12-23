//! context-token-meter 的业务 trait 接口。

use crate::SessionId;
use crate::context::context_token_meter::{
    CategoryOpts, ContextWindowLimits, CountTokensError, MeterError, NormalizedTokenUsage,
    TokenCategory, TokenDetails, TokenEstimate,
};
use crate::session::{AttachmentMessage, Message};
use core_contracts::ModelRef;
use model_access_contracts::inference::ToolSchema;

pub type TextEstimator<'a> = dyn Fn(&str) -> Result<TokenEstimate, MeterError> + Send + Sync + 'a;

/// 按附件类型注册的 token 估算器，经 `ContextTokenMeterApi::register_attachment_estimate` 登记。
pub trait AttachmentEstimator: Send + Sync {
    /// 估算单个附件的 token，文本部分经 `text_estimator` 计量以与全局口径一致。
    /// # 参数
    /// - `attachment`：待估算的附件消息，`content` 为该提供方类型的元数据。
    /// - `text_estimator`：文本 token 估算函数，用于估算附件内的文本内容。
    /// # 返回值
    /// 估算结果：`tokens` 为预估 token 数，`estimator_id` 为专属注册项标识；无法估算时返回 `EstimateFailed`。
    fn estimate(
        &self,
        attachment: &AttachmentMessage,
        text_estimator: &TextEstimator<'_>,
    ) -> Result<TokenEstimate, MeterError>;
}

/// context-token-meter 的业务接口，提供请求 token 估算、实际用量读取与上下文窗口查询。
pub trait ContextTokenMeterApi: Send + Sync {
    /// 上下文 token 获取统一入口：从 `messages` 尾部回溯最近一次真实 API usage 作锚点，锚点后的追加消息走本地字符粗估，返回两者之和；阈值检查（autocompact、session memory 初始化等）必须使用本入口，禁止累计计数或仅输出侧计数。
    /// 回溯时跳过零值与合成占位消息，同一响应的并行拆分记录回溯到首个兄弟记录，遇 compact boundary 或无可用 usage 则对全量消息本地粗估；估算链前后分别发布 `pre/context-usage` / `post/context-usage` waterfall hook。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `messages`：当前会话消息序列，可含 compact boundary 与锚点后追加的消息。
    /// - `tools`：当前请求的工具清单。
    /// - `model`：目标模型 ID，用于锚点后追加消息的本地词表选择。
    /// - `input_only`：`true` 时仅统计输入侧 token（锚点 base = input + cache_creation + cache_read），`false` 时含输出 token。
    /// # 返回值
    /// `Ok`：当前上下文窗口 token 总量，优先取 API usage 锚点 + 追加消息粗估，缺失时回退全量本地粗估；`pre/context-usage` 订阅方返回 `Abort` 时为 0，任一阶段订阅方返回 `Final` 时以订阅方的 `total_tokens` 为准。`Err(MeterError::EstimateFailed)`：估算链路不可用。
    fn get_token(
        &self,
        session_id: &SessionId,
        messages: &[Message],
        tools: &[ToolSchema],
        model: &ModelRef,
        input_only: bool,
    ) -> Result<u64, MeterError>;

    /// 估算一段纯文本的 token（系统提示词、静态段等没有消息载体的文本）。
    /// 本接口只做计量，不承担命令编排。
    /// # 参数
    /// - `text`：待计量的文本。
    /// - `model`：目标模型 ID，用于选择该模型族的本地词表；无词表时回退采样加权粗估。
    fn estimate_text(&self, text: &str, model: &ModelRef) -> Result<u64, MeterError>;

    /// 估算一组消息的 token：消息头、文本块、工具调用/结果与附件的负载。
    /// # 参数
    /// - `messages`：待计量的消息序列。
    /// - `model`：目标模型 ID，用于选择该模型族的本地词表。
    fn estimate_messages(&self, messages: &[Message], model: &ModelRef) -> Result<u64, MeterError>;

    /// 估算工具定义的 token。
    /// # 参数
    /// - `tools`：工具清单。
    /// - `model`：目标模型 ID，用于选择该模型族的本地词表。
    fn estimate_tools(&self, tools: &[ToolSchema], model: &ModelRef) -> Result<u64, MeterError>;

    /// 按附件类型估算单个附件的 token：命中注册表走专属估算，未注册类型走通用文本估算。
    /// # 参数
    /// - `attachment`：待估算的附件。
    /// - `model`：目标模型 ID，用于选择该模型族的本地词表。
    fn estimate_attachment(
        &self,
        attachment: &AttachmentMessage,
        model: &ModelRef,
    ) -> Result<TokenEstimate, MeterError>;

    /// 仅从消息历史读取最近一次有效 API usage，不做追加消息的增量估算。
    /// 从 `messages` 尾部回溯最近一条携带真实 usage 的助手消息：跳过零值 usage（流式未完成）继续向上回溯，排除合成占位消息与 API 错误消息，遇 compact boundary 停止回溯。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `messages`：当前会话消息序列，用于定位最近的模型响应。
    /// # 返回值
    /// `Ok(Some(..))`：最近一次有效 API 响应记录的用量；`Ok(None)`：无有效锚点（流式未完成、刚恢复或压缩边界后无新响应）；`Err(MeterError::EstimateFailed)`：消息历史不可读。
    fn get_last_api_usage(
        &self,
        session_id: &SessionId,
        messages: &[Message],
    ) -> Result<Option<NormalizedTokenUsage>, MeterError>;

    /// 读取模型在该会话下的有效上下文窗口。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `model`：目标模型 ID。
    /// # 返回值
    /// `Ok`：上下文窗口限制，含窗口大小、最大输入与最大输出 token 数；`Err(MeterError::EstimateFailed)`：模型未知或窗口配置不可用。
    fn get_effective_context_window_size(
        &self,
        session_id: &SessionId,
        model: &ModelRef,
    ) -> Result<ContextWindowLimits, MeterError>;

    /// 按附件类型注册专属 token 预估器：进程级注册（插件 inject 阶段或初始化期调用，非 per-session），`attachment_type` 为去重主键，重复注册不做静默覆盖。
    /// 注册后消息级粗估按附件类型查注册表，命中走专属预估，未注册类型仍走 common 通用粗估链兜底（注册是增强不是替换）；image / document 为内置注册项（保守常量 2000）。
    /// # 参数
    /// - `attachment_type`：附件类型标识，对应 `AttachmentType`。
    /// - `estimator`：该类型的专属预估器。
    /// # 返回值
    /// 成功返回 `Ok(())`；同一类型已注册时返回 `AlreadyRegistered`，先注册项保持不变。
    fn register_attachment_estimate(
        &self,
        attachment_type: &str,
        estimator: Box<dyn AttachmentEstimator>,
    ) -> Result<(), MeterError>;

    /// 按分类读取 token 统计（`/context` 报告的分类项，设计 §2008-2036）：分类的提供方在计量域内，
    /// 记忆文件、skill、自定义 agent 等分类由 meter 从各自数据源汇总，调用方不自行推算。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `category`：分类项，见 [`TokenCategory`]。
    /// - `opts`：分类计量的组装选项（模型、工具清单与会话工作目录）。
    /// # 返回值
    /// `Ok`：该分类的 token 数；`Err(MeterError::EstimateFailed)`：该分类的提供方不可用或计量失败，
    /// 调用方按 0 记录并留痕。
    fn get_token_category(
        &self,
        session_id: &SessionId,
        category: TokenCategory,
        opts: &CategoryOpts,
    ) -> Result<u64, MeterError>;

    /// 读取 `/context` 报告透出的明细列表（记忆文件 / MCP 工具 / 自定义 agent / skill，设计 §2008-2036）。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// - `model`：目标模型 ID，与分类计量同口径。
    /// # 返回值
    /// `Ok`：四类明细，无对应数据源时返回空列表；`Err(MeterError::EstimateFailed)`：明细数据源不可用，
    /// 调用方按空明细记录并留痕。
    fn get_token_details(
        &self,
        session_id: &SessionId,
        model: &ModelRef,
    ) -> Result<TokenDetails, MeterError>;

    /// countTokens API 精确计数的域内消费包装入口（API 本体属 llm 域）：只做计量，不做估算。
    /// # 参数
    /// - `session_id`：目标会话 ID，用于按会话上下文做请求序列化适配。
    /// - `messages`：待计数的消息序列。
    /// - `tools`：本次请求的工具清单；`None` 表示不计工具定义。
    /// # 返回值
    /// `Ok`：API 返回的精确 token 数；`Err(CountTokensError)`：保留失败原因（API 不可用 / Vertex 异常 / 网络错误），消费方自行降级。
    fn count_tokens_via_api(
        &self,
        session_id: &SessionId,
        messages: &[Message],
        tools: Option<&[ToolSchema]>,
    ) -> Result<u64, CountTokensError>;
}
