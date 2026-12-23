//! 插件包的版本化描述、规范编码与结构校验。
use serde::{Deserialize, Serialize};
use thiserror::Error;
mod permissions;
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
/// 插件的执行形态。Builtin 由服务端静态注册，Wasm 和 Worker 通过隔离边界运行。
pub enum RuntimeKind {
    Builtin,
    Wasm,
    Worker,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDecl {
    #[serde(alias = "type")]
    pub capability_type: String,
    pub name: String,
    pub service_version: u32,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceRequirement {
    pub name: String,
    pub version_range: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct PermissionSet {
    pub filesystem_read: Vec<String>,
    pub filesystem_write: Vec<String>,
    pub network_allow: Vec<String>,
    pub process_spawn: bool,
    pub secrets: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
/// 插件版本的替换策略，由安装包 Manifest 固化。
pub enum ReplacePolicy {
    Fixed,
    Allowlisted,
    Disabled,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
/// 插件状态迁移能力，升级时由应用层据此决定是否需要迁移。
pub enum StateMigration {
    None,
    Supported,
    Required,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// 插件健康窗口和熔断阈值。
pub struct HealthPolicy {
    pub window_seconds: u64,
    pub error_rate_percent: u8,
    pub p95_baseline_multiplier: u8,
    pub cooldown_seconds: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
/// Wasm 或 Worker 的资源隔离上限。
pub struct ResourceLimits {
    pub memory_bytes: u64,
    pub fuel: u64,
    pub concurrency: u32,
    pub deadline_seconds: u64,
}

/// 动态插件包的严格 Manifest。Builtin 只能由服务端内建代码注册。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PluginManifest {
    pub manifest_version: u32,
    pub plugin_id: String,
    pub plugin_version: String,
    pub publisher_id: String,
    pub key_id: String,
    pub runtime_kind: RuntimeKind,
    pub target_platforms: Vec<String>,
    pub host_api_range: String,
    pub protocol_version: String,
    pub capabilities: Vec<CapabilityDecl>,
    #[serde(default)]
    pub required_services: Vec<ServiceRequirement>,
    #[serde(default)]
    pub optional_services: Vec<ServiceRequirement>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub permissions: PermissionSet,
    pub config_schema: String,
    pub state_schema: String,
    pub replace_policy: ReplacePolicy,
    pub state_migration: StateMigration,
    pub health_policy: HealthPolicy,
    pub resources: ResourceLimits,
    pub artifact_sha256: String,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum ManifestError {
    #[error("invalid YAML: {0}")]
    InvalidYaml(String),
    #[error("manifest canonicalization failed: {0}")]
    Canonicalization(String),
    #[error("unsupported manifest version: {0}")]
    UnsupportedManifestVersion(u32),
    #[error("required manifest field is missing: {0}")]
    MissingField(&'static str),
    #[error("builtin runtime cannot be installed from an external package")]
    BuiltinPackageForbidden,
    #[error("resource limits must be positive")]
    InvalidResourceLimits,
    #[error("health policy limits are invalid")]
    InvalidHealthPolicy,
    #[error("artifact_sha256 must be a 64-character hexadecimal digest")]
    InvalidArtifactDigest,
    #[error("plugin_version is not a semantic version: {0}")]
    InvalidPluginVersion(String),
    #[error("invalid version range for {field}: {range}")]
    InvalidVersionRange { field: String, range: String },
    #[error("service is declared more than once in capabilities: {0}")]
    DuplicateProvidedService(String),
    #[error("service appears more than once across required and optional dependencies: {0}")]
    DuplicateServiceRequirement(String),
    #[error("invalid conflicting plugin declaration: {0}")]
    InvalidConflict(String),
    #[error("dynamic plugin capability type is unsupported: {0}")]
    UnsupportedDynamicCapability(String),
    #[error("service is reserved for a trusted builtin implementation: {0}")]
    ReservedService(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedPlugin {
    pub manifest: PluginManifest,
    pub artifact_sha256: String,
}
