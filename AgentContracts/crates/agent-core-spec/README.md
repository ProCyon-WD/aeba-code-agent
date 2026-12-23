# Agent execution protocol

`agent-core-spec` owns the framework-independent execution vocabulary and four
required ports: `ModelPort`, `ToolPort`, `RunStore`, and `EventSink`.
`core-contracts` and `agent-runtime-contracts` re-export the same Rust types for
existing consumers. Cordis service slots and the legacy policy/event/tool traits
remain in `agent-runtime-contracts`.

Tool preparation is noninteractive. The kernel persists its frozen descriptor
before asking the host tool adapter to authorize it. Authorization returns
`Ready`, `Denied`, `WaitingExternal`, or `Aborted`; it cannot wait for a human.
The host confirms its authorization mirror before returning `Ready`. Only the
transactional execution gate can mint a permit.

The event sink receives committed facts. Public event mapping, transport,
database connections and product context belong to host adapters.

This extraction preserves the existing serialized execution records. It does
not declare the complete target v1 protocol frozen: conversation admission,
explicit run intents, decimal-string counters, enriched waiting reasons and
the versioned authorization envelope still require a coordinated migration.
