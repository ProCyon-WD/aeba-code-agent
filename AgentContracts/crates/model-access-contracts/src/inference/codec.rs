//! Protocol and transport contracts used by the host-owned model runtime.

use super::{
    AdapterCall, BlockHeader, CallControls, CallFailure, CancellationToken, Chunk,
    ModelCapabilities, ProtocolFeatures,
};
use futures_core::Stream;
use std::{future::Future, pin::Pin, sync::Arc, time::Duration};

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProtocolProfile {
    pub name: String,
}

impl ProtocolProfile {
    pub fn named(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    pub fn openai_chat() -> Self {
        Self::named("openai-chat")
    }

    pub fn openai_responses() -> Self {
        Self::named("openai-responses")
    }

    pub fn from_config(value: &str) -> Self {
        match value {
            "openai" => Self::openai_chat(),
            _ => Self::named(value),
        }
    }
}

#[must_use = "keep the registration handle for as long as this codec should be available"]
pub struct CodecHandle {
    unregister: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl CodecHandle {
    pub fn new(unregister: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self {
            unregister: Some(Box::new(unregister)),
        }
    }
}

impl Drop for CodecHandle {
    fn drop(&mut self) {
        if let Some(unregister) = self.unregister.take() {
            unregister();
        }
    }
}

pub trait ProtocolCodec: Send + Sync {
    fn profile(&self) -> &ProtocolProfile;
    fn protocol_features(&self) -> ProtocolFeatures;
    fn encode(
        &self,
        call: &AdapterCall,
        context: &EncodeContext,
    ) -> Result<EncodedRequest, CallFailure>;
    fn decode_structured(
        &self,
        frames: FrameStream,
        context: &DecodeContext,
    ) -> AdapterChunkStream {
        self.decode(frames, context)
    }

    fn decode(&self, frames: FrameStream, context: &DecodeContext) -> AdapterChunkStream;
    fn normalize_error(&self, raw: RawUpstreamError) -> AttemptFailure;

    fn classify_first_frame(&self, _frame: &Frame) -> FirstFrameClass {
        FirstFrameClass::Normal
    }
}

pub type TransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<FrameStream, SendFailure>> + Send + 'a>>;

pub trait Transport: Send + Sync {
    fn send<'a>(
        &'a self,
        request: EncodedRequest,
        timers: &'a TimerSet,
        signal: &'a CancellationToken,
    ) -> TransportFuture<'a>;
}

pub enum SendFailure {
    Raw(RawUpstreamError),
    Normalized(AttemptFailure),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum HttpMethod {
    Post,
    Get,
    Delete,
}

pub struct EncodedRequest {
    pub method: HttpMethod,
    pub endpoint: Endpoint,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub streaming: bool,
    pub applied: Vec<ControlKey>,
    pub degraded: Vec<DegradedControl>,
    pub queue_eligible: bool,
}

pub struct Endpoint {
    pub path: String,
    pub query: Option<String>,
}

pub struct EncodeContext {
    pub model: String,
    pub capabilities: Arc<ModelCapabilities>,
    pub controls: CallControls,
    /// 运行时为本次出站请求解析出的输出 token 上限，包含路由默认值及预算限制。
    pub max_output_tokens: Option<u32>,
}

pub struct DecodeContext {
    pub streaming: bool,
    pub capabilities: Arc<ModelCapabilities>,
    pub header: BlockHeader,
    pub signal: CancellationToken,
    pub transport: Arc<dyn Transport>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimerSet {
    pub connect: Duration,
    pub first_token: Duration,
    pub stream_idle: Duration,
    pub end_to_end: Duration,
}

pub struct Frame {
    pub event: Option<String>,
    pub data: Vec<u8>,
}

pub struct FrameStream {
    pub status_code: Option<u16>,
    pub frames: Pin<Box<dyn Stream<Item = Result<Frame, RawUpstreamError>> + Send>>,
}

#[derive(Default)]
pub struct RawUpstreamError {
    /// Typed evidence captured before the HTTP body error is erased.
    pub diagnostics: Option<core_contracts::ModelFailureDiagnostics>,
    pub status_code: Option<u16>,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub transport_error: Option<String>,
    pub timeout_stage: Option<TimeoutStage>,
}

pub type AdapterChunkStream = Pin<Box<dyn Stream<Item = Result<Chunk, AttemptFailure>> + Send>>;

#[derive(Debug)]
pub struct AttemptFailure {
    pub terminal: CallFailure,
    pub advice: RetryAdvice,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RetryAdvice {
    pub timeout_stage: Option<TimeoutStage>,
    pub not_found: Option<NotFoundKind>,
    pub credential_recovery_available: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeoutStage {
    Connect,
    FirstToken,
    Idle,
    EndToEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotFoundKind {
    Model,
    Endpoint,
    Unknown,
}

#[non_exhaustive]
pub enum FirstFrameClass {
    Normal,
    Failure(AttemptFailure),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ControlKey {
    Thinking,
    EffortValue,
    MaxOutputTokensOverride,
    EnablePromptCaching,
    SkipCacheWrite,
    ToolChoice,
    OutputFormat,
    Speed,
    Transport,
}

pub struct DegradedControl {
    pub control: ControlKey,
    pub reason: String,
}

/// A route-scoped mapping hook. Only the protocol error code is exposed,
/// never the body, message text or transport credentials.
pub trait ProviderErrorMapper: Send + Sync {
    fn map_error(
        &self,
        status: Option<u16>,
        code: &str,
    ) -> Option<core_contracts::ModelFailureDetail>;
}
