#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamSetMemberModeResponseChangesItem {
    pub member_name: String,
    pub mode: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamSetMemberModeResponse"))]
pub struct TeamSetMemberModeResponse {
    pub success: bool,
    pub team_name: String,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub updated_count: f64,
    pub changes: Vec<TeamSetMemberModeResponseChangesItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamSummary"))]
pub struct TeamSummary {
    #[doc = "Team 名称"]
    pub name: String,
    #[doc = "成员总数（不含 team-lead）"]
    #[serde(rename = "memberCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub member_count: f64,
    #[doc = "运行中的成员数"]
    #[serde(rename = "runningCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub running_count: f64,
    #[doc = "空闲的成员数"]
    #[serde(rename = "idleCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub idle_count: f64,
}

pub type TeamListResponse = Vec<crate::responses::team::TeamSummary>;

#[derive(schemars::JsonSchema)]
#[schemars(rename = "TeamListResponse", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct TeamListResponseSchema(pub TeamListResponse);

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamMemberShutdownResponse"))]
pub struct TeamMemberShutdownResponse {
    #[doc = "Team 名称"]
    pub team_name: String,
    #[doc = "Teammate 名称"]
    pub member_name: String,
    #[doc = "关闭状态"]
    pub status: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamMemberTerminateResponse"))]
pub struct TeamMemberTerminateResponse {
    #[doc = "Team 名称"]
    pub team_name: String,
    #[doc = "Teammate 名称"]
    pub member_name: String,
    #[doc = "终止状态"]
    pub status: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamMessageResponse"))]
pub struct TeamMessageResponse {
    pub success: crate::LiteralBool<true>,
    #[serde(rename = "recipientName")]
    pub recipient_name: String,
}

#[doc = "GET /team (`team.list`). 200 application/json. Team 列表"]
pub type TeamListResponse200 = crate::responses::team::TeamListResponse;

#[doc = "POST /team/{teamName}/members/{memberName}/shutdown (`team.member.shutdown`). 200 application/json. 关闭结果"]
pub type TeamMemberShutdownResponse200 = crate::responses::team::TeamMemberShutdownResponse;

#[doc = "DELETE /team/{teamName}/members/{memberName} (`team.member.terminate`). 200 application/json. 终止结果"]
pub type TeamMemberTerminateResponse200 = crate::responses::team::TeamMemberTerminateResponse;

#[doc = "PUT /team/{teamName}/members/modes (`team.set_member_modes`). 200 application/json. 批量设置成功。返回 team_name/updated_count/changes。"]
pub type TeamSetMemberModesResponse200 = crate::responses::team::TeamSetMemberModeResponse;

#[doc = "POST /team/{teamName}/messages (`team.sendMessage`). 200 application/json. 发送结果"]
pub type TeamSendMessageResponse200 = crate::responses::team::TeamMessageResponse;
