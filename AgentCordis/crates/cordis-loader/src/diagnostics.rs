use std::path::PathBuf;

/// Loaded plugin code remains mapped until the hosting process exits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeImagePolicy {
    PinnedForProcess,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeImageSnapshot {
    pub path: PathBuf,
}

/// One registry-lock snapshot of the budget and accepted immutable image paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeImageDiagnostics {
    pub policy: NativeImagePolicy,
    pub image_limit: usize,
    pub images: Vec<NativeImageSnapshot>,
}

/// Read pinned paths and their budget without invoking plugin code.
pub fn native_image_diagnostics() -> NativeImageDiagnostics {
    let (image_limit, paths) = crate::native::image_paths();
    NativeImageDiagnostics {
        policy: NativeImagePolicy::PinnedForProcess,
        image_limit,
        images: paths
            .into_iter()
            .map(|path| NativeImageSnapshot { path })
            .collect(),
    }
}
