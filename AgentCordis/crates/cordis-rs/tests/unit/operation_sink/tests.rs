use super::*;
use crate::{OperationId, Runtime, TraceFlags, TraceId};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

fn operation(id: u64) -> OperationContext {
    OperationContext::new(
        TraceId::from_bytes([7; 16]).unwrap(),
        OperationId::new(id).unwrap(),
        TraceFlags::SAMPLED,
    )
}

#[derive(Default)]
struct Recorder {
    next: AtomicU64,
    started: Mutex<Vec<(String, Option<u64>, bool)>>,
    ended: Mutex<Vec<(u64, OperationOutcome)>>,
}
impl OperationSink for Recorder {
    fn start(&self, start: &OperationStart<'_>) -> Option<OperationContext> {
        if start.kind == "unregistered" {
            return None;
        }
        if start.kind == "panics" {
            panic!("sink failure");
        }
        self.started.lock().unwrap().push((
            start.kind.to_owned(),
            start.initiator.map(|parent| parent.operation_id().get()),
            start.detached,
        ));
        Some(operation(100 + self.next.fetch_add(1, Ordering::Relaxed)))
    }
    fn end(&self, operation: &OperationContext, outcome: OperationOutcome) {
        self.ended
            .lock()
            .unwrap()
            .push((operation.operation_id().get(), outcome));
    }
}

struct Hex;
impl TraceContextCodec for Hex {
    fn encode(&self, operation: &OperationContext) -> TraceHeaders {
        TraceHeaders {
            traceparent: format!(
                "00-{}-{}-01",
                operation.trace_id(),
                operation.operation_id()
            ),
            tracestate: operation.trace_state().map(str::to_owned),
        }
    }
    fn decode(&self, traceparent: &str, _: Option<&str>) -> Option<OperationContext> {
        let id = traceparent.split('-').nth(2)?;
        Some(operation(u64::from_str_radix(id, 16).ok()?))
    }
}

#[tokio::test]
async fn without_a_sink_the_scope_keeps_the_starting_context() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let parent = runtime
        .operation_authority()
        .enter(&runtime.context(), operation(1));
    let scope = parent.start_operation("plugin.call");
    assert_eq!(scope.operation(), None);
    assert_eq!(scope.context().current_operation(), Some(&operation(1)));
    assert_eq!(parent.trace_headers(), None);
    assert_eq!(parent.decode_trace_headers("00-x-1-01", None), None);
}

#[tokio::test]
async fn a_scope_makes_the_new_operation_current_and_ends_exactly_once() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let sink = Arc::new(Recorder::default());
    runtime.install_operation_sink(sink.clone()).unwrap();
    assert_eq!(
        runtime.install_operation_sink(Arc::new(Recorder::default())),
        Err(OperationSinkInstalled)
    );
    let parent = runtime
        .operation_authority()
        .enter(&runtime.context(), operation(1));

    let call = parent.start_operation("plugin.call");
    assert_eq!(call.operation(), Some(&operation(100)));
    assert_eq!(call.context().current_operation(), Some(&operation(100)));
    let nested = call.context().start_operation("hook.call");
    nested.finish(OperationOutcome::Failed {
        category: "timeout".into(),
    });
    call.finish(OperationOutcome::Completed);

    drop(parent.start_detached_operation("fiber.load"));
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _scope = parent.start_operation("plugin.call");
        panic!("plugin failure");
    }));
    assert!(unwound.is_err());

    let declined = parent.start_operation("unregistered");
    assert_eq!(declined.operation(), None);
    assert_eq!(declined.context().current_operation(), Some(&operation(1)));
    let failed = parent.start_operation("panics");
    assert_eq!(failed.operation(), None);
    drop((declined, failed));

    assert_eq!(
        *sink.started.lock().unwrap(),
        [
            ("plugin.call".to_owned(), Some(1), false),
            ("hook.call".to_owned(), Some(100), false),
            ("fiber.load".to_owned(), Some(1), true),
            ("plugin.call".to_owned(), Some(1), false),
        ]
    );
    assert_eq!(
        *sink.ended.lock().unwrap(),
        [
            (
                101,
                OperationOutcome::Failed {
                    category: "timeout".into()
                }
            ),
            (100, OperationOutcome::Completed),
            (102, OperationOutcome::Cancelled),
            (103, OperationOutcome::Panicked),
        ]
    );
}

#[tokio::test]
async fn the_codec_encodes_the_current_operation_and_decodes_without_entering_it() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    runtime.install_trace_codec(Arc::new(Hex)).unwrap();
    assert_eq!(
        runtime.install_trace_codec(Arc::new(Hex)),
        Err(TraceCodecInstalled)
    );
    let root = runtime.context();
    assert_eq!(root.trace_headers(), None);
    let current = runtime
        .operation_authority()
        .enter(&root, operation(0x2a).with_trace_state("k=v"));
    let headers = current.trace_headers().unwrap();
    assert_eq!(
        headers.traceparent,
        "00-07070707070707070707070707070707-000000000000002a-01"
    );
    assert_eq!(headers.tracestate.as_deref(), Some("k=v"));
    let decoded = root.decode_trace_headers(&headers.traceparent, None);
    assert_eq!(decoded, Some(operation(0x2a)));
    assert_eq!(root.current_operation(), None);
}
