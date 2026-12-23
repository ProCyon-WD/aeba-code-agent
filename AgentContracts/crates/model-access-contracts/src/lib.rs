//! Contracts of the `model_access` unit that live in the contracts repository.

pub mod events;
pub mod inference;
pub mod model_selection;
pub use model_selection::*;

pub mod services;
pub use services::*;
