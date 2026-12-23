#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfTimelineQuery {
    #[doc = "时间窗口，如 10m、30s、1h。不传则返回全部"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub last: Option<String>,
    #[doc = "返回条数上限"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("maximum" = 9007199254740991_i64, "exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub limit: Option<i64>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfHotspotsQuery {
    #[doc = "时间窗口，如 10m、30s、1h。不传则返回全部"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub last: Option<String>,
    #[doc = "返回条数上限"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("maximum" = 9007199254740991_i64, "exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub limit: Option<i64>,
}
