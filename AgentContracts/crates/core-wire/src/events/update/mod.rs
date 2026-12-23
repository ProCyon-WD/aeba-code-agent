#[doc = "帧类型：下载进度"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum UpdateDownloadProgressFrameType {
    #[serde(rename = "progress")]
    Progress,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateDownloadProgressFrame"))]
pub struct UpdateDownloadProgressFrame {
    #[doc = "帧类型：下载进度"]
    #[serde(rename = "type")]
    pub field_type: UpdateDownloadProgressFrameType,
    #[doc = "下载百分比 0-100"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub percent: f64,
    #[doc = "已下载字节数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub downloaded: f64,
    #[doc = "总字节数（未知时为 0）"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
}

#[doc = "帧类型：下载完成"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum UpdateDownloadCompleteFrameType {
    #[serde(rename = "complete")]
    Complete,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateDownloadCompleteFrame"))]
pub struct UpdateDownloadCompleteFrame {
    #[doc = "帧类型：下载完成"]
    #[serde(rename = "type")]
    pub field_type: UpdateDownloadCompleteFrameType,
    #[doc = "是否成功"]
    pub success: bool,
    #[doc = "结果消息"]
    pub message: String,
    #[doc = "下载到本地的安装包路径（供 update.install 使用）"]
    pub local_path: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateDownloadEvent"))]
pub enum UpdateDownloadEvent {
    UpdateDownloadProgressFrame(crate::events::update::UpdateDownloadProgressFrame),
    UpdateDownloadCompleteFrame(crate::events::update::UpdateDownloadCompleteFrame),
}

#[doc = "POST /update/download (`update.download`). 200 text/event-stream. Server-sent event 流：每帧 data 为 UpdateDownloadProgressFrame（下载进度）或 UpdateDownloadCompleteFrame（下载完成，含本地路径，流的最后一帧）"]
pub type UpdateDownloadEvent200TextEventStream = crate::events::update::UpdateDownloadEvent;

#[doc = "帧类型：下载进度"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum UpdatePrepareProgressFrameType {
    #[serde(rename = "progress")]
    Progress,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdatePrepareProgressFrame"))]
pub struct UpdatePrepareProgressFrame {
    #[doc = "帧类型：下载进度"]
    #[serde(rename = "type")]
    pub field_type: UpdatePrepareProgressFrameType,
    #[doc = "下载百分比 0-100"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub percent: f64,
    #[doc = "已下载字节数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub downloaded: f64,
    #[doc = "总字节数（未知时为 0）"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
}

#[doc = "帧类型：准备完成"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum UpdatePrepareCompleteFrameType {
    #[serde(rename = "complete")]
    Complete,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdatePrepareCompleteFrame"))]
pub struct UpdatePrepareCompleteFrame {
    #[doc = "帧类型：准备完成"]
    #[serde(rename = "type")]
    pub field_type: UpdatePrepareCompleteFrameType,
    #[doc = "更新准备是否成功"]
    pub success: bool,
    #[doc = "结果消息"]
    pub message: String,
    #[doc = "调用方是否应退出（更新已暂存，重启时 launcher 激活）"]
    pub should_exit: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdatePrepareEvent"))]
pub enum UpdatePrepareEvent {
    UpdatePrepareProgressFrame(crate::events::update::UpdatePrepareProgressFrame),
    UpdatePrepareCompleteFrame(crate::events::update::UpdatePrepareCompleteFrame),
}
