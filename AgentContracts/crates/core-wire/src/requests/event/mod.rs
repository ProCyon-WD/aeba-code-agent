mod native;
pub use native::*;

/// GET /event. Exactly one of workspace and its directory alias is required.
#[derive(schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Serialize)]
#[schemars(inline, transform = event_subscribe_scope_schema)]
#[serde(deny_unknown_fields)]
pub struct EventSubscribeQuery {
    #[schemars(with = "String")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    #[schemars(with = "String")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
    #[schemars(with = "String")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl<'de> ::serde::Deserialize<'de> for EventSubscribeQuery {
    fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            #[serde(default, deserialize_with = "crate::openapi_support::present")]
            workspace: Option<String>,
            #[serde(default, deserialize_with = "crate::openapi_support::present")]
            directory: Option<String>,
            #[serde(default, deserialize_with = "crate::openapi_support::present")]
            cursor: Option<String>,
        }
        let fields = Fields::deserialize(deserializer)?;
        if fields.workspace.is_some() == fields.directory.is_some() {
            return Err(::serde::de::Error::custom(
                "provide exactly one of workspace or directory",
            ));
        }
        Ok(Self {
            workspace: fields.workspace,
            directory: fields.directory,
            cursor: fields.cursor,
        })
    }
}

fn event_subscribe_scope_schema(schema: &mut schemars::Schema) {
    schema.insert(
        "oneOf".into(),
        ::serde_json::json!([
            {"required": ["workspace"]}, {"required": ["directory"]}
        ]),
    );
}

/// GET /global/event. An omitted workspace selects the aggregate view.
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct GlobalEventQuery {
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub workspace: Option<String>,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub cursor: Option<String>,
}
