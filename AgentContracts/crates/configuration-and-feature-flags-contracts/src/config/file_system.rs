//! Startup settings for the built-in local filesystem service.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Configuration applied when the local filesystem plugin starts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileSystemProfile {
    /// Default resolution directory, or the process working directory when absent.
    pub cwd: Option<PathBuf>,
    /// Maximum number of bytes for whole-text reads, including mutation source reads.
    pub max_text_bytes: usize,
    /// Exclusive byte limit per side for capturing optional previous text for a diff.
    pub diff_basis_max_bytes: usize,
}

impl Default for FileSystemProfile {
    fn default() -> Self {
        Self {
            cwd: None,
            max_text_bytes: 16 * 1024 * 1024,
            diff_basis_max_bytes: 10 * 1024 * 1024,
        }
    }
}

impl FileSystemProfile {
    pub(super) fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
