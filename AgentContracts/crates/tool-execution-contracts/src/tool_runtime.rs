//! Tool L0 registration, discovery and invocation contracts.
//!
//! Every access path receives the same immutable [`ToolAccessPolicy`]. Routes
//! express registration inheritance, never caller roles. Registrations declare
//! generic required capabilities; trusted assembly decides their meaning.

use crate::{ToolAccessError, ToolAccessPolicy, ToolCapability, ToolEnvironmentContribution};
use core_contracts::{CallContext, ToolCallId};
use serde_json::Value;
use std::{fmt, future::Future, pin::Pin, sync::Arc};

mod registry;
pub use registry::*;
mod invocation;
pub use invocation::*;
mod guard;
mod policy;
pub use guard::*;
pub use policy::*;
mod origin;
pub use origin::*;
mod ask;
pub use ask::*;
mod after;
pub use after::*;
mod progress;
pub use progress::*;
mod output;
pub use output::*;
mod execution;
pub use execution::*;

/// Stable, normalized name used by registration, model schemas and calls.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ToolName(String);

impl ToolName {
    pub const MAX_LEN: usize = 128;

    pub fn new(value: impl Into<String>) -> Result<Self, ToolRuntimeError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > Self::MAX_LEN
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "tool name must be 1..=128 ASCII letters, digits, '_', '-' or '.'".into(),
            });
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToolName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolCall {
    pub call_id: ToolCallId,
    pub name: ToolName,
    pub arguments: Value,
}

/// The trusted runtime supplies caller identity separately from model arguments.
///
/// A context is either resolved, carrying the [`ToolAccessPolicy`] the caller built,
/// or unresolved, deferring that decision to the Runtime that admits the call.
/// The Runtime resolves an unresolved context at `prepare` admission, before any
/// handler, hook or policy evaluation can observe it.
#[derive(Clone, Debug)]
pub struct ToolCallContext {
    request: CallContext,
    access: Option<ToolAccessPolicy>,
    environment: ToolEnvironmentContribution,
}

impl ToolCallContext {
    pub fn new(request: CallContext, access: ToolAccessPolicy) -> Result<Self, ToolRuntimeError> {
        if request.session_id.as_ref() != Some(access.caller().session_id()) {
            return Err(ToolAccessError::SessionMismatch.into());
        }
        Ok(Self {
            request,
            access: Some(access),
            environment: ToolEnvironmentContribution::new(),
        })
    }
    /// Build a context whose access policy the Runtime resolves at admission.
    ///
    /// The request must carry a session: the Runtime keys deferred policies by
    /// session (and agent instance when the request has one). A request without
    /// a session cannot be matched to any policy and is rejected.
    pub fn unresolved(request: CallContext) -> Result<Self, ToolRuntimeError> {
        if request.session_id.is_none() {
            return Err(ToolAccessError::InvalidIdentity.into());
        }
        Ok(Self {
            request,
            access: None,
            environment: ToolEnvironmentContribution::new(),
        })
    }
    /// Attach the policy the Runtime resolved for this call.
    pub fn with_access(mut self, access: ToolAccessPolicy) -> Self {
        self.access = Some(access);
        self
    }
    pub fn request(&self) -> &CallContext {
        &self.request
    }
    /// The policy of a resolved context.
    ///
    /// Handlers, hooks and execution bindings only ever observe contexts the
    /// Runtime resolved, so this is always available on that path. Admission
    /// code that may still hold an unresolved context uses [`Self::resolved`].
    pub fn access(&self) -> &ToolAccessPolicy {
        self.access
            .as_ref()
            .expect("tool call context access is resolved before use")
    }
    /// The policy when the Runtime has already resolved it.
    pub fn resolved(&self) -> Option<&ToolAccessPolicy> {
        self.access.as_ref()
    }
    /// The environment contributors added to this call. It is empty when no
    /// plugin contributed, and it never carries the host's own environment:
    /// a tool applies it over the environment the host gave it.
    pub fn environment(&self) -> &ToolEnvironmentContribution {
        &self.environment
    }
    /// Attach the environment the Runtime collected for this call.
    pub fn with_environment(mut self, environment: ToolEnvironmentContribution) -> Self {
        self.environment = environment;
        self
    }
}

