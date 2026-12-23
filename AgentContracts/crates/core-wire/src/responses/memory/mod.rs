#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MemoryFileType"))]
pub enum MemoryFileType {
    #[serde(rename = "User")]
    User,
    #[serde(rename = "Additional")]
    Additional,
    #[serde(rename = "Project")]
    Project,
    #[serde(rename = "Local")]
    Local,
    #[serde(rename = "Managed")]
    Managed,
    #[serde(rename = "AutoMem")]
    AutoMem,
    #[serde(rename = "AgentMemory")]
    AgentMemory,
}

#[doc = "MemoryFileSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MemoryFile"))]
pub struct MemoryFile {
    #[doc = "Absolute path of the memory file"]
    pub path: String,
    #[doc = "Memory file type"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::memory::MemoryFileType,
    #[doc = "Parsed content (frontmatter/HTML-comment stripped, AutoMem truncated)"]
    pub content: String,
    #[doc = "Path of the file that @include'd this one"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub parent: Option<String>,
    #[doc = "Glob patterns from frontmatter `paths`"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub globs: Option<Vec<String>>,
    #[doc = "True when auto-injection transformed content so it no longer matches disk bytes"]
    #[serde(
        rename = "contentDiffersFromDisk",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub content_differs_from_disk: Option<bool>,
    #[doc = "Unmodified disk bytes when contentDiffersFromDisk is set"]
    #[serde(
        rename = "rawContent",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub raw_content: Option<String>,
    #[doc = "File modification time in ms (AutoMem/AgentMemory only)"]
    #[serde(
        rename = "mtimeMs",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub mtime_ms: Option<f64>,
    #[doc = "Memory recall count (AutoMem/AgentMemory only)"]
    #[serde(
        rename = "recallCount",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub recall_count: Option<f64>,
}

#[doc = "MemoryFileArraySchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MemoryFileArray"))]
pub struct MemoryFileArray {
    #[doc = "Memory files in this page"]
    pub files: Vec<crate::responses::memory::MemoryFile>,
    #[doc = "Total file count before pagination"]
    #[schemars(extend("minimum" = 0, "maximum" = 9007199254740991_i64), transform = crate::openapi_support::without_number_format)]
    pub total: i64,
    #[doc = "Current page offset"]
    #[schemars(extend("minimum" = 0, "maximum" = 9007199254740991_i64), transform = crate::openapi_support::without_number_format)]
    pub offset: i64,
    #[doc = "Page size, null means no limit"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(with = "crate::openapi_support::NullableUnion<i64>")]
    #[schemars(transform = crate::openapi_support::positive_nullable_integer)]
    pub limit: Option<i64>,
    #[doc = "Whether more files exist beyond this page"]
    #[serde(rename = "hasMore")]
    pub has_more: bool,
}

#[doc = "GET /memory/files (`memory.files`). 200 application/json. Memory file list (Managed/User/Project/Local/AutoMem)"]
pub type MemoryFilesResponse200 = crate::responses::memory::MemoryFileArray;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
pub struct MemoryFilesDeleteResponse200 {
    pub ok: bool,
    pub path: String,
}
