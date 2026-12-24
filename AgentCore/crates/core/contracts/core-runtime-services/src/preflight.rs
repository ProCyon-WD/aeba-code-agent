//! A prepared invocation can wait for other tools before its owner dispatches it.
//! Carry a live check with that invocation, never in the model's argument object
//! or a process-wide table keyed by a caller-supplied ID.
use std::{
    any::Any,
    sync::{Arc, OnceLock},
};

/// The Runtime keeps its exact private assessment as the binding's owner.
/// A temporary permission may register one additional restriction. No observer
/// can replace, retrieve or clear the callback through the public request.
pub struct BeforeBinding<T> {
    owner: Box<dyn Any + Send + Sync>,
    recheck: Arc<OnceLock<T>>,
}

impl<T> BeforeBinding<T> {
    pub fn new(owner: impl Any + Send + Sync, recheck: Arc<OnceLock<T>>) -> Self {
        Self {
            owner: Box::new(owner),
            recheck,
        }
    }

    pub fn owner<O: Any>(&self) -> Option<&O> {
        self.owner.downcast_ref()
    }

    pub fn require_recheck(&self, evaluator: T) -> Result<(), T> {
        self.recheck.set(evaluator)
    }
}
