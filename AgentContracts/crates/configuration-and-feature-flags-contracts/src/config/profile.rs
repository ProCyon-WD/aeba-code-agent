//! YAML Profile 结构与详细设计中的默认值。

use super::{FileSystemProfile, PluginProfile};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    path::PathBuf,
};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub transport: Transport,
    pub runtime: Runtime,
    pub storage: Storage,
    pub session: Session,
    pub rate_limit: RateLimit,
    pub backup: Backup,
    pub security: Security,
    // Preserve the serialized identity of existing Profiles with default FS settings.
    #[serde(skip_serializing_if = "FileSystemProfile::is_default")]
    pub fs: FileSystemProfile,
    // Preserve the serialized identity of existing Profiles when sandbox stays at defaults.
    #[serde(skip_serializing_if = "SandboxProfile::is_default")]
    pub sandbox: SandboxProfile,
    pub plugins: BTreeMap<String, PluginProfile>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Transport {
    pub bind: Vec<IpAddr>,
    pub api_prefix: String,
    pub websocket: bool,
    pub sse: bool,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            bind: vec![
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(Ipv6Addr::LOCALHOST),
            ],
            api_prefix: "/api/v1".into(),
            websocket: true,
            sse: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Runtime {
    pub turn_deadline_seconds: u64,
    pub provider_call_deadline_seconds: u64,
    pub tool_call_deadline_seconds: u64,
    pub health_probe_deadline_seconds: u64,
    pub maintenance_drain_timeout_seconds: u64,
    pub memory_retrieval_enabled: bool,
    pub artifact_tool_enabled: bool,
    pub plugin_health: PluginHealth,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            turn_deadline_seconds: 1800,
            provider_call_deadline_seconds: 120,
            tool_call_deadline_seconds: 60,
            health_probe_deadline_seconds: 10,
            maintenance_drain_timeout_seconds: 60,
            memory_retrieval_enabled: false,
            artifact_tool_enabled: false,
            plugin_health: PluginHealth::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PluginHealth {
    pub window_seconds: u64,
    pub error_rate_percent: u8,
    pub p95_baseline_multiplier: u8,
    pub cooldown_seconds: u64,
}

impl Default for PluginHealth {
    fn default() -> Self {
        Self {
            window_seconds: 300,
            error_rate_percent: 5,
            p95_baseline_multiplier: 2,
            cooldown_seconds: 60,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Storage {
    pub sqlite_read_connections: u8,
    pub snapshot_fact_threshold: u64,
    pub snapshot_size_threshold_bytes: u64,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            sqlite_read_connections: 4,
            snapshot_fact_threshold: 100,
            snapshot_size_threshold_bytes: 10_485_760,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Session {
    pub queue_limit: u8,
    pub retention_days: u32,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            queue_limit: 8,
            retention_days: 90,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct RateLimit {
    pub token_bucket_capacity: u32,
    pub token_bucket_refill_per_second: u32,
}

impl Default for RateLimit {
    fn default() -> Self {
        Self {
            token_bucket_capacity: 20,
            token_bucket_refill_per_second: 5,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Backup {
    pub local_time: String,
    pub retention_days: u32,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            local_time: "03:00".into(),
            retention_days: 30,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Security {
    pub require_signed_plugins: bool,
    pub enforce_policy: bool,
    pub reject_outside_workspace_links: bool,
    /// Startup policy for the login provider selected by a trusted host.
    #[serde(skip_serializing_if = "PlatformLoginProfile::is_default")]
    pub platform_login: PlatformLoginProfile,
}

impl Default for Security {
    fn default() -> Self {
        Self {
            require_signed_plugins: true,
            enforce_policy: true,
            reject_outside_workspace_links: true,
            platform_login: PlatformLoginProfile::default(),
        }
    }
}

/// Whether a usable platform login provider is a prerequisite for startup.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformLoginMode {
    /// Start with an unavailable login capability when no provider is ready.
    #[default]
    Optional,
    /// Publish readiness only after the provider passes its probe.
    Required,
}

/// Policy received from the startup profile. Only the trusted host can supply an implementation.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlatformLoginProfile {
    /// Determines whether an unavailable provider blocks readiness.
    pub mode: PlatformLoginMode,
    /// Optionally pin the provider identifier declared by the bound instance.
    pub expected_provider_id: Option<String>,
}

impl PlatformLoginProfile {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

/// Whether tool subprocesses run in the hypershell sandbox.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolIsolationMode {
    /// Sandbox is mandatory. Startup fails when the daemon cannot be used.
    Required,
    /// Use the sandbox when `binary` is set; otherwise keep the local executor.
    #[default]
    Preferred,
    /// Always use the local subprocess executor.
    Off,
}

/// Tool-execution sandbox settings. Omitted YAML keeps the local executor.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SandboxProfile {
    pub tool_isolation: ToolIsolationMode,
    pub binary: Option<PathBuf>,
    pub policy_profile: Option<String>,
    pub max_in_flight: u16,
    pub poll_timeout_ms: u32,
    pub shutdown_grace_seconds: u64,
}

impl Default for SandboxProfile {
    fn default() -> Self {
        Self {
            tool_isolation: ToolIsolationMode::Preferred,
            binary: None,
            policy_profile: None,
            max_in_flight: 64,
            poll_timeout_ms: 200,
            shutdown_grace_seconds: 10,
        }
    }
}

impl SandboxProfile {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
