use fs_contracts::{FsFuture, FsWatchHandle, FsWatchSubscription};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll, Waker},
};

struct Subscription(Arc<AtomicBool>);

impl FsWatchSubscription for Subscription {
    fn request_close(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn close(&self) -> FsFuture<'_, ()> {
        Box::pin(async {
            assert!(self.0.load(Ordering::SeqCst));
            Ok(())
        })
    }
}

#[test]
fn explicit_close_can_be_awaited_twice_and_drop_alone_requests_shutdown() {
    let closed = Arc::new(AtomicBool::new(false));
    let handle = FsWatchHandle::new(Subscription(closed.clone()));
    for _ in 0..2_usize {
        let mut context = Context::from_waker(Waker::noop());
        assert!(matches!(
            std::pin::pin!(handle.close()).as_mut().poll(&mut context),
            Poll::Ready(Ok(()))
        ));
    }
    assert!(closed.load(Ordering::SeqCst));

    let dropped = Arc::new(AtomicBool::new(false));
    drop(FsWatchHandle::new(Subscription(dropped.clone())));
    assert!(dropped.load(Ordering::SeqCst));
}
