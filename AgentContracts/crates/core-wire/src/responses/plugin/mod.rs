#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PluginEnableResponse"))]
#[serde(deny_unknown_fields)]
pub struct PluginEnableResponse {
    /// 是否成功
    pub success: bool,
    /// 提示信息
    pub message: String,
    /// 解析后的插件 ID
    #[serde(rename = "pluginId")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub plugin_id: Option<String>,
    /// 实际写入的 scope
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<String>,
    /// 声明依赖此插件的反向依赖列表
    #[serde(rename = "reverseDependents")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reverse_dependents: Option<Vec<String>>,
}
