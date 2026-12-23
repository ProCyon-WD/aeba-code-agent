//! In-process Service slots of this unit; each slot wraps a domain port.

pub mod operations;
pub use operations::*;
pub mod current_values;
pub use current_values::*;
pub mod telemetry;
pub use telemetry::*;
