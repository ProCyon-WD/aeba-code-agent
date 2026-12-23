//! Write-only invocation feedback and read-only generic progress data.
use super::ToolRuntimeError;
use serde_json::Value;
use std::{fmt, sync::Arc};

/// One actual Runtime invocation, independent of a model-supplied call id.
/// Cloning preserves the reference; a new reference cannot reproduce an old one
/// or recover caller, registration, cancellation or dispatch authority.
#[derive(Clone)]
pub struct ToolInvocationReference(Arc<()>);
impl ToolInvocationReference {
    pub fn new() -> Self {
        Self(Arc::new(()))
    }
}
impl Default for ToolInvocationReference {
    fn default() -> Self {
        Self::new()
    }
}
impl PartialEq for ToolInvocationReference {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolInvocationReference {}
impl fmt::Debug for ToolInvocationReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInvocationReference")
            .finish_non_exhaustive()
    }
}

/// A complete generic delta and a bounded window of complete JSON values.
/// Counts describe accepted reports and their serialized JSON bytes, without
/// interpreting numeric values, stream encodings or domain channel names.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolProgress {
    pub channel: String,
    pub delta: Value,
    pub reports: u64,
    pub serialized_bytes: u64,
    /// Other reports coalesced since the preceding publication attempt.
    pub coalesced: u64,
    pub tail: Vec<Value>,
    /// Cumulative complete values evicted from the bounded tail.
    pub tail_omitted: u64,
}

/// Operations on the single bound feedback channel. Runtime validates each
/// operation atomically; this channel grants no execution or caller control.
pub enum ToolExecutionReport {
    Context(Value),
    Progress { channel: String, delta: Value },
    FileEdit(ToolFileEdit),
}

/// One durable file change a tool body committed during this invocation.
///
/// The body reports it only after the change is committed. The Runtime keeps
/// the reports with the result and publishes them only when the call completes
/// successfully, so a failed, denied or cancelled call publishes nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolFileEdit {
    /// The file did not exist before this call.
    Created { path: String },
    /// The file existed and its content was replaced.
    Changed { path: String },
}

impl ToolFileEdit {
    /// The path as the tool resolved it, before any display shortening.
    pub fn path(&self) -> &str {
        match self {
            Self::Created { path } | Self::Changed { path } => path,
        }
    }
}

#[derive(Clone)]
pub struct ToolExecutionFeedback(
    Arc<dyn Fn(ToolExecutionReport) -> Result<(), ToolRuntimeError> + Send + Sync>,
);
impl ToolExecutionFeedback {
    pub fn new(
        report: impl Fn(ToolExecutionReport) -> Result<(), ToolRuntimeError> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(report))
    }
    pub fn defer_context(&self, value: Value) -> Result<(), ToolRuntimeError> {
        (self.0)(ToolExecutionReport::Context(value))
    }
    /// Accept one complete delta. Publication is best effort: no observer,
    /// coalescing or a full notification pool is not an execution failure.
    /// Invalid, over-budget and sealed reports fail without partial updates.
    pub fn report_progress(
        &self,
        channel: impl Into<String>,
        delta: Value,
    ) -> Result<(), ToolRuntimeError> {
        (self.0)(ToolExecutionReport::Progress {
            channel: channel.into(),
            delta,
        })
    }
    /// Report one file change this invocation committed. The Runtime validates
    /// the report and rejects it after the result is frozen.
    pub fn report_file_edit(&self, edit: ToolFileEdit) -> Result<(), ToolRuntimeError> {
        (self.0)(ToolExecutionReport::FileEdit(edit))
    }
}
impl fmt::Debug for ToolExecutionFeedback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolExecutionFeedback")
            .finish_non_exhaustive()
    }
}
