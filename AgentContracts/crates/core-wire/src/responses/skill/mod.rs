#[doc = "skill 作用域"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SkillDetailDataScope {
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
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SkillDetailData"))]
pub struct SkillDetailData {
    #[doc = "skill 唯一标识名"]
    pub id: String,
    #[doc = "skill 描述文本"]
    pub description: String,
    #[doc = "skill 作用域"]
    pub scope: SkillDetailDataScope,
    #[doc = "插件名（非插件加载时为空字符串）"]
    #[serde(rename = "pluginName")]
    pub plugin_name: String,
    #[doc = "SKILL.md 文件绝对路径"]
    pub location: String,
    #[doc = "SKILL.md 正文内容（去除 frontmatter，已截断）"]
    pub content: String,
    #[doc = "内容是否被截断"]
    pub truncated: bool,
    #[doc = "原始正文行数（截断前）"]
    #[serde(rename = "originalLines")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub original_lines: f64,
    #[doc = "原始正文字符数（截断前）"]
    #[serde(rename = "originalChars")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub original_chars: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SkillDetailResponse"))]
pub struct SkillDetailResponse {
    #[doc = "读取是否成功，HTTP 200 时始终为 true"]
    pub success: bool,
    #[doc = "结果描述文本"]
    pub message: String,
    pub data: crate::responses::skill::SkillDetailData,
}

#[doc = "GET /skill/{name} (`skill.get`). 200 application/json. skill 详情"]
pub type SkillGetResponse200 = crate::responses::skill::SkillDetailResponse;
