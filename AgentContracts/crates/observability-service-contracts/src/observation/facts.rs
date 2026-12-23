//! Content-free categories for local records and Runtime instrumentation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationRootReason {
    MissingParentContext,
    RuntimeLifecycle,
    FollowsCompletedOperation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeOperationStage {
    Resolve,
    Rewrite,
    Schema,
    ValidateInput,
    Mode,
    Before,
    Ask,
    Guards,
    PostRewrite,
    Execute,
    DescribeOutput,
    After,
    Freeze,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryOperation {
    Register,
    Unregister,
    Retire,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueryOperation {
    Schemas,
    Lookup,
    Mode,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeNotificationKind {
    RegistryChanged,
    Running,
    Progress,
    Failure,
    Result,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeResourceKind {
    Call,
    Effect,
    Notification,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationKind {
    ToolCall,
    ToolStage(RuntimeOperationStage),
    Registry(RegistryOperation),
    Query(QueryOperation),
    Drain,
    Notification(RuntimeNotificationKind),
    ResourceChange(RuntimeResourceKind),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationErrorClass {
    ForeignAuthority,
    InvalidIdentity,
    MissingCapability,
    SessionMismatch,
    InvalidDefinition,
    Conflict,
    NotFound,
    NotVisible,
    InvalidInput,
    Execution,
    Unavailable,
    InvalidPreparation,
    StaleRegistration,
    RecursiveWait,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationOutcome {
    Success,
    BusinessError,
    Denied,
    Cancelled,
    Timeout,
    Error(OperationErrorClass),
    Abandoned,
    Panic,
    NoChange,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationExecutionState {
    NotStarted,
    Returned,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationCompletion {
    pub outcome: OperationOutcome,
    pub execution: Option<OperationExecutionState>,
}
impl OperationCompletion {
    pub fn new(outcome: OperationOutcome) -> Self {
        Self {
            outcome,
            execution: None,
        }
    }
    pub fn with_execution(mut self, execution: OperationExecutionState) -> Self {
        self.execution = Some(execution);
        self
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedDecision {
    Allow,
    Deny,
    Ask,
    Deferred,
    Rejected,
    Cancelled,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedCacheEvent {
    Hit,
    Miss,
    Bypass,
    Invalidated,
    Evicted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedCacheReason {
    KeyMiss,
    Register,
    Unregister,
    Retire,
    EntryLimit,
    ByteLimit,
    OversizedKey,
    OversizedProjection,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedNotificationOutcome {
    Delivered,
    Failed,
    Panicked,
    Cancelled,
    Timeout,
    Capacity,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedNotificationPhase {
    Prefix,
    Tail,
}
/// Actual admission/transfer refusal, classified under the Runtime owner lock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedNotificationRejection {
    Closed,
    Capacity,
    Exhausted,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedAfterOutcome {
    Applied,
    OptionalFallback,
    RequiredFailed,
}
/// No free-form name, attributes, source label, error text, model data, path or
/// progress payload can cross this producer surface. Numerical resource facts
/// describe Runtime-owned slots, not external process/native resource proofs.
/// ```compile_fail
/// let _ = core_contracts::OperationFact::Attributes(serde_json::json!({"secret":"value"}));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationFact {
    Decision(RecordedDecision),
    Cache {
        event: RecordedCacheEvent,
        reason: Option<RecordedCacheReason>,
        /// Cache records affected by this event, not a guessed occupancy.
        /// A bypass affects zero records even when existing occupancy is unknown.
        entries: u64,
        /// Retained-data charge of affected records; zero when none were touched.
        bytes: u64,
    },
    ResourceSnapshot {
        calls: u64,
        effects: u64,
        notifications: u64,
    },
    Notification(RecordedNotificationOutcome),
    NotificationPhase(RecordedNotificationPhase),
    NotificationRejected(RecordedNotificationRejection),
    Rewrite {
        attempted: u64,
        applied: u64,
    },
    Projection {
        entries: u64,
        bytes: u64,
        reused: bool,
    },
    After(RecordedAfterOutcome),
}
