//! Build-time startup dependency checking and typed `InjectSpec` generation.
//!
//! A plan describes one fixed assembly. Dynamic publication and undeclared
//! runtime mounts are outside this check. See `docs/cordis-static-dependencies.md`.

mod generate;
mod graph;
mod model;

use std::{fmt, fs, path::Path};

/// Invalid input, unresolved service, dependency cycle, or file I/O failure.
#[derive(Debug)]
pub struct PlanError {
    message: String,
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PlanError {}

impl PlanError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Validate a TOML assembly plan and return its finite, stable dependency tree.
///
/// Required services resolve by name and logical realm. Optional dependencies
/// do not block startup. Errors include declaration locations and a closed
/// witness path for every cyclic strongly connected component.
pub fn check(path: impl AsRef<Path>) -> Result<String, PlanError> {
    let source = model::Source::read(path.as_ref())?;
    let graph = graph::Graph::build(&source)?;
    Ok(graph.render(&source))
}

/// Check a plan and write typed runtime dependency declarations for `build.rs`.
///
/// The generated `inject(id, realm)` function returns `cordis_rs::InjectSpec`.
/// Its realm callback maps `(service name, logical realm)` to a `ServiceRealm`.
/// Root dependencies use the default realm. Unknown or disabled IDs panic.
/// Compile-time assertions check contract names against `Service::NAME`.
/// On validation failure the output file is left untouched.
pub fn generate(path: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<String, PlanError> {
    let source = model::Source::read(path.as_ref())?;
    let graph = graph::Graph::build(&source)?;
    let code = generate::code(&source);
    fs::write(output.as_ref(), code).map_err(|error| {
        PlanError::new(format!("{}: {error}", model::display_path(output.as_ref())))
    })?;
    Ok(graph.render(&source))
}
