use super::SettingsValue as Value;
use super::{ConfigSource, Document, FieldDiagnostic, SettingsNumber, WritableSource};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StorageFamily {
    #[default]
    Settings,
    CacJson,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Number,
    Integer,
    Boolean,
    Object,
    Array,
    Any,
}

impl FieldType {
    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Any => true,
            Self::String => value.is_string(),
            Self::Boolean => value.is_boolean(),
            Self::Number => value.is_number(),
            Self::Integer => value.as_number().is_some_and(SettingsNumber::is_integer),
            Self::Object => value.is_object(),
            Self::Array => value.is_array(),
        }
    }

    pub fn overlaps(self, other: Self) -> bool {
        self == other
            || matches!(
                (self, other),
                (Self::Any, _)
                    | (_, Self::Any)
                    | (Self::Integer, Self::Number)
                    | (Self::Number, Self::Integer)
            )
    }
}

/// A field's public logical name may differ from its absolute storage path.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldSpec {
    pub path: String,
    pub kind: FieldType,
    pub stored_at: Option<String>,
    pub properties: Vec<FieldSpec>,
    pub default: Option<Value>,
    pub required: bool,
    pub open: bool,
    pub private: bool,
    pub minimum: Option<SettingsNumber>,
    pub maximum: Option<SettingsNumber>,
    invalid_float_bound: bool,
    pub writable: Option<Vec<WritableSource>>,
    pub storage_family: StorageFamily,
    pub readable: Option<Vec<ConfigSource>>,
    pub shared: bool,
    /// Shape of a map value, array item, enum or union supplied by the owner.
    pub shape: Option<Arc<super::ValueShape>>,
}
impl FieldSpec {
    pub fn new(path: impl Into<String>, kind: FieldType) -> Self {
        Self {
            path: path.into(),
            kind,
            stored_at: None,
            properties: Vec::new(),
            default: None,
            required: false,
            open: false,
            private: false,
            minimum: None,
            maximum: None,
            invalid_float_bound: false,
            writable: None,
            storage_family: StorageFamily::Settings,
            readable: None,
            shared: false,
            shape: None,
        }
    }
    pub fn string(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::String)
    }
    pub fn number(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::Number)
    }
    pub fn integer(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::Integer)
    }
    pub fn boolean(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::Boolean)
    }
    pub fn object(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::Object)
    }
    pub fn array(path: impl Into<String>) -> Self {
        Self::new(path, FieldType::Array)
    }
    pub fn properties(mut self, fields: impl IntoIterator<Item = Self>) -> Self {
        self.properties = fields.into_iter().collect();
        self
    }
    pub fn stored_at(mut self, path: impl Into<String>) -> Self {
        self.stored_at = Some(path.into());
        self
    }
    pub fn default_value(mut self, value: impl Into<Value>) -> Self {
        self.default = Some(value.into());
        self
    }
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.minimum = SettingsNumber::from_f64(min);
        self.maximum = SettingsNumber::from_f64(max);
        self.invalid_float_bound = self.minimum.is_none() || self.maximum.is_none();
        self
    }
    pub fn has_valid_bounds(&self) -> bool {
        !self.invalid_float_bound
            && !matches!((&self.minimum, &self.maximum), (Some(a), Some(b)) if a > b)
            && self
                .shape
                .as_ref()
                .is_none_or(|shape| shape.has_valid_bounds())
    }
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
    pub fn private(mut self) -> Self {
        self.private = true;
        self
    }
    pub fn writable_in(mut self, sources: impl IntoIterator<Item = WritableSource>) -> Self {
        self.writable = Some(sources.into_iter().collect());
        self
    }
    pub fn in_cac_json(mut self) -> Self {
        self.storage_family = StorageFamily::CacJson;
        self
    }
    pub fn readable_in(mut self, sources: impl IntoIterator<Item = ConfigSource>) -> Self {
        self.readable = Some(sources.into_iter().collect());
        self
    }
    pub fn only_in(mut self, sources: impl IntoIterator<Item = WritableSource>) -> Self {
        let writable: Vec<WritableSource> = sources.into_iter().collect();
        let mut readable = vec![ConfigSource::Plugin];
        for source in &writable {
            let config_source = ConfigSource::from(*source);
            if !readable.contains(&config_source) {
                readable.push(config_source);
            }
        }
        self.writable = Some(writable);
        self.readable = Some(readable);
        self
    }
    pub fn shared(mut self) -> Self {
        self.shared = true;
        self
    }
}

/// A plugin checks its own logical fields. Source=None requests final configuration checks.
/// Diagnostic paths identify fields relative to the settings root; messages must be safe to publish.
pub type ValidateSettings = fn(Option<ConfigSource>, &Document) -> Vec<FieldDiagnostic>;
pub type ProjectSettings = fn(&mut Document);

#[derive(Clone, Debug)]
pub enum FieldValidator {
    DeclaredFields,
    Plugin {
        rule_id: String,
        validate: ValidateSettings,
    },
    Unavailable,
}

#[derive(Clone, Debug)]
pub struct Registration {
    pub owner: String,
    pub fields: Vec<FieldSpec>,
    pub validator: FieldValidator,
    pub public_projection: Option<(String, ProjectSettings)>,
}
impl Registration {
    pub fn new(owner: impl Into<String>, fields: impl IntoIterator<Item = FieldSpec>) -> Self {
        Self {
            owner: owner.into(),
            fields: fields.into_iter().collect(),
            validator: FieldValidator::DeclaredFields,
            public_projection: None,
        }
    }
    /// Owners whose business rules cannot currently execute may retain read-only declarations.
    pub fn without_validator(mut self) -> Self {
        self.validator = FieldValidator::Unavailable;
        self
    }

    pub fn with_public_projection(
        mut self,
        id: impl Into<String>,
        project: ProjectSettings,
    ) -> Self {
        self.public_projection = Some((id.into(), project));
        self
    }
    pub fn with_validator(
        mut self,
        rule_id: impl Into<String>,
        validate: ValidateSettings,
    ) -> Self {
        self.validator = FieldValidator::Plugin {
            rule_id: rule_id.into(),
            validate,
        };
        self
    }
}
