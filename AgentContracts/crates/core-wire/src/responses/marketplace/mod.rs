#[doc = "市场来源位置摘要"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceSourceSummary"))]
pub struct MarketplaceSourceSummary {
    #[doc = "来源类型: url|github|git|npm|file|directory|hostPattern|pathPattern|settings"]
    pub source: String,
    #[doc = "URL（url/git 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub url: Option<String>,
    #[doc = "GitHub 仓库标识 owner/repo（github 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub repo: Option<String>,
    #[doc = "Git 分支或标签"]
    #[serde(
        rename = "ref",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_ref: Option<String>,
    #[doc = "本地路径（file/directory 来源）或子目录路径（github/git 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub path: Option<String>,
    #[doc = "npm 包名（npm 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub package: Option<String>,
    #[doc = "Git sparse checkout 路径（github/git 来源）"]
    #[serde(
        rename = "sparsePaths",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub sparse_paths: Option<Vec<String>>,
    #[doc = "主机匹配模式（hostPattern 来源）"]
    #[serde(
        rename = "hostPattern",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub host_pattern: Option<String>,
    #[doc = "路径匹配模式（pathPattern 来源）"]
    #[serde(
        rename = "pathPattern",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub path_pattern: Option<String>,
    #[doc = "内联市场名称（settings 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub name: Option<String>,
}

#[doc = "市场摘要（不含插件列表）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceSummary"))]
pub struct MarketplaceSummary {
    #[doc = "市场名称"]
    pub name: String,
    #[doc = "市场来源位置"]
    pub source: crate::responses::marketplace::MarketplaceSourceSummary,
    #[doc = "本地缓存路径"]
    #[serde(rename = "installLocation")]
    pub install_location: String,
    #[doc = "上次刷新时间（ISO 8601）"]
    #[serde(rename = "lastUpdated")]
    pub last_updated: String,
    #[doc = "是否启动时自动刷新"]
    #[serde(
        rename = "autoUpdate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub auto_update: Option<bool>,
}

#[doc = "市场列表响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceListResponse"))]
pub struct MarketplaceListResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "已注册市场摘要列表"]
    pub marketplaces: Vec<crate::responses::marketplace::MarketplaceSummary>,
    #[doc = "市场总数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
}

#[doc = "市场维护者信息"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceOwner"))]
pub struct MarketplaceOwner {
    #[doc = "作者或组织名"]
    pub name: String,
    #[doc = "网站或主页 URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub url: Option<String>,
    #[doc = "联系邮箱"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub email: Option<String>,
}

#[doc = "市场内插件摘要（精简）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplacePluginSummary"))]
pub struct MarketplacePluginSummary {
    #[doc = "插件唯一标识符"]
    pub name: String,
    #[doc = "插件简短说明"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    #[doc = "语义版本号"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "分类标签"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub category: Option<String>,
    #[doc = "搜索标签"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tags: Option<Vec<String>>,
}

#[doc = "市场详情（含插件精简列表）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceDetail"))]
pub struct MarketplaceDetail {
    #[doc = "市场名称"]
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::marketplace::MarketplaceOwner")]
    pub owner: Option<crate::responses::marketplace::MarketplaceOwner>,
    #[doc = "市场描述"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    #[doc = "市场版本"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "是否启动时自动刷新"]
    #[serde(
        rename = "autoUpdate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub auto_update: Option<bool>,
    #[doc = "上次刷新时间（ISO 8601）"]
    #[serde(rename = "lastUpdated")]
    pub last_updated: String,
    #[doc = "市场内的插件精简列表"]
    pub plugins: Vec<crate::responses::marketplace::MarketplacePluginSummary>,
}

#[doc = "市场详情响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceDetailResponse"))]
pub struct MarketplaceDetailResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "市场详情"]
    pub marketplace: crate::responses::marketplace::MarketplaceDetail,
}

#[doc = "插件来源摘要"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PluginSourceSummary"))]
pub struct PluginSourceSummary {
    #[doc = "来源类型: npm|pip|url|github|git-subdir 或相对路径字符串"]
    pub source: String,
    #[doc = "包名（npm/pip 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub package: Option<String>,
    #[doc = "版本号"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "注册中心 URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub registry: Option<String>,
    #[doc = "URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub url: Option<String>,
    #[doc = "GitHub 仓库标识"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub repo: Option<String>,
    #[doc = "Git 分支或标签"]
    #[serde(
        rename = "ref",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_ref: Option<String>,
    #[doc = "Git 提交 SHA"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub sha: Option<String>,
    #[doc = "子目录路径（git-subdir 来源）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub path: Option<String>,
}

