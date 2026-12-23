//! HTTP request headers shared by SDK clients and the Core HTTP boundary.
//! Propagate only to trusted peers. Invalid context never invalidates a business request.

/// W3C Trace Context parent. Ignore invalid or duplicate parents and their state.
pub const TRACEPARENT: &str = "traceparent";
/// Optional W3C vendor state, meaningful only with a valid parent.
pub const TRACESTATE: &str = "tracestate";
/// Opaque client application journey, independent of session and turn identifiers.
pub const JOURNEY_ID: &str = "x-codeagent-journey-id";
/// Opt in to context on SSE data frames for this subscription only.
pub const SSE_TRACE_CONTEXT: &str = "x-codeagent-trace-context";
/// Missing or unrecognized values retain legacy framing. Control frames never carry context.
pub const SSE_TRACE_CONTEXT_V1: &str = "1";
