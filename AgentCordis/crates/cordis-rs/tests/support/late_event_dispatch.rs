// Exercise the internal notification engine under concurrent late admission.
use crate::event::{EventDispatch, dispatch::report};
use crate::{CallbackFailure, DispatchError, Event};
use futures_util::future::join_all;
use std::sync::Arc;

impl<E: Event> EventDispatch<E> {
    pub(crate) fn listeners(
        &self,
    ) -> impl ExactSizeIterator<Item = crate::event::ListenerInfo> + '_ {
        self.0.iter().map(|entry| entry.raw.info())
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Invoke synchronous observers and poll each async observer once before
    /// returning. Suspended observers continue on the originating runtime.
    /// A synchronous observer error stops dispatch and is returned; async errors
    /// are delivered to `failed`. A panic in `failed` is contained.
    pub(crate) fn emit_now(
        self,
        args: E::Args,
        failed: impl Fn(CallbackFailure) + Send + Sync + 'static,
    ) -> Result<(), DispatchError> {
        self.emit_now_inner(args, Arc::new(failed), false)
    }

    pub(crate) async fn emit_parallel(self, args: E::Args) -> Result<(), DispatchError> {
        let (this, args) = self.checked(crate::event::DispatchMode::Parallel, args)?;
        let failures = join_all(
            this.0
                .iter()
                .map(|entry| entry.observe(&args, this.caller())),
        )
        .await;
        report(failures.into_iter().flatten().collect())
    }
}
