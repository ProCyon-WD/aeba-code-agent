#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ModelQuotaResponseQuotasItem {
    #[doc = "配额类型: TPD(每日) | TPH(每小时) | TPM(每分钟)"]
    #[serde(rename = "type")]
    pub field_type: String,
    #[doc = "已用 token"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub used_quota: f64,
    #[doc = "总额度"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_quota: f64,
    #[doc = "剩余额度"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub remaining_quota: f64,
    #[doc = "使用百分比"]
    #[serde(rename = "usagePercentage")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub usage_percentage: f64,
    #[doc = "重置时间"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reset_at: Option<String>,
    #[doc = "使用比率（字符串格式）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub usage_ratio: Option<String>,
    #[doc = "配额周期开始时间"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub period_start: Option<String>,
    #[doc = "配额周期结束时间"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub period_end: Option<String>,
}

#[doc = "ModelQuotaResponse"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ModelQuotaResponse"))]
pub struct ModelQuotaResponse {
    pub quotas: Vec<ModelQuotaResponseQuotasItem>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message_ch: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message_en: Option<String>,
}

#[doc = "ModelsWorkspaceResponse"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ModelsWorkspaceResponse"))]
pub struct ModelsWorkspaceResponse {
    #[doc = "当前工作目录是否为 KIA 仓库"]
    pub is_kia_repository: bool,
    #[doc = "外部 AI 工具是否被禁用"]
    pub external_ai_tools_disabled: bool,
    #[doc = "内部 AI 工具是否被禁用"]
    pub internal_ai_tools_disabled: bool,
}

#[doc = "GET /model/{modelId}/quota (`model.quota`). 200 application/json. 模型配额信息"]
pub type ModelQuotaResponse200 = crate::responses::model::ModelQuotaResponse;

#[doc = "GET /model/workspace (`models.workspace`). 200 application/json. 工作空间模型拦截状态"]
pub type ModelsWorkspaceResponse200 = crate::responses::model::ModelsWorkspaceResponse;
