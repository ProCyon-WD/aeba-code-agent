//! Standard Cordis plugins, with loading and HMR supplied by the host.
#[doc(hidden)]
pub mod __private;
mod artifacts;
mod build;
mod diagnostics;
mod hmr;
mod module_provider;
mod native;
pub use diagnostics::{
    NativeImageDiagnostics, NativeImagePolicy, NativeImageSnapshot, native_image_diagnostics,
};
pub use module_provider::{NativeModuleProvider, NativeModuleSpec};
pub use native::set_native_image_limit;
pub mod plugin;
pub use hmr::{BuildSpec, WatchHandle, WatchStatus};
pub use plugin::{LoaderConfig, LoaderPlugin, PluginLoader};

/// Check the dynamic-Core capability before enabling native modules or builds.
/// Empty profiles and prelinked modules do not require this capability.
pub fn check_host() -> Result<()> {
    native::runtime_library().map(|_| ())
}

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationStage {
    Unspecified,
    Build,
    Open,
    Prepare,
    Install,
    Rollback,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub message: String,
    pub stage: OperationStage,
}
impl Error {
    pub fn new(message: impl ToString) -> Self {
        Self {
            message: message.to_string(),
            stage: OperationStage::Unspecified,
        }
    }
    pub(crate) fn at(mut self, stage: OperationStage) -> Self {
        self.stage = stage;
        self
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}
impl std::error::Error for Error {}

fn trusted_path(
    root: &std::path::Path,
    path: &std::path::Path,
    outside: &'static str,
) -> Result<std::path::PathBuf> {
    let path = path.canonicalize().map_err(Error::new)?;
    if !path.starts_with(root) {
        return Err(Error::new(outside));
    }
    Ok(path)
}
