//! 进程内模型 API。运行时根据宿主提供的调用身份处理模型路由和分发策略。
//!
//! 先用 [`LlmRuntimeApi::prepare_call`] 绑定路由并传入生成控制项，再将 [`AdapterCall`] 传给
//! [`PreparedCall::stream`] 读取增量，或传给 [`PreparedCall::complete`] 获取终态结果。
//! 同一个准备句柄只能分发一次。

use core_contracts::ErrorCategory;
pub use core_contracts::{
    CacheTtl, CancellationToken, MediaType, Modality, ModelCapabilities, ModelRef, ModelUsage,
    ProtocolFeatures, ThinkingSupport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{future::Future, num::NonZeroU32, pin::Pin, sync::Arc};

mod codec;
pub use codec::*;

pub use core_contracts::structured_model::*;

/// 路由的协议档尚未注册编解码器时返回的不可用错误码。
pub const PROTOCOL_PROFILE_UNREGISTERED: &str = "PROTOCOL_PROFILE_UNREGISTERED";

/// 可跨线程传递的运行时 Future，返回结果值或 [`CoreError`]。
pub type RuntimeFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, CoreError>> + Send + 'a>>;

/// 在宿主提供的路由、身份和权限作用域内执行模型操作。
pub trait LlmRuntimeApi: Send + Sync {
    /// 绑定模型路由并准备一次逻辑推理调用。准备阶段不触发出站分发。
    ///
    /// `options` 为 `None` 时，使用调用作用域已绑定的模型，或使用运行时在该作用域
    /// 内的默认选模结果。[`PrepareCallOptions`] 可指定目标模型和调用控制项。
    /// `signal` 为 `None` 时省略附加取消令牌，出站分发仍受宿主的取消机制和必填的
    /// [`AdapterCall::signal`] 控制。
    ///
    /// 准备成功后返回 [`PreparedCall`]，其中包含选定模型的元数据和重试提示。
    /// 依赖实际 [`AdapterCall`] 的消息、模态和请求大小校验在分发时执行。
    ///
    /// # 错误
    ///
    /// 目标或配置无效、路由或编解码器不可用，以及宿主拒绝、取消或准备超时时，返回
    /// [`CoreError`]。出站分发失败由准备句柄以 [`CallFailure`] 返回。
    fn prepare_call(
        &self,
        options: Option<PrepareCallOptions>,
        signal: Option<CancellationToken>,
    ) -> RuntimeFuture<'_, PreparedCall>;

    /// 查询解析后模型声明的上下文窗口和已知的输入、输出上限，无需发起推理。
    ///
    /// `target` 为 `None` 时使用调用作用域的选模结果。总窗口缺失或为零时返回
    /// [`CoreError::Unavailable`]。独立的输入或输出上限缺失或为零时，对应字段为
    /// `None`。运行时不根据模型名称或其他上限推算缺失值。
    fn model_context_window(
        &self,
        target: Option<ModelTargetOptions>,
    ) -> RuntimeFuture<'_, ModelContextWindow>;

    /// 为指定的协议档注册编解码器，并返回注册句柄。
    ///
    /// 注册功能不可用，或协议档无效、重复时，运行时可拒绝注册。
    fn register_codec(
        &self,
        profile: ProtocolProfile,
        codec: Arc<dyn ProtocolCodec>,
    ) -> Result<CodecHandle, CoreError>;
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
/// 模型出站分发前，解析目标或准备运行时操作时发生的错误。
pub enum CoreError {
    #[error("model unavailable ({code})")]
    Unavailable { code: &'static str },
    #[error("invalid model configuration")]
    InvalidConfig,
    #[error("duplicate route or protocol profile")]
    DuplicateRoute,
    #[error("model call cancelled")]
    Cancelled,
    #[error("model call timed out")]
    Timeout,
    #[error("model call not permitted")]
    PermissionDenied,
}

impl From<ErrorCategory> for CoreError {
    fn from(error: ErrorCategory) -> Self {
        match error {
            ErrorCategory::Validation | ErrorCategory::Conflict => Self::InvalidConfig,
            ErrorCategory::PermissionDenied => Self::PermissionDenied,
            ErrorCategory::Cancelled => Self::Cancelled,
            ErrorCategory::Timeout => Self::Timeout,
            _ => Self::Unavailable {
                code: "MODEL_UNAVAILABLE",
            },
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
/// 在调用方的路由作用域内解析模型时可用的标识。
pub struct ModelTargetOptions {
    /// Provider ID。与 `model_id` 同时提供时，可区分不同 Provider 下的同名模型。
    /// 仅提供 `route` 时，必须与调用作用域默认模型的 Provider ID 一致。
    pub route: Option<String>,
    /// 可选的模型 ID。未提供 `route` 时，显式指定的模型 ID 在作用域内必须唯一。
    pub model_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
/// 准备阶段确定的可选目标和推理控制项。
pub struct PrepareCallOptions {
    /// 显式目标。省略时使用作用域的正常选模结果。
    pub target: Option<ModelTargetOptions>,
    /// 请求的调用控制项。省略时使用默认值。
    pub controls: Option<CallControls>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// 解析后模型声明的上下文窗口和独立的输入、输出上限，单位均为 token。
pub struct ModelContextWindow {
    /// 窗口所属的模型。
    pub model: ModelRef,
    /// 必须已知且大于零的总上下文窗口。
    pub context_window: u32,
    /// 模型声明的独立输入上限。缺失或为零时返回 `None`。
    pub max_input_tokens: Option<u32>,
    /// 模型声明的独立输出上限。缺失或为零时返回 `None`。
    pub max_output_tokens: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// 准备句柄所绑定模型的身份和声明能力。
pub struct ModelInfo {
    /// 解析后的接入标识和模型标识。
    pub model: ModelRef,
    /// 绑定模型声明的能力。
    pub capabilities: ModelCapabilities,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// 分发前可读取的路由重试信息。
pub struct RetryHint {
    /// 路由声明的上游尝试次数上限，含首次尝试。
    /// 宿主策略或单次调用预算可进一步收紧此上限。
    pub max_attempts: NonZeroU32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
/// 请求的推理控制项，支持范围由选定的路由和编解码器决定。
/// `None` 使用模型默认值，`Some` 为本次调用显式指定的值。
pub struct CallControls {
    /// 可选的采样温度。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// 可选的核采样阈值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// 可选的停止序列，命中任意一个即停止生成。路由须支持此选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
    /// 可选的思考模式及其 token 预算，视路由支持情况而定。
    pub thinking: Option<ThinkingConfig>,
    /// 可选的接入专用推理强度值。
    pub effort_value: Option<EffortValue>,
    /// 可选的输出 token 上限，受运行时上限约束。
    pub max_output_tokens_override: Option<u32>,
    /// 在路由支持时请求使用提示缓存，未配置时默认为 `false`。
    pub enable_prompt_caching: Option<bool>,
    /// 在适配器支持时请求跳过写入缓存，未配置时默认为 `false`。
    pub skip_cache_write: Option<bool>,
    /// 工具选择方式，默认为 `None`。显式指定时，路由须能兑现所选策略。
    pub tool_choice: Option<ToolChoice>,
    /// 可选的结构化输出格式。显式指定时，路由须支持所选格式。
    pub output_format: Option<JsonFormat>,
    /// 可选的快速模式。
    pub speed: Option<FastMode>,
    /// 上游传输方式偏好，未配置时自动选择。
    pub transport: Option<TransportPreference>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
/// 上游协议的传输方式偏好。准备句柄的两个调用入口共用同一套标准化分块流。
pub enum TransportPreference {
    #[default]
    Auto,
    Stream,
    NonStream,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[non_exhaustive]
pub enum ThinkingConfig {
    Adaptive,
    Enabled { budget_tokens: u32 },
    Disabled,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct EffortValue(pub String);

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct JsonFormat(pub Value);

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FastMode {
    Fast,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[non_exhaustive]
pub enum ToolChoice {
    Auto {
        disable_parallel_tool_use: Option<bool>,
    },
    Any {
        disable_parallel_tool_use: Option<bool>,
    },
    Tool {
        name: String,
        disable_parallel_tool_use: Option<bool>,
    },
    None,
}

/// 准备句柄的执行端口，由模型运行时实现。
pub trait PreparedCallBackend: Send + Sync + 'static {
    fn stream(&self, input: AdapterCall) -> ChunkStream;
    fn complete(&self, input: AdapterCall) -> PreparedCompletion<'_>;
}

pub type PreparedCompletion<'a> =
    Pin<Box<dyn Future<Output = Result<ModelReply, CallFailure>> + Send + 'a>>;

/// 已绑定的模型路由。所有分发入口共用一次分发机会。
pub struct PreparedCall {
    /// 解析后的模型身份和声明能力。
    pub model_info: ModelInfo,
    /// 本次逻辑分发的重试策略提示。上游重试由运行时管理。
    pub retry_policy: RetryHint,
    /// 宿主能在准备阶段确定时提供的可选请求指纹。
    pub request_fingerprint: Option<String>,
    backend: Box<dyn PreparedCallBackend>,
}

impl PreparedCall {
    /// 将已解析的模型元数据与运行时提供的同一分发端口绑定。
    pub fn new(
        model_info: ModelInfo,
        retry_policy: RetryHint,
        request_fingerprint: Option<String>,
        backend: impl PreparedCallBackend,
    ) -> Self {
        Self {
            model_info,
            retry_policy,
            request_fingerprint,
            backend: Box::new(backend),
        }
    }

    /// 占用单次分发机会，并返回按需轮询的标准化 [`Chunk`] 流。
    ///
    /// 使用准备阶段绑定的生成控制项。首次轮询先检查令牌，
    /// 再调用运行时的分发闭包。首次轮询前丢弃该流，分发机会仍已被占用。
    ///
    /// 流在首个 [`Chunk::Finish`] 结束，终态为 [`ModelReply`] 或 [`CallFailure`]。
    /// 源流在终态之前结束时，补发截断失败终态。任一入口已占用分发机会时，
    /// 流返回错误码为 [`INVALID_PREPARED_CALL`] 的失败终态。
    /// 运行时的内部重试归属同一次分发。
    pub fn stream(&self, input: AdapterCall) -> ChunkStream {
        self.backend.stream(input)
    }

    /// 沿用 [`Self::stream`] 的分发过程，只返回终态结果。
    ///
    /// 传入完整的 [`AdapterCall`]。轮询 Future 时占用同一个分发机会，并在内部消费
    /// 中间分块。调用成功时，[`ModelReply`] 包含最终内容、用量和停止原因。
    ///
    /// # 错误
    ///
    /// 调用失败时返回终态 [`CallFailure`]，其中可包含已知用量。重复使用准备句柄会
    /// 返回错误码为 [`INVALID_PREPARED_CALL`] 的失败。发起新的逻辑调用须重新准备。
    pub async fn complete(&self, input: AdapterCall) -> Result<ModelReply, CallFailure> {
        self.backend.complete(input).await
    }
}
