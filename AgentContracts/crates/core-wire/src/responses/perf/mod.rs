#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum PerfEventSampleType {
    #[serde(rename = "sample")]
    Sample,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfEventSample {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub ts: f64,
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub pid: f64,
    pub module: String,
    #[serde(rename = "type")]
    pub field_type: PerfEventSampleType,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub rss: f64,
    #[serde(rename = "heapUsed")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub heap_used: f64,
    #[serde(rename = "heapTotal")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub heap_total: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub external: f64,
    #[serde(rename = "arrayBuffers")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub array_buffers: f64,
    #[serde(rename = "cpuPct")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cpu_pct: f64,
    #[serde(
        rename = "eventLoopLagMs",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub event_loop_lag_ms: Option<f64>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum PerfEventSpanType {
    #[serde(rename = "span")]
    Span,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(inline)]
#[schemars(transform = crate::openapi_support::primitive_type_union)]
pub enum PerfEventSpanDetailValue {
    Variant1(String),
    Variant2(::serde_json::Number),
    Variant3(bool),
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfEventSpan {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub ts: f64,
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub pid: f64,
    pub module: String,
    #[serde(rename = "type")]
    pub field_type: PerfEventSpanType,
    pub name: String,
    #[serde(rename = "durationMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub duration_ms: f64,
    pub ok: bool,
    #[serde(
        rename = "sizeBytes",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub size_bytes: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub count: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub detail: Option<::std::collections::BTreeMap<String, PerfEventSpanDetailValue>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum PerfEventCounterType {
    #[serde(rename = "counter")]
    Counter,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfEventCounter {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub ts: f64,
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub pid: f64,
    pub module: String,
    #[serde(rename = "type")]
    pub field_type: PerfEventCounterType,
    pub name: String,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub value: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum PerfEventMarkType {
    #[serde(rename = "mark")]
    Mark,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(inline)]
#[schemars(transform = crate::openapi_support::primitive_type_union)]
pub enum PerfEventMarkDetailValue {
    Variant1(String),
    Variant2(::serde_json::Number),
    Variant3(bool),
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PerfEventMark {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub ts: f64,
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub pid: f64,
    pub module: String,
    #[serde(rename = "type")]
    pub field_type: PerfEventMarkType,
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub detail: Option<::std::collections::BTreeMap<String, PerfEventMarkDetailValue>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfEvent"))]
pub enum PerfEvent {
    Sample(PerfEventSample),
    Span(PerfEventSpan),
    Counter(PerfEventCounter),
    Mark(PerfEventMark),
}

#[doc = "PerfRecentSampleSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfRecentSample"))]
pub struct PerfRecentSample {
    #[doc = "采样时间戳（毫秒）"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub ts: f64,
    #[doc = "RSS 常驻内存（字节）"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub rss: f64,
    #[doc = "堆使用（字节）"]
    #[serde(rename = "heapUsed")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub heap_used: f64,
    #[doc = "堆总量（字节）"]
    #[serde(rename = "heapTotal")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub heap_total: f64,
    #[doc = "CPU 使用率（%）"]
    #[serde(rename = "cpuPct")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cpu_pct: f64,
    #[doc = "事件循环延迟（毫秒）"]
    #[serde(
        rename = "eventLoopLagMs",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub event_loop_lag_ms: Option<f64>,
}

#[doc = "PerfStatusResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfStatusResponse"))]
pub struct PerfStatusResponse {
    #[doc = "是否已启用"]
    pub enabled: bool,
    #[doc = "采样间隔（毫秒）"]
    #[serde(rename = "sampleIntervalMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub sample_interval_ms: f64,
    #[doc = "JSONL 日志文件路径"]
    #[serde(
        rename = "logPath",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub log_path: Option<String>,
    #[doc = "日志文件当前大小（字节）"]
    #[serde(rename = "logSizeBytes")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub log_size_bytes: f64,
    #[doc = "内存环形缓冲区事件数"]
    #[serde(rename = "bufferedEvents")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub buffered_events: f64,
    #[doc = "最近一次采样（无则 null）"]
    #[serde(
        rename = "recentSample",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub recent_sample: Option<crate::responses::perf::PerfRecentSample>,
}

#[doc = "PerfEnableResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfEnableResponse"))]
pub struct PerfEnableResponse {
    #[doc = "固定 true"]
    pub enabled: crate::LiteralBool<true>,
    #[doc = "操作结果消息"]
    pub message: String,
}

#[doc = "PerfDisableResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfDisableResponse"))]
pub struct PerfDisableResponse {
    #[doc = "固定 false"]
    pub enabled: crate::LiteralBool<false>,
    #[doc = "操作结果消息"]
    pub message: String,
}

#[doc = "PerfTimelineResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfTimelineResponse"))]
pub struct PerfTimelineResponse {
    #[doc = "事件列表（按时间正序，取最后 limit 条）"]
    pub events: Vec<crate::responses::perf::PerfEvent>,
    #[doc = "窗口内事件总数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
}

#[doc = "PerfHotspotRowSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfHotspotRow"))]
pub struct PerfHotspotRow {
    #[doc = "模块名"]
    pub module: String,
    #[doc = "操作名"]
    pub name: String,
    #[doc = "调用次数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub count: f64,
    #[doc = "总耗时（毫秒）"]
    #[serde(rename = "totalMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_ms: f64,
    #[doc = "最大单次耗时（毫秒）"]
    #[serde(rename = "maxMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub max_ms: f64,
}

#[doc = "PerfHotspotsResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/PerfHotspotsResponse"))]
pub struct PerfHotspotsResponse {
    #[doc = "热点列表，按总耗时降序"]
    pub hotspots: Vec<crate::responses::perf::PerfHotspotRow>,
    #[doc = "窗口内 span 事件总数"]
    #[serde(rename = "totalSpans")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_spans: f64,
}

#[doc = "GET /perf/status (`perf.status`). 200 application/json. 性能监控状态"]
pub type PerfStatusResponse200 = crate::responses::perf::PerfStatusResponse;

#[doc = "POST /perf/enable (`perf.enable`). 200 application/json. 开启结果"]
pub type PerfEnableResponse200 = crate::responses::perf::PerfEnableResponse;

#[doc = "POST /perf/disable (`perf.disable`). 200 application/json. 关闭结果"]
pub type PerfDisableResponse200 = crate::responses::perf::PerfDisableResponse;

#[doc = "GET /perf/timeline (`perf.timeline`). 200 application/json. 性能事件时间线"]
pub type PerfTimelineResponse200 = crate::responses::perf::PerfTimelineResponse;

#[doc = "GET /perf/hotspots (`perf.hotspots`). 200 application/json. 性能热点列表"]
pub type PerfHotspotsResponse200 = crate::responses::perf::PerfHotspotsResponse;