#[derive(Clone, Debug)]
pub struct ToolExecution {
    prepared: ToolPreparedData,
    feedback: ToolExecutionFeedback,
}
impl ToolExecution {
    pub fn new(prepared: ToolPreparedData, feedback: ToolExecutionFeedback) -> Self {
        Self { prepared, feedback }
    }
    /// Append bounded data to this invocation. Late or over-budget writes fail atomically.
    pub fn defer_context(&self, value: Value) -> Result<(), ToolRuntimeError> {
        self.feedback.defer_context(value)
    }
    pub fn report_progress(
        &self,
        channel: impl Into<String>,
        delta: Value,
    ) -> Result<(), ToolRuntimeError> {
        self.feedback.report_progress(channel, delta)
    }
    /// Report one file change this invocation committed.
    pub fn report_file_edit(&self, edit: ToolFileEdit) -> Result<(), ToolRuntimeError> {
        self.feedback.report_file_edit(edit)
    }
    pub fn prepared(&self) -> &ToolPreparedData {
        &self.prepared
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolExecutionMode {
    Parallel,
    Exclusive,
}

/// Effect declared by the tool itself at registration. This is a trusted
/// classification, never inferred from a name or model input.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolEffect {
    /// The executor cannot modify durable state for any admitted input.
    ReadOnly,
    /// The executor may modify durable state for at least one admitted input.
    #[default]
    Mutating,
}
/// Resolves the durable subject of one admitted call from its rewritten
/// effective arguments. Returning None means this call has no single subject.
pub type ToolSubjectPath = Arc<dyn Fn(&Value) -> Option<String> + Send + Sync>;

#[derive(Clone, Debug, PartialEq)]
pub struct ToolSchema {
    pub name: ToolName,
    pub description: String,
    pub input_schema: Value,
}

/// Materialized output data. A body's raw value reaches this representation
/// through its registered descriptor; final correlation/freeze is separate.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolResult {
    pub content: String,
    pub structured: Option<Value>,
    pub truncated: bool,
    /// Business error on a known produced value, chosen by its descriptor.
    /// This remains a Returned/Completed artifact, not an execution exception
    /// or evidence that native resources have been released.
    pub is_error: bool,
}

