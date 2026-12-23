//! Contracts of the `configuration_and_feature_flags` unit: its domain ports and Service slots.

pub mod config;
pub use config::*;
pub mod feature_flags;
pub mod settings;
pub use settings::*;

pub mod services;
pub use services::*;
