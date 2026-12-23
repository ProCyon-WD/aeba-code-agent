#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum SandboxSetRequestWindowsMode {
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
pub struct SandboxSetRequestExcludedCommands {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub add: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub remove: Option<Vec<String>>,
    #[serde(
        flatten,
        serialize_with = "SandboxSetRequestExcludedCommands::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl SandboxSetRequestExcludedCommands {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &["add", "remove"],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for SandboxSetRequestExcludedCommands {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("SandboxSetRequestExcludedCommands")
            .field("add", &self.add)
            .field("remove", &self.remove)
            .finish_non_exhaustive()
    }
}

#[doc = "SandboxSetRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SandboxSetRequest"))]
pub struct SandboxSetRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub enabled: Option<bool>,
    #[serde(
        rename = "autoAllowBashIfSandboxed",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub auto_allow_bash_if_sandboxed: Option<bool>,
    #[serde(
        rename = "allowUnsandboxedCommands",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub allow_unsandboxed_commands: Option<bool>,
    #[serde(
        rename = "windowsMode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub windows_mode: Option<SandboxSetRequestWindowsMode>,
    #[serde(
        rename = "excludedCommands",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(transform = crate::openapi_support::implicit_additional_properties)]
    pub excluded_commands: Option<SandboxSetRequestExcludedCommands>,
    #[doc = "目标工作目录（写入非当前 cwd 的 projectSettings/localSettings sandbox 配置）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "目标 workspace ID（与 directory 二选一，通过 workspaceId 反查 cwd）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SandboxSetupRequestWindowsMode {
    #[serde(rename = "elevated")]
    Elevated,
    #[serde(rename = "unelevated")]
    Unelevated,
}

#[doc = "SandboxSetupRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SandboxSetupRequest"))]
pub struct SandboxSetupRequest {
    #[serde(rename = "windowsMode")]
    pub windows_mode: SandboxSetupRequestWindowsMode,
    #[doc = "目标工作目录（按 cwd 加载 sandbox 运行时配置）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "目标 workspace ID（与 directory 二选一，通过 workspaceId 反查 cwd）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "POST /sandbox/set (`sandbox.set`)."]
pub type SandboxSetBody = crate::requests::sandbox::SandboxSetRequest;

#[doc = "POST /sandbox/setup (`sandbox.setup`)."]
pub type SandboxSetupBody = crate::requests::sandbox::SandboxSetupRequest;
