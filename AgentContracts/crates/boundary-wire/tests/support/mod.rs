//! 契约测试的辅助：生成器与 schema diff 门禁。
#![allow(dead_code)]

pub mod codegen;
pub mod schema_diff;

use std::path::{Path, PathBuf};

/// 仓根下的相对路径，从 crate 目录往上找第一个存在的。
pub fn repo_path(relative: &str) -> PathBuf {
    let relative = Path::new(relative);
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|root| root.join(relative))
        .find(|path| path.exists())
        .unwrap_or_else(|| panic!("找不到 {}", relative.display()))
}
