//! 由宿主代码声明的插件选择、字段类型和更新策略。

use super::UpdatePolicy;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// 键是宿主声明的 Profile 槽位名称。YAML 无法新增槽位或修改其权限。
pub type PluginCatalog = BTreeMap<String, PluginSchema>;

#[derive(Clone, Debug)]
pub struct PluginSchema {
    pub implementation: String,
    pub replacements: BTreeSet<String>,
    pub enabled_by_default: bool,
    pub required: bool,
    pub fields: BTreeMap<String, PluginField>,
}

#[derive(Clone, Copy, Debug)]
pub struct PluginField {
    pub kind: SettingKind,
    pub update: UpdatePolicy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingKind {
    Boolean,
    PositiveInteger,
    Text,
    SecretReference,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PluginProfile {
    pub enabled: bool,
    pub implementation: String,
    pub replace_policy: PluginSelectionPolicy,
    pub config: BTreeMap<String, SettingValue>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginSelectionPolicy {
    #[default]
    Fixed,
    Allowlisted,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecretReference {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SettingValue {
    Boolean(bool),
    Integer(u64),
    Text(String),
    SecretReference(SecretReference),
}
