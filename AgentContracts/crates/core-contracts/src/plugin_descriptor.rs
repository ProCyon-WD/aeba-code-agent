//! Descriptor types for Core logical plugins.
//!
//! The types live here so that any plugin can reference them without depending on Core.
//! The inventory of Core plugins (`BUILTIN_PLUGINS` and `RESERVED_PORTS`) is generated
//! from Core's `contracts/core-plugins.json` into Core's own `core-plugin-catalog` crate.

/// Identity and delivery status of one logical plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogicalPluginDescriptor {
    pub plugin_id: &'static str,
    pub domain: &'static str,
    pub directory: &'static str,
    pub crate_name: Option<&'static str>,
    pub delivered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReservedPortContract {
    pub plugin_id: &'static str,
    pub service_name: &'static str,
    pub draft_version: u32,
}
