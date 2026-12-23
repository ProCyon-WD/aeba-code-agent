//! Content-free, process-local operation recording and bounded read snapshots.
//!
//! This is the runtime-ring surface, not a durable session stream, replay cursor
//! or tool authorization mechanism. Recording is independent of network export.
mod facts;
pub use facts::*;
use std::{
    fmt,
    num::NonZeroU64,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
    time::Duration,
};

/// Minting another issuer cannot name an existing recorder's operations.
/// Only trusted recorder assembly retains its issuer; read references do not
/// expose it. This is correlation, not a sandbox against hostile in-process Rust.
pub struct OperationIssuer(Arc<()>);
impl OperationIssuer {
    pub fn new() -> Self {
        Self(Arc::new(()))
    }
    pub fn context(&self, id: NonZeroU64) -> OperationContext {
        OperationContext(OperationReference {
            recorder: self.0.clone(),
            id,
        })
    }
    pub fn owns_context(&self, context: &OperationContext) -> bool {
        self.owns_reference(&context.0)
    }
    pub fn owns_reference(&self, reference: &OperationReference) -> bool {
        Arc::ptr_eq(&self.0, &reference.recorder)
    }
}
impl Default for OperationIssuer {
    fn default() -> Self {
        Self::new()
    }
}

/// Read-only correlation: no recorder, historical slot, mark window, end right
/// or parent-creation context is retained by cloning this value.
/// ```compile_fail
/// fn parent(reference: observability_service_contracts::OperationReference) {
///     let _: observability_service_contracts::OperationContext = reference.into();
/// }
/// ```
#[derive(Clone)]
pub struct OperationReference {
    recorder: Arc<()>,
    id: NonZeroU64,
}
impl OperationReference {
    pub fn id(&self) -> NonZeroU64 {
        self.id
    }
}
impl PartialEq for OperationReference {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && Arc::ptr_eq(&self.recorder, &other.recorder)
    }
}
impl Eq for OperationReference {}
impl fmt::Debug for OperationReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OperationReference")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Explicit parent context, issued on actual start. It retains only correlation
/// identity; a provider still checks that its original parent is active.
/// ```compile_fail
/// let _: observability_service_contracts::OperationContext =
///     serde_json::from_str("{}").unwrap();
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationContext(OperationReference);
impl OperationContext {
    pub fn reference(&self) -> OperationReference {
        self.0.clone()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationStart {
    Root {
        reason: OperationRootReason,
        link: Option<OperationReference>,
    },
    Child(OperationContext),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationRelation {
    Root {
        reason: OperationRootReason,
        link: Option<OperationReference>,
    },
    Child(OperationReference),
}

/// End is accepted for every accepted start, including after recorder closure.
/// Finishing means an already-admitted internal mark is publishing first; no
/// background worker or queue is required to finalize that reserved terminal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationEndReceipt {
    Ended,
    Finishing,
    /// An earlier end already owns settlement (possibly still Finishing).
    AlreadyEnded,
}
pub trait OperationEnd: Send + Sync + 'static {
    fn end(&self, completion: OperationCompletion) -> OperationEndReceipt;
}
/// One end responsibility. Context clones cannot end it. Dropping an unfinished
/// token records Abandoned, or Panic during unwind; no panic text is captured.
pub struct OperationToken {
    context: OperationContext,
    end: Arc<dyn OperationEnd>,
    finished: bool,
}
impl OperationToken {
    /// Provider construction. A fabricated backend cannot end another provider's slot.
    pub fn new(context: OperationContext, end: Arc<dyn OperationEnd>) -> Self {
        Self {
            context,
            end,
            finished: false,
        }
    }
    pub fn context(&self) -> OperationContext {
        self.context.clone()
    }
    pub fn reference(&self) -> OperationReference {
        self.context.reference()
    }
    pub fn end(mut self, completion: OperationCompletion) -> OperationEndReceipt {
        let receipt = self.end.end(completion);
        self.finished = true;
        receipt
    }
}
impl fmt::Debug for OperationToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OperationToken")
            .field("reference", &self.reference())
            .finish_non_exhaustive()
    }
}
impl Drop for OperationToken {
    fn drop(&mut self) {
        if !self.finished {
            let outcome = if std::thread::panicking() {
                OperationOutcome::Panic
            } else {
                OperationOutcome::Abandoned
            };
            let _ = catch_unwind(AssertUnwindSafe(|| {
                self.end.end(OperationCompletion::new(outcome))
            }));
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ObservationError {
    #[error("invalid operation recording limits")]
    InvalidLimits,
    #[error("operation recording is busy")]
    Busy,
    #[error("operation recording is at capacity")]
    Full,
    #[error("operation recording view is closed")]
    Closed,
    #[error("operation belongs to another recorder")]
    ForeignRecorder,
    #[error("operation parent has ended")]
    ParentClosed,
    #[error("operation is no longer retained")]
    NotRetained,
    #[error("operation recording counter is exhausted")]
    Exhausted,
    #[error("operation recording is unavailable")]
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedOperationState {
    Active,
    Finishing,
    Ended,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationStartRecord {
    pub kind: OperationKind,
    pub relation: OperationRelation,
    pub at: Duration,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationMarkRecord {
    pub ordinal: u64,
    pub at: Duration,
    pub fact: OperationFact,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationEndRecord {
    pub at: Duration,
    pub elapsed: Duration,
    pub last_mark_ordinal: u64,
    pub completion: OperationCompletion,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationSnapshot {
    pub reference: OperationReference,
    pub start: OperationStartRecord,
    pub state: RecordedOperationState,
    pub marks: Vec<OperationMarkRecord>,
    pub marks_omitted: u64,
    /// Rejections after this slot was resolved. Earlier index/domain failures
    /// are counted only by recorder-wide health.
    pub marks_dropped: u64,
    pub end: Option<OperationEndRecord>,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OperationStartDrops {
    pub busy: u64,
    pub full: u64,
    pub closed: u64,
    pub invalid_context: u64,
    pub exhausted: u64,
    pub unavailable: u64,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OperationRecordingHealth {
    pub closed: bool,
    pub active: usize,
    pub retained: usize,
    pub evicted: u64,
    pub marks_omitted: u64,
    /// All rejected mark attempts, including before a slot could be resolved.
    pub marks_dropped: u64,
    pub starts_dropped: OperationStartDrops,
}
/// Recent operations, newest first. This is not an atomic cross-operation cut
/// and has no global append/replay cursor. Omitted history is explicit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationPage {
    pub operations: Vec<OperationSnapshot>,
    pub truncated: bool,
    pub health: OperationRecordingHealth,
}
pub trait OperationRecording: Send + Sync + 'static {
    fn begin(
        &self,
        kind: OperationKind,
        start: OperationStart,
    ) -> Result<OperationToken, ObservationError>;
    fn mark(&self, context: &OperationContext, fact: OperationFact)
    -> Result<(), ObservationError>;
}
pub trait OperationQuery: Send + Sync + 'static {
    fn recent(&self, limit: std::num::NonZeroUsize) -> Result<OperationPage, ObservationError>;
    fn lookup(
        &self,
        reference: &OperationReference,
    ) -> Result<Option<OperationSnapshot>, ObservationError>;
    fn health(&self) -> Result<OperationRecordingHealth, ObservationError>;
}
