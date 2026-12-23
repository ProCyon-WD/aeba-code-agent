#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum PluginEnableScope {
    User,
    Additional,
    Project,
    Local,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PluginEnableRequest"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct PluginEnableRequest {
    /// 插件 ID（name@marketplace 格式或内置插件名）
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    /// true 启用，false 禁用
    pub enabled: bool,
    /// 显式指定写入 scope；不传时自动检测最具体的 scope
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<PluginEnableScope>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
    #[serde(
        flatten,
        serialize_with = "PluginEnableRequest::serialize_additional_properties"
    )]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
}
impl PluginEnableRequest {
    fn serialize_additional_properties<S: serde::Serializer>(
        fields: &std::collections::BTreeMap<String, serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &["pluginId", "enabled", "scope", "directory", "workspace"],
            serializer,
        )
    }
}
