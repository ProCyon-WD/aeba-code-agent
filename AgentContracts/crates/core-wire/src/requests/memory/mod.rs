#[doc = "MemoryFileDeleteSchema"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MemoryFileDelete"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct MemoryFileDelete {
    #[doc = "Absolute path of the memory file to delete"]
    pub path: String,
    #[serde(
        flatten,
        serialize_with = "MemoryFileDelete::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl MemoryFileDelete {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(fields, &["path"], serializer)
    }
}
impl ::std::fmt::Debug for MemoryFileDelete {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("MemoryFileDelete")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MemoryFilesQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
    #[doc = "Page size (max 500, default unlimited)"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("maximum" = 500, "exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub limit: Option<i64>,
    #[doc = "Page offset (default 0)"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minimum" = 0, "maximum" = 9007199254740991_i64), required, transform = crate::openapi_support::without_number_format)]
    #[schemars(extend("default" = 0))]
    pub offset: Option<i64>,
}

#[doc = "DELETE /memory/files (`memory.files.delete`)."]
pub type MemoryFilesDeleteBody = crate::requests::memory::MemoryFileDelete;
