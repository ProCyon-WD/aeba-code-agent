//! Product identities; execution identities are re-exported without conversion.

use crate::id_type;
pub use agent_core_spec::{ApprovalId, CancellationToken, SubjectId, TurnId};

id_type!(RequestId);
id_type!(IdempotencyKey);
id_type!(TraceId);
id_type!(WorkspaceId);
id_type!(SessionId);
id_type!(PluginId);
id_type!(PluginVersion);
id_type!(EventId);
id_type!(Cursor);
id_type!(SnapshotId);
id_type!(CheckpointId);
id_type!(AgentId);
id_type!(ToolCallId);
// 执行实例的定位标识随 [`crate::AgentIdentity`] 一起放在这里：身份是跨插件通用事实，
// `CallContext` 要携带它，放在执行契约里会让基础契约反向依赖执行域。
// 原路径（`agent-runtime-contracts`）改为转出，调用方的 `use` 不变。
id_type!(RuntimeId);
id_type!(AgentInstanceId);
