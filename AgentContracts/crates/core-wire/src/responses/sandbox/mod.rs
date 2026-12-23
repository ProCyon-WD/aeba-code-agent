#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxConfigResponseWindowsMode {
    #[serde(rename = "elevated")]
    Elevated,
    #[serde(rename = "unelevated")]
    Unelevated,
    #[serde(rename = "disabled")]
    Disabled,
}

#[doc = "SandboxDependenciesSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseDependencies {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxConfigResponseWindowsSetupStateConfiguredMode {
    #[serde(rename = "elevated")]
    Elevated,
    #[serde(rename = "unelevated")]
    Unelevated,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxConfigResponseWindowsSetupStateMode {
    #[serde(rename = "phase1-restricted-token")]
    Phase1RestrictedToken,
    #[serde(rename = "phase2-elevated-user")]
    Phase2ElevatedUser,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "unavailable")]
    Unavailable,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxConfigResponseWindowsSetupStateSetupState {
    #[serde(rename = "missing")]
    Missing,
    #[serde(rename = "partial")]
    Partial,
    #[serde(rename = "invalid")]
    Invalid,
    #[serde(rename = "complete")]
    Complete,
}

#[doc = "SandboxWindowsHelperPathsSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseWindowsSetupStateHelperPaths {
    pub wrapper: String,
    #[serde(rename = "commandRunner")]
    pub command_runner: String,
    #[serde(rename = "setupHelper")]
    pub setup_helper: String,
}

#[doc = "SandboxWindowsHelperAvailabilitySchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseWindowsSetupStateHelperAvailability {
    pub wrapper: bool,
    #[serde(rename = "commandRunner")]
    pub command_runner: bool,
    #[serde(rename = "setupHelper")]
    pub setup_helper: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseWindowsSetupState {
    #[serde(rename = "configuredMode")]
    pub configured_mode: SandboxConfigResponseWindowsSetupStateConfiguredMode,
    pub mode: SandboxConfigResponseWindowsSetupStateMode,
    #[serde(rename = "setupState")]
    pub setup_state: SandboxConfigResponseWindowsSetupStateSetupState,
    #[serde(rename = "setupComplete")]
    pub setup_complete: bool,
    #[serde(rename = "setupIssues")]
    pub setup_issues: Vec<String>,
    #[serde(rename = "isExplicitlyConfigured")]
    pub is_explicitly_configured: bool,
    #[doc = "SandboxWindowsHelperPathsSchema"]
    #[serde(rename = "helperPaths")]
    pub helper_paths: SandboxConfigResponseWindowsSetupStateHelperPaths,
    #[doc = "SandboxWindowsHelperAvailabilitySchema"]
    #[serde(rename = "helperAvailability")]
    pub helper_availability: SandboxConfigResponseWindowsSetupStateHelperAvailability,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseFsReadConfig {
    #[serde(rename = "denyOnly")]
    pub deny_only: Vec<String>,
    #[serde(
        rename = "allowWithinDeny",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub allow_within_deny: Option<Vec<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseFsWriteConfig {
    #[serde(rename = "allowOnly")]
    pub allow_only: Vec<String>,
    #[serde(rename = "denyWithinAllow")]
    pub deny_within_allow: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SandboxConfigResponseNetworkConfig {
    #[serde(
        rename = "allowedHosts",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub allowed_hosts: Option<Vec<String>>,
    #[serde(
        rename = "deniedHosts",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub denied_hosts: Option<Vec<String>>,
}

#[doc = "SandboxConfigResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SandboxConfigResponse"))]
pub struct SandboxConfigResponse {
    pub enabled: bool,
    #[serde(rename = "autoAllowBashIfSandboxed")]
    pub auto_allow_bash_if_sandboxed: bool,
    #[serde(rename = "allowUnsandboxedCommands")]
    pub allow_unsandboxed_commands: bool,
    #[serde(rename = "windowsMode")]
    pub windows_mode: SandboxConfigResponseWindowsMode,
    #[serde(rename = "excludedCommands")]
    pub excluded_commands: Vec<String>,
    #[serde(rename = "isLocked")]
    pub is_locked: bool,
    #[serde(rename = "isSupportedPlatform")]
    pub is_supported_platform: bool,
    #[doc = "SandboxDependenciesSchema"]
    pub dependencies: SandboxConfigResponseDependencies,
    #[doc = "SandboxWindowsSetupStateSchema"]
    #[serde(
        rename = "windowsSetupState",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(
        with = "crate::openapi_support::NullableUnion<SandboxConfigResponseWindowsSetupState>"
    )]
    pub windows_setup_state: Option<SandboxConfigResponseWindowsSetupState>,
    #[serde(rename = "isPlatformInEnabledList")]
    pub is_platform_in_enabled_list: bool,
    #[doc = "SandboxFsReadConfigSchema"]
    #[serde(
        rename = "fsReadConfig",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<SandboxConfigResponseFsReadConfig>")]
    pub fs_read_config: Option<SandboxConfigResponseFsReadConfig>,
    #[doc = "SandboxFsWriteConfigSchema"]
    #[serde(
        rename = "fsWriteConfig",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<SandboxConfigResponseFsWriteConfig>")]
    pub fs_write_config: Option<SandboxConfigResponseFsWriteConfig>,
    #[doc = "SandboxNetworkConfigSchema"]
    #[serde(
        rename = "networkConfig",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<SandboxConfigResponseNetworkConfig>")]
    pub network_config: Option<SandboxConfigResponseNetworkConfig>,
    #[serde(
        rename = "allowUnixSockets",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<Vec<String>>")]
    pub allow_unix_sockets: Option<Vec<String>>,
    #[serde(rename = "linuxGlobPatternWarnings")]
    pub linux_glob_pattern_warnings: Vec<String>,
    #[serde(rename = "shouldAllowManagedDomainsOnly")]
    pub should_allow_managed_domains_only: bool,
}

#[doc = "SandboxSetResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SandboxSetResponse"))]
pub struct SandboxSetResponse {
    pub success: bool,
    #[serde(rename = "excludedCommands")]
    pub excluded_commands: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxSetupResponseMode {
    #[serde(rename = "elevated")]
    Elevated,
    #[serde(rename = "unelevated")]
    Unelevated,
    #[serde(rename = "disabled")]
    Disabled,
}

#[doc = "SandboxSetupResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SandboxSetupResponse"))]
pub struct SandboxSetupResponse {
    pub success: bool,
    pub mode: SandboxSetupResponseMode,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[doc = "GET /sandbox/config (`sandbox.getConfig`). 200 application/json. Sandbox config and status"]
pub type SandboxGetConfigResponse200 = crate::responses::sandbox::SandboxConfigResponse;

#[doc = "POST /sandbox/set (`sandbox.set`). 200 application/json. Update result"]
pub type SandboxSetResponse200 = crate::responses::sandbox::SandboxSetResponse;

#[doc = "POST /sandbox/setup (`sandbox.setup`). 200 application/json. Setup result"]
pub type SandboxSetupResponse200 = crate::responses::sandbox::SandboxSetupResponse;
