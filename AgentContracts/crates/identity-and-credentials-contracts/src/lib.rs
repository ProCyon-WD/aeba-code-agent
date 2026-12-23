//! Contracts of the `identity_and_credentials` unit: its domain ports and Service slots.

pub mod identity;
pub use identity::*;

pub mod platform_login;

pub mod services;
pub use services::*;
