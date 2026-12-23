//! Embedded Protobuf sources for the public protocol.
//!
//! Consumers such as `external-wire` write these files into their build output
//! directory and compile them from there, so the protocol has a single source
//! of truth in this repository.

pub struct ProtoFile {
    /// Path relative to the protocol root, using `/` separators.
    pub path: &'static str,
    pub source: &'static str,
}

pub const PROTO_FILES: &[ProtoFile] = &[
    ProtoFile {
        path: "codeagent/v1/client/commands.proto",
        source: include_str!("../../../contracts/proto/codeagent/v1/client/commands.proto"),
    },
    ProtoFile {
        path: "codeagent/v1/common/events.proto",
        source: include_str!("../../../contracts/proto/codeagent/v1/common/events.proto"),
    },
    ProtoFile {
        path: "codeagent/v1/plugin/descriptor.proto",
        source: include_str!("../../../contracts/proto/codeagent/v1/plugin/descriptor.proto"),
    },
    ProtoFile {
        path: "codeagent/v1/worker/worker.proto",
        source: include_str!("../../../contracts/proto/codeagent/v1/worker/worker.proto"),
    },
];
