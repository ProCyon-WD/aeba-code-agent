//! Opt-in personal approval for the main agent's built-in Write and Edit tools.
//! User replies provide evidence only. Activation is a separate local action.
mod descriptor;
mod matcher;
mod plugin;
mod store;

pub use descriptor::{DESCRIPTOR, PLUGIN_ID};
pub use plugin::{Activation, AebaPlugin, Factory};
use std::{io, path::Path};

/// Administrative entry point for the local operator. Deliberately not exposed
/// to the model, an HTTP route, a project settings file, or a workspace hook.
pub fn manage(data_dir: &Path, command: &str) -> io::Result<String> {
    if !data_dir.is_absolute() || !data_dir.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "请指定当前 CodeAgent 实例已有的绝对数据目录",
        ));
    }
    store::Store::open(&data_dir.join("aeba"))
        .and_then(|mut db| db.command(command))
        .map_err(io::Error::other)
}
