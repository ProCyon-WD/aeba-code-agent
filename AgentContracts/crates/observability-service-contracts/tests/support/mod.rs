//! 契约测试的辅助：注册表生成器与仓根相对路径。

pub mod registry_codegen;

use std::path::{Path, PathBuf};

/// 仓根下的相对路径，从 crate 目录往上找第一个存在的。
pub fn repo_path(relative: &str) -> PathBuf {
    let relative = Path::new(relative);
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|root| root.join(relative))
        .find(|path| path.exists())
        .unwrap_or_else(|| panic!("cannot locate {}", relative.display()))
}
