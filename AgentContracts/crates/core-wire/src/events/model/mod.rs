#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::singleton_const, transform = crate::openapi_support::implicit_type)]
pub enum EventModelChangedType {
    #[serde(rename = "model.changed")]
    ModelChanged,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct EventModelChangedProperties {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    pub model: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub provider: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[serde(deny_unknown_fields)]
pub struct EventModelChanged {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: EventModelChangedType,
    pub properties: EventModelChangedProperties,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::singleton_const, transform = crate::openapi_support::implicit_type)]
pub enum EventModelPermissionLostType {
    #[serde(rename = "model.permission.lost")]
    ModelPermissionLost,
}

#[derive(
    schemars::JsonSchema,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    ::serde::Deserialize,
    ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(rename_all = "snake_case")]
pub enum EventModelPermissionLostPropertiesReason {
    PermissionLost,
    ModelNotInCatalog,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct EventModelPermissionLostProperties {
    pub session_id: String,
    pub model: String,
    pub reason: EventModelPermissionLostPropertiesReason,
    pub message: String,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[serde(deny_unknown_fields)]
pub struct EventModelPermissionLost {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: EventModelPermissionLostType,
    pub properties: EventModelPermissionLostProperties,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::singleton_const, transform = crate::openapi_support::implicit_type)]
pub enum EventModelPermissionRestoredType {
    #[serde(rename = "model.permission.restored")]
    ModelPermissionRestored,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct EventModelPermissionRestoredProperties {
    pub session_id: String,
    pub model: String,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[serde(deny_unknown_fields)]
pub struct EventModelPermissionRestored {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: EventModelPermissionRestoredType,
    pub properties: EventModelPermissionRestoredProperties,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::singleton_const, transform = crate::openapi_support::implicit_type)]
pub enum EventModelCatalogEmptyType {
    #[serde(rename = "model.catalog.empty")]
    ModelCatalogEmpty,
}

#[derive(
    schemars::JsonSchema,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    ::serde::Deserialize,
    ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(rename_all = "snake_case")]
pub enum EventModelCatalogEmptyPropertiesReason {
    CatalogFetchFailed,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct EventModelCatalogEmptyProperties {
    pub session_id: String,
    pub reason: EventModelCatalogEmptyPropertiesReason,
    pub message: String,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[serde(deny_unknown_fields)]
pub struct EventModelCatalogEmpty {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: EventModelCatalogEmptyType,
    pub properties: EventModelCatalogEmptyProperties,
}
