#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AssetMigrateRequestConfigDecision {
    #[serde(rename = "mergeConfig")]
    MergeConfig,
    #[serde(rename = "skipConfig")]
    SkipConfig,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateRequestConflictDecisionsValue {
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "overwrite")]
    Overwrite,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AssetMigrateRequestDisabledDecision {
    #[serde(rename = "skipAll")]
    SkipAll,
    #[serde(rename = "migrateAll")]
    MigrateAll,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AssetMigrateRequestExtensionDecision {
    #[serde(rename = "skipAll")]
    SkipAll,
    #[serde(rename = "overwriteAll")]
    OverwriteAll,
    #[serde(rename = "skip")]
    Skip,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AssetMigrateRequestProviderDecision {
    #[serde(rename = "migrateAll")]
    MigrateAll,
    #[serde(rename = "skipAll")]
    SkipAll,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateRequestProjectConflictDecisionsValue {
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "overwrite")]
    Overwrite,
}

#[doc = "AssetMigrateRequestSchema"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AssetMigrateRequest"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct AssetMigrateRequest {
    #[serde(
        rename = "configDecision",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub config_decision: Option<AssetMigrateRequestConfigDecision>,
    #[serde(
        rename = "conflictDecisions",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub conflict_decisions:
        Option<::std::collections::BTreeMap<String, AssetMigrateRequestConflictDecisionsValue>>,
    #[serde(
        rename = "disabledDecision",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub disabled_decision: Option<AssetMigrateRequestDisabledDecision>,
    #[serde(
        rename = "extensionDecision",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub extension_decision: Option<AssetMigrateRequestExtensionDecision>,
    #[serde(
        rename = "providerDecision",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub provider_decision: Option<AssetMigrateRequestProviderDecision>,
    #[serde(
        rename = "projectConflictDecisions",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub project_conflict_decisions: Option<
        ::std::collections::BTreeMap<String, AssetMigrateRequestProjectConflictDecisionsValue>,
    >,
    #[serde(
        flatten,
        serialize_with = "AssetMigrateRequest::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl AssetMigrateRequest {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &[
                "configDecision",
                "conflictDecisions",
                "disabledDecision",
                "extensionDecision",
                "providerDecision",
                "projectConflictDecisions",
            ],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for AssetMigrateRequest {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("AssetMigrateRequest")
            .field("config_decision", &self.config_decision)
            .field("conflict_decisions", &self.conflict_decisions)
            .field("disabled_decision", &self.disabled_decision)
            .field("extension_decision", &self.extension_decision)
            .field("provider_decision", &self.provider_decision)
            .field(
                "project_conflict_decisions",
                &self.project_conflict_decisions,
            )
            .finish_non_exhaustive()
    }
}

#[doc = "POST /assets/from-oc/migrate (`assets.from_oc_migrate`)."]
pub type AssetsFromOcMigrateBody = crate::requests::assets::AssetMigrateRequest;
