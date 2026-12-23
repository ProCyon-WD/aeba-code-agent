#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalToCopyItem {
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalConflictsItemVariant1 {
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
    #[serde(
        rename = "sourceHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub source_hash: Option<String>,
    #[serde(
        rename = "targetHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub target_hash: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalConflictsItemVariant2DiffsItem {
    pub field: String,
    #[serde(rename = "sourceValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub source_value: ::serde_json::Value,
    #[serde(rename = "targetValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub target_value: ::serde_json::Value,
    #[serde(rename = "mergeRule")]
    pub merge_rule: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalConflictsItemVariant2 {
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
    #[serde(
        rename = "sourceHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub source_hash: Option<String>,
    #[serde(
        rename = "targetHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub target_hash: Option<String>,
    pub diffs: Vec<AssetScanResponseGlobalConflictsItemVariant2DiffsItem>,
    #[serde(rename = "canMerge")]
    pub can_merge: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(inline)]
pub enum AssetScanResponseGlobalConflictsItem {
    Variant1(AssetScanResponseGlobalConflictsItemVariant1),
    Variant2(AssetScanResponseGlobalConflictsItemVariant2),
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalMissingItem {
    pub source: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobalDisabledItem {
    pub source: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
    #[serde(rename = "agentName")]
    pub agent_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseGlobal {
    #[serde(rename = "toCopy")]
    pub to_copy: Vec<AssetScanResponseGlobalToCopyItem>,
    pub conflicts: Vec<AssetScanResponseGlobalConflictsItem>,
    pub missing: Vec<AssetScanResponseGlobalMissingItem>,
    pub disabled: Vec<AssetScanResponseGlobalDisabledItem>,
    #[serde(rename = "skippedExisting")]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    #[schemars(transform = crate::openapi_support::unformatted_map_values)]
    pub skipped_existing: ::std::collections::BTreeMap<String, f64>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseConfigConflictDiffsItem {
    pub field: String,
    #[serde(rename = "sourceValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub source_value: ::serde_json::Value,
    #[serde(rename = "targetValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub target_value: ::serde_json::Value,
    #[serde(rename = "mergeRule")]
    pub merge_rule: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseConfigConflict {
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
    #[serde(
        rename = "sourceHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub source_hash: Option<String>,
    #[serde(
        rename = "targetHash",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub target_hash: Option<String>,
    pub diffs: Vec<AssetScanResponseConfigConflictDiffsItem>,
    #[serde(rename = "canMerge")]
    pub can_merge: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseExtensionsToConvertItem {
    pub name: String,
    pub path: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseExtensionsConflictsItem {
    pub name: String,
    pub source: String,
    pub target: String,
    #[serde(rename = "sourceHash")]
    pub source_hash: String,
    #[serde(rename = "targetHash")]
    pub target_hash: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseExtensionsWarningsItem {
    pub name: String,
    #[schemars(transform = crate::openapi_support::unconstrained_items)]
    pub warnings: Vec<::serde_json::Value>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseExtensionsMissingItem {
    pub name: String,
    pub error: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseExtensions {
    #[serde(rename = "toConvert")]
    pub to_convert: Vec<AssetScanResponseExtensionsToConvertItem>,
    pub conflicts: Vec<AssetScanResponseExtensionsConflictsItem>,
    pub warnings: Vec<AssetScanResponseExtensionsWarningsItem>,
    pub missing: Vec<AssetScanResponseExtensionsMissingItem>,
}

#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProvidersProvidersItem {
    pub key: String,
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub source: ::serde_json::Value,
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub converted: ::serde_json::Value,
    #[serde(rename = "alreadyExists")]
    pub already_exists: bool,
}
impl ::std::fmt::Debug for AssetScanResponseProvidersProvidersItem {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("AssetScanResponseProvidersProvidersItem")
            .field("source", &self.source)
            .field("converted", &self.converted)
            .field("already_exists", &self.already_exists)
            .finish_non_exhaustive()
    }
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProviders {
    pub providers: Vec<AssetScanResponseProvidersProvidersItem>,
    #[serde(
        rename = "activeProvider",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub active_provider: Option<String>,
    #[serde(rename = "hasExistingActiveProvider")]
    pub has_existing_active_provider: bool,
    #[serde(rename = "totalCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_count: f64,
    #[serde(rename = "conflictCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub conflict_count: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProjectToCopyItem {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub layer: f64,
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    pub description: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProjectConflictsItem {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub layer: f64,
    pub source: String,
    pub target: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    #[serde(rename = "sourceHash")]
    pub source_hash: String,
    #[serde(rename = "targetHash")]
    pub target_hash: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProjectMcpConflictsItemDiffsItem {
    pub field: String,
    #[serde(rename = "sourceValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub source_value: ::serde_json::Value,
    #[serde(rename = "targetValue")]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub target_value: ::serde_json::Value,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProjectMcpConflictsItem {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub layer: f64,
    #[serde(rename = "targetMcpJson")]
    pub target_mcp_json: String,
    pub diffs: Vec<AssetScanResponseProjectMcpConflictsItemDiffsItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProjectDisabledItem {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub layer: f64,
    pub source: String,
    #[serde(rename = "assetKey")]
    pub asset_key: String,
    #[serde(rename = "agentName")]
    pub agent_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetScanResponseProject {
    #[schemars(transform = crate::openapi_support::unconstrained_items)]
    pub layers: Vec<::serde_json::Value>,
    #[serde(rename = "toCopy")]
    pub to_copy: Vec<AssetScanResponseProjectToCopyItem>,
    pub conflicts: Vec<AssetScanResponseProjectConflictsItem>,
    #[serde(rename = "mcpConflicts")]
    pub mcp_conflicts: Vec<AssetScanResponseProjectMcpConflictsItem>,
    pub disabled: Vec<AssetScanResponseProjectDisabledItem>,
    #[serde(rename = "skippedExisting")]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    #[schemars(transform = crate::openapi_support::unformatted_map_values)]
    pub skipped_existing: ::std::collections::BTreeMap<String, f64>,
}

#[doc = "AssetScanResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AssetScanResponse"))]
pub struct AssetScanResponse {
    #[serde(rename = "sourceExists")]
    pub source_exists: bool,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetScanResponseGlobal>")]
    pub global: Option<AssetScanResponseGlobal>,
    #[serde(
        rename = "configConflict",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetScanResponseConfigConflict>")]
    pub config_conflict: Option<AssetScanResponseConfigConflict>,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetScanResponseExtensions>")]
    pub extensions: Option<AssetScanResponseExtensions>,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetScanResponseProviders>")]
    pub providers: Option<AssetScanResponseProviders>,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetScanResponseProject>")]
    pub project: Option<AssetScanResponseProject>,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub error: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateResponseSummaryDetailsItemStatus {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "error")]
    Error,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseSummaryDetailsItem {
    #[serde(rename = "type")]
    pub field_type: String,
    pub source: String,
    pub target: String,
    pub status: AssetMigrateResponseSummaryDetailsItemStatus,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reason: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseSummary {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub success: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub skipped: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub errors: f64,
    pub details: Vec<AssetMigrateResponseSummaryDetailsItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateResponseConfigMergeResultStatus {
    #[serde(rename = "merged")]
    Merged,
    #[serde(rename = "source_only")]
    SourceOnly,
    #[serde(rename = "target_only")]
    TargetOnly,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "error")]
    Error,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseConfigMergeResult {
    pub status: AssetMigrateResponseConfigMergeResultStatus,
    #[serde(rename = "mergedFields")]
    pub merged_fields: Vec<String>,
    #[serde(rename = "skippedFields")]
    pub skipped_fields: Vec<String>,
    #[serde(rename = "addedFields")]
    pub added_fields: Vec<String>,
    #[serde(rename = "preservedFields")]
    pub preserved_fields: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub error: Option<Option<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateResponseExtensionSummaryDetailsItemStatus {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseExtensionSummaryDetailsItem {
    pub name: String,
    pub status: AssetMigrateResponseExtensionSummaryDetailsItemStatus,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reason: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseExtensionSummary {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub converted: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub skipped: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub failed: f64,
    #[schemars(transform = crate::openapi_support::unconstrained_items)]
    pub warnings: Vec<::serde_json::Value>,
    pub installed: bool,
    pub details: Vec<AssetMigrateResponseExtensionSummaryDetailsItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AssetMigrateResponseProjectSummaryDetailsItemStatus {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "error")]
    Error,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseProjectSummaryDetailsItem {
    #[serde(rename = "type")]
    pub field_type: String,
    pub source: String,
    pub target: String,
    pub status: AssetMigrateResponseProjectSummaryDetailsItemStatus,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reason: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseProjectSummary {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub success: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub skipped: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub errors: f64,
    pub details: Vec<AssetMigrateResponseProjectSummaryDetailsItem>,
    #[serde(rename = "extensionResults")]
    #[schemars(transform = crate::openapi_support::unconstrained_items)]
    pub extension_results: Vec<::serde_json::Value>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AssetMigrateResponseProviderSummary {
    #[serde(rename = "migratedProviders")]
    pub migrated_providers: Vec<String>,
    #[serde(rename = "skippedProviders")]
    pub skipped_providers: Vec<String>,
    #[serde(
        rename = "activeProvider",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub active_provider: Option<Option<String>>,
    #[serde(rename = "lostFieldsSummary")]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub lost_fields_summary: ::std::collections::BTreeMap<String, Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub error: Option<Option<String>>,
}

#[doc = "AssetMigrateResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AssetMigrateResponse"))]
pub struct AssetMigrateResponse {
    pub summary: AssetMigrateResponseSummary,
    #[serde(
        rename = "configMergeResult",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(
        with = "crate::openapi_support::NullableUnion<AssetMigrateResponseConfigMergeResult>"
    )]
    pub config_merge_result: Option<AssetMigrateResponseConfigMergeResult>,
    #[serde(
        rename = "extensionSummary",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(
        with = "crate::openapi_support::NullableUnion<AssetMigrateResponseExtensionSummary>"
    )]
    pub extension_summary: Option<AssetMigrateResponseExtensionSummary>,
    #[serde(
        rename = "projectSummary",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<AssetMigrateResponseProjectSummary>")]
    pub project_summary: Option<AssetMigrateResponseProjectSummary>,
    #[serde(
        rename = "providerSummary",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(
        with = "crate::openapi_support::NullableUnion<AssetMigrateResponseProviderSummary>"
    )]
    pub provider_summary: Option<AssetMigrateResponseProviderSummary>,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub error: Option<String>,
}

#[doc = "POST /assets/from-oc/scan (`assets.from_oc_scan`). 200 application/json. 扫描结果"]
pub type AssetsFromOcScanResponse200 = crate::responses::assets::AssetScanResponse;

#[doc = "POST /assets/from-oc/migrate (`assets.from_oc_migrate`). 200 application/json. 迁移结果"]
pub type AssetsFromOcMigrateResponse200 = crate::responses::assets::AssetMigrateResponse;