impl ToolResult {
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            structured: None,
            truncated: false,
            is_error: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToolOutcome {
    Completed(ToolResult),
    /// 调用被推迟，工具体没有启动；不是失败，也不是权限拒绝。
    Deferred {
        reason: String,
    },
    Denied {
        reason: String,
        code: Option<String>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ToolRuntimeError {
    #[error(transparent)]
    Access(#[from] ToolAccessError),
    #[error("invalid tool definition: {detail}")]
    InvalidDefinition { detail: String },
    #[error("tool {name} is already registered")]
    Duplicate { name: ToolName },
    #[error("tool {name} is not registered")]
    NotFound { name: ToolName },
    #[error("tool {name} is not visible to this caller")]
    NotVisible { name: ToolName },
    #[error("invalid arguments for tool {name}: {detail}")]
    InvalidInput { name: ToolName, detail: String },
    #[error("tool call was cancelled")]
    Cancelled,
    #[error("tool call exceeded its deadline")]
    Timeout,
    #[error("tool execution failed: {detail}")]
    Execution { detail: String },
    #[error("tool runtime is unavailable")]
    Unavailable,
    #[error("prepared tool call does not belong to this runtime")]
    InvalidPreparation,
    #[error("tool {name} registration changed before dispatch")]
    StaleRegistration { name: ToolName },
    #[error("waiting for this tool call would wait on itself")]
    RecursiveWait,
}

pub type ToolRuntimeFuture<'a, T = ToolOutcome> =
    Pin<Box<dyn Future<Output = Result<T, ToolRuntimeError>> + Send + 'a>>;
/// Body callbacks produce raw output, never a final Runtime outcome.
/// ```compile_fail
/// let _: core_contracts::ToolExecutor = std::sync::Arc::new(|_| Box::pin(async {
///     Ok(core_contracts::ToolOutcome::Completed(core_contracts::ToolResult::text("final")))
/// }));
/// ```
pub type ToolExecutor = Arc<
    dyn Fn(ToolExecution) -> ToolRuntimeFuture<'static, ToolBodyOutput> + Send + Sync + 'static,
>;
pub type ToolExecutionModeResolver =
    Arc<dyn Fn(&Value) -> Result<ToolExecutionMode, ToolRuntimeError> + Send + Sync + 'static>;

/// Immutable registration record. Runtime implementations own duplicate checks
/// and generations. The executor returns raw body output; its explicitly
/// required descriptor belongs to the same immutable registration.
#[derive(Clone)]
pub struct ToolDefinition {
    pub name: ToolName,
    /// Explicit alternate request names of this one immutable registration.
    /// These never create another executor or another model schema.
    pub aliases: Vec<ToolName>,
    pub description: String,
    pub input_schema: Value,
    pub required_capabilities: Vec<ToolCapability>,
    mode: Option<ToolExecutionModeResolver>,
    required_rewrites: Vec<ToolInputRewriteRegistration>,
    validate_input: Option<ToolInputValidator>,
    guards: Vec<ToolGuard>,
    required_before: Vec<ToolPolicyId>,
    required_after: Vec<ToolPolicyId>,
    executor: ToolExecutor,
    output_descriptor: ToolOutputDescriptor,
    effect: ToolEffect,
    subject_path: Option<ToolSubjectPath>,
}

impl fmt::Debug for ToolDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolDefinition")
            .field("name", &self.name)
            .field("description", &self.description)
            .field("input_schema", &self.input_schema)
            .field("required_capabilities", &self.required_capabilities)
            .finish_non_exhaustive()
    }
}

impl ToolDefinition {
    pub fn new(
        name: ToolName,
        description: impl Into<String>,
        input_schema: Value,
        required_capabilities: Vec<ToolCapability>,
        mode: Option<ToolExecutionModeResolver>,
        executor: ToolExecutor,
        output_descriptor: ToolOutputDescriptor,
    ) -> Result<Self, ToolRuntimeError> {
        let description = description.into();
        if description.trim().is_empty() {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "description cannot be blank".into(),
            });
        }
        if input_schema.get("type").and_then(Value::as_str) != Some("object") {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "input schema must declare type 'object'".into(),
            });
        }
        Ok(Self {
            name,
            aliases: Vec::new(),
            description,
            input_schema,
            required_capabilities,
            mode,
            required_rewrites: Vec::new(),
            validate_input: None,
            guards: Vec::new(),
            required_before: Vec::new(),
            required_after: Vec::new(),
            executor,
            output_descriptor,
            effect: ToolEffect::Mutating,
            subject_path: None,
        })
    }

    /// Declares that this executor cannot modify durable state for any input.
    pub fn with_effect(mut self, effect: ToolEffect) -> Self {
        self.effect = effect;
        self
    }
    pub fn effect(&self) -> ToolEffect {
        self.effect
    }
    /// Resolves the single durable subject of a call from rewritten effective
    /// arguments. The resolver is trusted registration code and must not
    /// interpret model roles or scheduling order.
    pub fn with_subject_path(mut self, subject_path: ToolSubjectPath) -> Self {
        self.subject_path = Some(subject_path);
        self
    }
    pub fn subject_path(&self) -> Option<&ToolSubjectPath> {
        self.subject_path.as_ref()
    }

    /// At most 32 distinct alternate names (each ToolName is at most 128 bytes).
    /// The canonical name cannot also be an alias. Registration rechecks this
    /// bound after any mutation of the public construction fields.
    pub const MAX_ALIASES: usize = 32;
    pub fn with_aliases(mut self, aliases: Vec<ToolName>) -> Result<Self, ToolRuntimeError> {
        self.aliases = aliases;
        self.validate_aliases()?;
        Ok(self)
    }
    fn validate_aliases(&self) -> Result<(), ToolRuntimeError> {
        if self.aliases.len() > Self::MAX_ALIASES
            || self.aliases.iter().any(|alias| alias == &self.name)
            || self
                .aliases
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != self.aliases.len()
        {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "aliases require at most 32 distinct names other than the canonical name"
                    .into(),
            });
        }
        Ok(())
    }

    pub fn execution_mode(&self, arguments: &Value) -> ToolExecutionMode {
        self.mode
            .as_ref()
            .and_then(|mode| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mode(arguments)))
                    .ok()
                    .and_then(Result::ok)
            })
            .unwrap_or(ToolExecutionMode::Exclusive)
    }

    /// Require these exact registered input producers to actually complete for
    /// this call before schema validation and execution admission.
    pub fn with_required_rewrites(mut self, required: Vec<ToolInputRewriteRegistration>) -> Self {
        self.required_rewrites = required;
        self
    }
    pub fn required_rewrites(&self) -> &[ToolInputRewriteRegistration] {
        &self.required_rewrites
    }
    pub fn with_validate_input(mut self, validate: ToolInputValidator) -> Self {
        self.validate_input = Some(validate);
        self
    }
    pub fn with_guard(mut self, guard: ToolGuard) -> Self {
        self.guards.push(guard);
        self
    }
    pub fn with_required_after(mut self, required: Vec<ToolPolicyId>) -> Self {
        self.required_after = required;
        self
    }
    pub fn required_after(&self) -> &[ToolPolicyId] {
        &self.required_after
    }
    pub fn with_required_before(mut self, required: Vec<ToolPolicyId>) -> Self {
        self.required_before = required;
        self
    }
    pub fn guards(&self) -> &[ToolGuard] {
        &self.guards
    }
    pub fn required_before(&self) -> &[ToolPolicyId] {
        &self.required_before
    }
    pub fn validate_input(&self, arguments: &Value) -> Result<(), ToolRuntimeError> {
        match &self.validate_input {
            Some(validate) => validate(arguments),
            None => Ok(()),
        }
    }

    /// Recheck mutable construction data at the trusted registration boundary.
    /// Executing runtimes additionally validate supported schema semantics.
    pub fn validate(&self) -> Result<(), ToolRuntimeError> {
        self.validate_aliases()?;
        if self.description.trim().is_empty()
            || self.input_schema.get("type").and_then(Value::as_str) != Some("object")
        {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "definition requires a description and an object input schema".into(),
            });
        }
        Ok(())
    }

    pub fn execute(&self, execution: ToolExecution) -> ToolRuntimeFuture<'static, ToolBodyOutput> {
        (self.executor)(execution)
    }
    pub fn describe_output(&self, raw: &ToolRawOutput) -> Result<ToolResult, ToolRuntimeError> {
        (self.output_descriptor)(raw)
    }

    pub fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: self.name.clone(),
            description: self.description.clone(),
            input_schema: self.input_schema.clone(),
        }
    }

    /// Presentation metadata has no executor or execution-mode callback.
    pub fn info(
        &self,
        registration: &ToolRegistration,
        options: &ToolRegistrationOptions,
        effective_aliases: Vec<ToolName>,
    ) -> ToolInfo {
        ToolInfo {
            scope: registration.scope().clone(),
            schema: self.schema(),
            aliases: effective_aliases,
            source: options.source.clone(),
            owner: options.owner.clone(),
            generation: registration.generation(),
            display_order: options.display_order,
            required_capabilities: self.required_capabilities.clone(),
            effect: self.effect,
            subject_path: None,
        }
    }
}

