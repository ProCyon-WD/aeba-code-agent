#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdatePackageInfo"))]
pub struct UpdatePackageInfo {
    #[doc = "包版本号"]
    pub package_version: String,
    #[doc = "包类型（Windows / Linux_arm64 / Linux_x64）"]
    pub package_type: String,
    #[doc = "下载地址"]
    pub download_url: String,
    #[doc = "包名称"]
    pub package_name: String,
    #[doc = "版本标签（GRAY / STABLE）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tag: Option<String>,
    #[doc = "创建时间"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub create_time: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateCheckResponse"))]
pub struct UpdateCheckResponse {
    #[doc = "是否有新版本可用"]
    pub has_update: bool,
    #[doc = "是否强制升级"]
    pub is_compulsory: bool,
    #[doc = "当前版本号"]
    pub current_version: String,
    #[doc = "新版本包信息（有更新时返回）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::update::UpdatePackageInfo")]
    pub new_package: Option<crate::responses::update::UpdatePackageInfo>,
    #[doc = "稳定版本包信息"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::update::UpdatePackageInfo")]
    pub stable_package: Option<crate::responses::update::UpdatePackageInfo>,
    #[doc = "静默更新已暂存完成，重启后生效"]
    pub silent_update_staged: bool,
    #[doc = "静默更新暂存的候选版本号"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub silent_update_candidate_version: Option<String>,
    #[doc = "静默更新版本号是否变化（版本号变化时提示，仅 commit 变化时不提示）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub silent_update_version_changed: Option<bool>,
    #[doc = "当前环境是否支持静默更新（有 codeagent-updater 二进制）"]
    pub silent_update_supported: bool,
    #[doc = "静默更新刚刚完成（一次性标记，消费后清除）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub silent_update_just_staged: Option<bool>,
    #[doc = "当前 Rust updater 状态（IDLE/CHECKING/DOWNLOADING/STAGED/FAILED/ROLLED_BACK）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub silent_update_state: Option<String>,
    #[doc = "静默更新多次失败，需回退强制更新"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub silent_update_failed: Option<bool>,
    #[doc = "静默更新连续失败次数"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub silent_update_failure_count: Option<f64>,
    #[doc = "上次静默更新尝试时间戳"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub last_silent_update_time: Option<f64>,
    #[doc = "上次静默更新结果（success/failed）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub last_silent_update_result: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UpdateInstallResponse"))]
pub struct UpdateInstallResponse {
    #[doc = "安装器是否成功启动"]
    pub success: bool,
    #[doc = "结果消息"]
    pub message: String,
    #[doc = "调用方是否应退出（安装器已 detached spawn，进程即将被替换）"]
    pub should_exit: bool,
}

#[doc = "GET /update/check (`update.check`). 200 application/json. 版本更新检查结果（包含是否有更新、新包信息等）"]
pub type UpdateCheckResponse200 = crate::responses::update::UpdateCheckResponse;

#[doc = "POST /update/install (`update.install`). 200 application/json. 安装器启动结果（success/message/should_exit）"]
pub type UpdateInstallResponse200 = crate::responses::update::UpdateInstallResponse;

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/VersionAccessCheckResponse"))]
#[serde(deny_unknown_fields)]
pub struct VersionAccessCheckResponse {
    /// 当前版本是否允许使用
    pub allowed: bool,
    /// 不允许时的回退包信息（含下载链接）
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "UpdatePackageInfo")]
    pub fallback_package: Option<UpdatePackageInfo>,
}
