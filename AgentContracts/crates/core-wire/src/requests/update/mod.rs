#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateDownloadRequest"))]
pub struct UpdateDownloadRequest {
    #[doc = "安装包下载地址（来自 update.check 返回的 download_url）"]
    pub download_url: String,
    #[doc = "目标版本号"]
    pub version: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateInstallRequest"))]
pub struct UpdateInstallRequest {
    #[doc = "目标版本号（用于定位已下载的安装包路径）"]
    pub version: String,
}

#[doc = "POST /update/download (`update.download`)."]
pub type UpdateDownloadBody = crate::requests::update::UpdateDownloadRequest;

#[doc = "POST /update/install (`update.install`)."]
pub type UpdateInstallBody = crate::requests::update::UpdateInstallRequest;
