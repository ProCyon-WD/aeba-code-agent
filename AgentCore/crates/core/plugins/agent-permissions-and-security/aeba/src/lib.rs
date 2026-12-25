//! Opt-in personal approval for the main agent's built-in Write and Edit tools.
//! User replies provide evidence only. Activation is a separate local action.
mod descriptor;
mod learning;
mod matcher;
mod plugin;
mod store;

pub use descriptor::{DESCRIPTOR, PLUGIN_ID};
pub use plugin::{Activation, AebaPlugin, Factory};
use std::{io, path::Path};

/// Administrative entry point for the local operator. Deliberately not exposed
/// to the model, an HTTP route, a project settings file, or a workspace hook.
/// InvalidInput indicates incorrect usage. Other errors mean the operation failed.
pub fn manage(data_dir: &Path, command: &str) -> io::Result<String> {
    if !data_dir.is_absolute() || !data_dir.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "请指定当前 CodeAgent 实例已有的绝对数据目录",
        ));
    }
    store::Store::open(&data_dir.join("aeba"))
        .and_then(|mut db| db.command(command))
        .map_err(|error| match error {
            store::StoreError::Usage(message) => {
                io::Error::new(io::ErrorKind::InvalidInput, message)
            }
            store::StoreError::Failure(_) => io::Error::other(error),
        })
}
