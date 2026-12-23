//! Writer handle and generation-scoped read view of the same local operation core.
use crate::{
    ObservationError, OperationContext, OperationFact, OperationKind, OperationPage,
    OperationQuery, OperationRecording, OperationRecordingHealth, OperationReference,
    OperationSnapshot, OperationStart, OperationToken,
};
use std::{num::NonZeroUsize, sync::Arc};

/// Trusted process-owner handle, independent of exporter/query publication.
/// Closing a query view does not stop local recording; closing its actual core
/// rejects new starts while accepted tokens retain their reserved end cell.
#[derive(Clone)]
pub struct OperationRecorder(Arc<dyn OperationRecording>);
impl OperationRecorder {
    pub fn from_shared(backend: Arc<dyn OperationRecording>) -> Self {
        Self(backend)
    }
    pub fn begin(
        &self,
        kind: OperationKind,
        start: OperationStart,
    ) -> Result<OperationToken, ObservationError> {
        self.0.begin(kind, start)
    }
    pub fn mark(
        &self,
        context: &OperationContext,
        fact: OperationFact,
    ) -> Result<(), ObservationError> {
        self.0.mark(context, fact)
    }
}
/// Actual bounded runtime-ring queries. No durable session/replay cursor is
/// implied; operation contexts/end rights cannot be recovered from this view.
pub struct OperationQueryService(Arc<dyn OperationQuery>);
impl OperationQueryService {
    pub fn new(backend: impl OperationQuery) -> Self {
        Self(Arc::new(backend))
    }
    pub fn recent(&self, limit: NonZeroUsize) -> Result<OperationPage, ObservationError> {
        self.0.recent(limit)
    }
    pub fn lookup(
        &self,
        reference: &OperationReference,
    ) -> Result<Option<OperationSnapshot>, ObservationError> {
        self.0.lookup(reference)
    }
    pub fn health(&self) -> Result<OperationRecordingHealth, ObservationError> {
        self.0.health()
    }
}
impl cordis_rs::Service for OperationQueryService {
    const NAME: &'static str = "codeagent.observability.operations";
}
