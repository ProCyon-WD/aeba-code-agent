#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SkillGetPath {
    pub name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum SkillGetQueryScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "additional")]
    Additional,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "userPlugin")]
    UserPlugin,
    #[serde(rename = "projectPlugin")]
    ProjectPlugin,
    #[serde(rename = "localPlugin")]
    LocalPlugin,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SkillGetQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("default" = "user"))]
    pub scope: Option<SkillGetQueryScope>,
    #[serde(
        rename = "pluginName",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub plugin_name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub location: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
}
