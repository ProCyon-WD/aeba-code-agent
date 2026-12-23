//! 跨模块调用上下文。

use super::{
    AgentIdentity, CallMetadata, CancellationToken, IdempotencyKey, PluginId, PluginVersion,
    RequestId, SessionId, SubjectId, TraceId, TurnId, WorkspaceId,
};
use std::{
    fmt,
    num::NonZeroU32,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

/// 实时观测数据没有持久游标，也不参与调用结果或审计。
#[derive(Clone, Copy)]
pub enum TransientUpdate<'a> {
    Token(&'a str),
    ToolProgress {
        operation: &'static str,
        phase: ToolProgressPhase,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolProgressPhase {
    Started,
    Completed,
    ApprovalRequired,
    Denied,
    Failed,
}

impl ToolProgressPhase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Completed => "completed",
            Self::ApprovalRequired => "approval_required",
            Self::Denied => "denied",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone)]
struct TransientSink(Arc<dyn for<'a> Fn(TransientUpdate<'a>) + Send + Sync>);

impl fmt::Debug for TransientSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransientSink").finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub struct CallContext {
    pub request_id: RequestId,
    pub trace_id: TraceId,
    pub deadline: Instant,
    pub cancellation_token: CancellationToken,
    pub subject_id: SubjectId,
    pub workspace_id: Option<WorkspaceId>,
    pub session_id: Option<SessionId>,
    pub turn_id: Option<TurnId>,
    /// 发起本次调用的代理实例身份；非运行内发起、未登记或旧调用为 `None`。
    ///
    /// 它是扁平事实：主会话与父代理都在其中，消费方不需要再走继承结构。
    pub identity: Option<AgentIdentity>,
    pub plugin_id: Option<PluginId>,
    pub plugin_version: Option<PluginVersion>,
    pub idempotency_key: Option<IdempotencyKey>,
    /// Whether this call may move work into the background. The caller sets it
    /// per call; a tool must read it before starting or promoting a background
    /// task, and must not do either when it is `false`.
    pub allow_background: bool,
    /// The agent instance that issued this call, when it was issued by a loop.
    /// The tool runtime uses it with `session_id`, `turn_id` and
    /// `tool_message_id` to address the public events of a running call.
    pub agent_instance_id: Option<String>,
    /// The assistant message that carries this call. Public progress events are
    /// addressed to it; calls without a message do not publish progress.
    pub tool_message_id: Option<String>,
    /// 本次调用所属的运行；由 Agent Runtime 在为运行中的工具调用准备上下文时写入。
    /// 非运行内发起的调用、旧调用方没有设置时为 `None`。它只用于关联，不授予任何权限。
    pub run_id: Option<String>,
    transient_sink: Option<TransientSink>,
    model_call_metadata: CallMetadata,
    model_route_check: Option<ModelRouteCheck>,
    model_retry_after: Option<Arc<OnceLock<Duration>>>,
    model_single_shot: bool,
    model_max_attempts: Option<NonZeroU32>,
}

#[derive(Clone)]
struct ModelRouteCheck(Arc<dyn Fn() -> bool + Send + Sync>);

impl fmt::Debug for ModelRouteCheck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ModelRouteCheck")
    }
}

impl CallContext {
    /// 创建跨模块调用必须携带的最小上下文。
    pub fn new(
        request_id: RequestId,
        trace_id: TraceId,
        deadline: Instant,
        subject_id: SubjectId,
    ) -> Self {
        Self {
            request_id,
            trace_id,
            deadline,
            cancellation_token: CancellationToken::new(),
            subject_id,
            workspace_id: None,
            session_id: None,
            turn_id: None,
            identity: None,
            plugin_id: None,
            plugin_version: None,
            idempotency_key: None,
            allow_background: true,
            agent_instance_id: None,
            tool_message_id: None,
            run_id: None,
            transient_sink: None,
            model_call_metadata: CallMetadata::default(),
            model_route_check: None,
            model_retry_after: None,
            model_single_shot: false,
            model_max_attempts: None,
        }
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancellation_token.is_cancelled()
    }

    pub fn set_model_call_metadata(&mut self, metadata: CallMetadata) {
        self.model_call_metadata = metadata;
    }

    pub fn model_call_metadata(&self) -> &CallMetadata {
        &self.model_call_metadata
    }

    pub fn set_model_route_check(&mut self, check: impl Fn() -> bool + Send + Sync + 'static) {
        self.model_route_check = Some(ModelRouteCheck(Arc::new(check)));
    }

    pub fn model_route_still_current(&self) -> bool {
        self.model_route_check
            .as_ref()
            .is_some_and(|check| (check.0)())
    }

    pub fn capture_model_retry_after(&mut self) -> Arc<OnceLock<Duration>> {
        let value = Arc::new(OnceLock::new());
        self.model_retry_after = Some(value.clone());
        value
    }

    pub fn report_model_retry_after(&self, wait: Duration) {
        if let Some(value) = &self.model_retry_after {
            let _ = value.set(wait);
        }
    }

    pub fn enforce_model_single_shot(&mut self) {
        self.model_single_shot = true;
    }

    pub fn model_single_shot(&self) -> bool {
        self.model_single_shot
    }

    pub fn set_model_max_attempts(&mut self, max_attempts: NonZeroU32) {
        self.model_max_attempts = Some(max_attempts);
    }

    pub fn model_max_attempts(&self) -> Option<NonZeroU32> {
        self.model_max_attempts
    }

    /// 应用只在持有已授权的 Turn 执行租约时绑定实时观察器。
    pub fn set_transient_sink(
        &mut self,
        sink: impl for<'a> Fn(TransientUpdate<'a>) + Send + Sync + 'static,
    ) {
        self.transient_sink = Some(TransientSink(Arc::new(sink)));
    }

    /// 在原实时观察器之前报告该次调用的首个可见正文片段，不传递正文。
    pub fn observe_first_token(&mut self, observe: impl Fn() + Send + Sync + 'static) {
        let previous = self.transient_sink.take();
        let first = OnceLock::new();
        self.set_transient_sink(move |update| {
            if matches!(update, TransientUpdate::Token(_)) {
                first.get_or_init(&observe);
            }
            if let Some(sink) = &previous {
                (sink.0)(update);
            }
        });
    }

    /// 仅发送已验证的模型纯文本增量。观察器不能影响 Provider 的结果。
    pub fn emit_token(&self, text: &str) {
        if !text.is_empty() {
            self.emit_transient(TransientUpdate::Token(text));
        }
    }

    pub fn emit_tool_progress(&self, operation: &'static str, phase: ToolProgressPhase) {
        self.emit_transient(TransientUpdate::ToolProgress { operation, phase });
    }

    fn emit_transient(&self, update: TransientUpdate<'_>) {
        if !self.is_cancelled()
            && Instant::now() < self.deadline
            && let Some(sink) = &self.transient_sink
        {
            (sink.0)(update);
        }
    }
}
