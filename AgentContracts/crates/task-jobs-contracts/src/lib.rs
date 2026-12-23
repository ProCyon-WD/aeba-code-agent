//! Task registry port of the `task_jobs` unit. Separate from
//! `background-jobs-contracts`, which carries the cooperative-job and scheduler
//! service slots of the `background_jobs` unit.
//!
//! The port is consumed by producers that hand long-running work to the registry
//! and by the model-facing task tools; the registry itself depends on neither.
//! The `task.*` domain events live here as well so that every subscriber depends
//! on the contract alone.

mod events;
mod jobs;

pub use events::*;
pub use jobs::*;

pub mod services;

pub use services::*;