/// Registration and model-schema face of the single Tool Runtime service.
/// Registration scope is explicit. Implementations resolve inherited entries
/// and validate the caller policy against their pinned authority. Lookup exposes
/// presentation data, not a second execution entry point.
pub trait ToolCatalog: Send + Sync {
    fn register(
        &self,
        scope: &crate::ScopeKey,
        definition: ToolDefinition,
        options: ToolRegistrationOptions,
    ) -> Result<ToolRegistration, ToolRuntimeError>;
    fn unregister(&self, registration: &ToolRegistration) -> Result<bool, ToolRuntimeError>;
    fn schemas(&self, query: &ToolSchemaQuery) -> Result<ToolSchemaSnapshot, ToolRuntimeError>;
    fn lookup(
        &self,
        name: &ToolName,
        access: &ToolAccessPolicy,
    ) -> Result<Option<ToolInfo>, ToolRuntimeError>;
}

/// Invocation face of the same Tool Runtime state used by `ToolCatalog`.
/// Providers must revalidate policy and exact registration at admission; neither
/// a lookup snapshot nor a Service precheck authorizes a later replacement.
/// `prepare` owns optional asynchronous preparation and returns either a bound
/// immutable call or an already-settled result. `execution_mode` checks that
/// binding; `invoke` claims it once and returns its frozen correlated result.
/// A clone is another waiter for the same invocation, not another execution.
pub trait ToolGateway: Send + Sync {
    fn prepare<'a>(&'a self, call: ToolCall, context: ToolCallContext)
    -> ToolPreparationFuture<'a>;
    /// Query diagnostics do not settle the call. After a query error, consume
    /// the same prepared token to observe its terminal result; do not create a
    /// second rejection for that original call. Dropping an uninvoked token
    /// requests cancellation instead.
    fn execution_mode(
        &self,
        prepared: &ToolPreparedCall,
    ) -> Result<ToolExecutionMode, ToolRuntimeError>;

    fn invoke<'a>(
        &'a self,
        prepared: ToolPreparedCall,
    ) -> ToolRuntimeFuture<'a, Arc<ToolInvocationResult>>;

    /// Service adapters route trusted pre-dispatch refusals through the same
    /// backend result exit. This path must never enter the tool body.
    fn reject<'a>(
        &'a self,
        call: ToolCall,
        context: ToolCallContext,
        error: ToolRuntimeError,
    ) -> ToolRuntimeFuture<'a, Arc<ToolInvocationResult>>;
}