#[doc = "插件作者信息"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct MarketplacePluginDetailAuthor {
    #[doc = "作者名"]
    pub name: String,
    #[doc = "网站或主页 URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub url: Option<String>,
    #[doc = "联系邮箱"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub email: Option<String>,
}

#[doc = "市场内插件详情"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplacePluginDetail"))]
pub struct MarketplacePluginDetail {
    #[doc = "插件唯一标识符"]
    pub name: String,
    #[doc = "插件简短说明"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    #[doc = "语义版本号"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "分类标签"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub category: Option<String>,
    #[doc = "搜索标签"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tags: Option<Vec<String>>,
    #[doc = "插件来源位置"]
    pub source: crate::responses::marketplace::PluginSourceSummary,
    #[doc = "是否要求磁盘清单存在"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub strict: Option<bool>,
    #[doc = "插件作者信息"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub author: Option<MarketplacePluginDetailAuthor>,
    #[doc = "插件发现关键词"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub keywords: Option<Vec<String>>,
    #[doc = "依赖的插件名列表"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub dependencies: Option<Vec<String>>,
    #[doc = "插件主页 URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub homepage: Option<String>,
    #[doc = "源代码仓库 URL"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub repository: Option<String>,
    #[doc = "SPDX 许可证标识"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub license: Option<String>,
}

#[doc = "插件详情响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplacePluginDetailResponse"))]
pub struct MarketplacePluginDetailResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "插件详情"]
    pub plugin: crate::responses::marketplace::MarketplacePluginDetail,
}

#[doc = "添加市场响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceAddResponse"))]
pub struct MarketplaceAddResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "实际注册的市场名称（由 marketplace.json 决定）"]
    #[serde(rename = "marketplaceName")]
    pub marketplace_name: String,
    #[doc = "true 表示该源已存在，跳过克隆"]
    #[serde(rename = "alreadyMaterialized")]
    pub already_materialized: bool,
}

#[doc = "移除市场响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceRemoveResponse"))]
pub struct MarketplaceRemoveResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "提示信息"]
    pub message: String,
}

#[doc = "刷新市场响应"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceRefreshResponse"))]
pub struct MarketplaceRefreshResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "提示信息"]
    pub message: String,
}

#[doc = "GET /marketplaces (`marketplace.list`). 200 application/json. 已注册市场摘要列表"]
pub type MarketplaceListResponse200 = crate::responses::marketplace::MarketplaceListResponse;

#[doc = "POST /marketplaces (`marketplace.add`). 200 application/json. 添加结果"]
pub type MarketplaceAddResponse200 = crate::responses::marketplace::MarketplaceAddResponse;

#[doc = "GET /marketplaces/{marketplaceName} (`marketplace.detail`). 200 application/json. 市场详情（含插件精简列表）"]
pub type MarketplaceDetailResponse200 = crate::responses::marketplace::MarketplaceDetailResponse;

#[doc = "DELETE /marketplaces/{marketplaceName} (`marketplace.remove`). 200 application/json. 移除结果"]
pub type MarketplaceRemoveResponse200 = crate::responses::marketplace::MarketplaceRemoveResponse;

#[doc = "GET /marketplaces/{marketplaceName}/plugins/{pluginName} (`marketplace.plugin.detail`). 200 application/json. 插件详情"]
pub type MarketplacePluginDetailResponse200 =
    crate::responses::marketplace::MarketplacePluginDetailResponse;

#[doc = "POST /marketplaces/{marketplaceName}/refresh (`marketplace.refresh`). 200 application/json. 刷新结果"]
pub type MarketplaceRefreshResponse200 = crate::responses::marketplace::MarketplaceRefreshResponse;

/// 设置市场自动更新响应
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceAutoUpdateResponse"))]
#[serde(deny_unknown_fields)]
pub struct MarketplaceAutoUpdateResponse {
    /// 操作是否成功
    pub success: bool,
    /// 提示信息
    pub message: String,
}
