//! The Cordis service contract for trusted local filesystem operations.

use crate::fs::{
    FsDeleteOutcome, FsDirEntry, FsEditOutcome, FsEditRequest, FsError, FsMoveOptions,
    FsMoveOutcome, FsMutationGuard, FsPatchHunk, FsPathStat, FsStat, FsTarget, FsTextRead,
    FsWriteIntent, FsWriteOutcome,
};
use cordis_rs::Service;
use core_contracts::CancellationToken;
use futures_core::Stream;
use std::{
    fmt,
    future::Future,
    path::{Path, PathBuf},
    pin::Pin,
    sync::Arc,
};
pub use url::Url;

/// A cancellable local filesystem operation.
pub type FsFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, FsError>> + Send + 'a>>;

/// A pull-driven stream of validated UTF-8 chunks. Dropping it releases the reader.
pub type FsTextStream = Pin<Box<dyn Stream<Item = Result<String, FsError>> + Send + 'static>>;

/// An invalidation or a watcher error. Subscribers fetch current state after invalidation.
pub type FsWatchCallback = Arc<dyn Fn(Result<(), FsError>) + Send + Sync + 'static>;

/// Provider-owned state of one non-recursive subscription.
pub trait FsWatchSubscription: Send + Sync + 'static {
    /// Starts cleanup without blocking. Must tolerate repeated requests.
    fn request_close(&self);
    /// Waits for cleanup, including active callbacks. May be awaited repeatedly.
    fn close(&self) -> FsFuture<'_, ()>;
}

/// A ready subscription. Drop initiates shutdown; close waits for callbacks to finish.
pub struct FsWatchHandle(Box<dyn FsWatchSubscription>);

impl FsWatchHandle {
    /// Wraps one initialized provider subscription.
    pub fn new(subscription: impl FsWatchSubscription) -> Self {
        Self(Box::new(subscription))
    }

    /// Request shutdown and wait until no more callbacks can run.
    pub async fn close(&self) -> Result<(), FsError> {
        self.0.request_close();
        self.0.close().await
    }
}

impl Drop for FsWatchHandle {
    fn drop(&mut self) {
        self.0.request_close();
    }
}

impl fmt::Debug for FsWatchHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FsWatchHandle").finish_non_exhaustive()
    }
}

/// Local filesystem capabilities consumed by trusted Core callers.
pub trait FileStore: Send + Sync + 'static {
    /// Returns the path usable by a subprocess in this filesystem.
    fn process_path(&self, target: &FsTarget) -> PathBuf;

    /// Maps an absolute host path into this execution environment when available.
    fn process_path_from_host_path(&self, host_path: &Path) -> Option<PathBuf>;

    /// Builds the canonical file URL for a resolved target.
    fn file_url(&self, target: &FsTarget) -> Result<Url, FsError>;

    /// Tests whether child is parent itself or a descendant in this provider.
    fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool;

    /// Inspects the path entry, preserving the kind of a final symlink.
    fn lstat<'a>(
        &'a self,
        path: &'a Path,
        cwd: Option<&'a Path>,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, Option<FsPathStat>>;

    /// Lists direct children in stable name order without reading their contents.
    fn list_dir<'a>(
        &'a self,
        target: &'a FsTarget,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, Vec<FsDirEntry>>;

    /// Streams a regular UTF-8 file with bounded buffering and cancellation.
    fn stream_text<'a>(
        &'a self,
        target: &'a FsTarget,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsTextStream>;

    /// Reads at most length bytes from offset, returning an empty window past EOF.
    fn read_byte_range<'a>(
        &'a self,
        target: &'a FsTarget,
        offset: u64,
        length: u64,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, Vec<u8>>;

    /// Matches and replaces literal text atomically under the requested version guard.
    fn edit_text<'a>(
        &'a self,
        target: &'a FsTarget,
        edit: &'a FsEditRequest,
        guard: FsMutationGuard,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsEditOutcome>;

    /// Applies parsed hunks to one file and commits only the complete patch.
    fn patch_text<'a>(
        &'a self,
        target: &'a FsTarget,
        hunks: &'a [FsPatchHunk],
        guard: FsMutationGuard,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsEditOutcome>;

    /// Removes one resolved regular file under the requested guard.
    fn delete_file<'a>(
        &'a self,
        target: &'a FsTarget,
        guard: FsMutationGuard,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsDeleteOutcome>;

    /// Publishes the destination text, then reports the outcome of source removal.
    fn move_file<'a>(
        &'a self,
        src: &'a FsTarget,
        dst: &'a FsTarget,
        options: &'a FsMoveOptions,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsMoveOutcome>;

    /// Watches a file, absent path or directory's direct entries for invalidations.
    fn watch<'a>(
        &'a self,
        target: &'a FsTarget,
        changed: FsWatchCallback,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsWatchHandle>;

    /// Resolves a local path, including one whose final entry does not yet exist.
    fn resolve<'a>(
        &'a self,
        path: &'a Path,
        cwd: Option<&'a Path>,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsTarget>;

    /// Inspects a target, returning no metadata for a missing entry.
    fn stat<'a>(
        &'a self,
        target: &'a FsTarget,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, Option<FsStat>>;

    /// Reads complete UTF-8 text up to the provider's configured limit.
    fn read_text<'a>(
        &'a self,
        target: &'a FsTarget,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsTextRead>;

    /// Reads the complete regular file if it fits the caller's byte limit.
    fn read_bytes<'a>(
        &'a self,
        target: &'a FsTarget,
        max_bytes: u64,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, Vec<u8>>;

    /// Publishes text atomically if the caller's explicit condition holds.
    fn write_text<'a>(
        &'a self,
        target: &'a FsTarget,
        content: &'a str,
        intent: FsWriteIntent,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsWriteOutcome>;
}

/// The in-process Cordis handle for a local file provider.
#[derive(Clone)]
pub struct FileSystemService(Arc<dyn FileStore>);

impl Service for FileSystemService {
    const NAME: &'static str = "codeagent.fs";
}

impl FileSystemService {
    /// Returns the path usable by a subprocess in this filesystem.
    pub fn process_path(&self, target: &FsTarget) -> PathBuf {
        self.0.process_path(target)
    }

    /// Maps an absolute host path into this execution environment when available.
    pub fn process_path_from_host_path(&self, host_path: &Path) -> Option<PathBuf> {
        self.0.process_path_from_host_path(host_path)
    }

    /// Builds the canonical file URL for a resolved target.
    pub fn file_url(&self, target: &FsTarget) -> Result<Url, FsError> {
        self.0.file_url(target)
    }

    /// Tests whether child is parent itself or a descendant in this provider.
    pub fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool {
        self.0.contains(parent, child)
    }

    /// Inspects the path entry, preserving the kind of a final symlink.
    pub async fn lstat(
        &self,
        path: &Path,
        cwd: Option<&Path>,
        signal: &CancellationToken,
    ) -> Result<Option<FsPathStat>, FsError> {
        self.0.lstat(path, cwd, signal).await
    }

    /// Lists direct children in stable name order without reading their contents.
    pub async fn list_dir(
        &self,
        target: &FsTarget,
        signal: &CancellationToken,
    ) -> Result<Vec<FsDirEntry>, FsError> {
        self.0.list_dir(target, signal).await
    }

    /// Streams a regular UTF-8 file with bounded buffering and cancellation.
    pub async fn stream_text(
        &self,
        target: &FsTarget,
        signal: &CancellationToken,
    ) -> Result<FsTextStream, FsError> {
        self.0.stream_text(target, signal).await
    }

    /// Reads at most length bytes from offset, returning an empty window past EOF.
    pub async fn read_byte_range(
        &self,
        target: &FsTarget,
        offset: u64,
        length: u64,
        signal: &CancellationToken,
    ) -> Result<Vec<u8>, FsError> {
        self.0.read_byte_range(target, offset, length, signal).await
    }

    /// Matches and replaces literal text atomically under the requested version guard.
    pub async fn edit_text(
        &self,
        target: &FsTarget,
        edit: &FsEditRequest,
        guard: FsMutationGuard,
        signal: &CancellationToken,
    ) -> Result<FsEditOutcome, FsError> {
        self.0.edit_text(target, edit, guard, signal).await
    }

    /// Applies parsed hunks to one file and commits only the complete patch.
    pub async fn patch_text(
        &self,
        target: &FsTarget,
        hunks: &[FsPatchHunk],
        guard: FsMutationGuard,
        signal: &CancellationToken,
    ) -> Result<FsEditOutcome, FsError> {
        self.0.patch_text(target, hunks, guard, signal).await
    }

    /// Removes one resolved regular file under the requested guard.
    pub async fn delete_file(
        &self,
        target: &FsTarget,
        guard: FsMutationGuard,
        signal: &CancellationToken,
    ) -> Result<FsDeleteOutcome, FsError> {
        self.0.delete_file(target, guard, signal).await
    }

    /// Publishes the destination text, then reports the outcome of source removal.
    pub async fn move_file(
        &self,
        src: &FsTarget,
        dst: &FsTarget,
        options: &FsMoveOptions,
        signal: &CancellationToken,
    ) -> Result<FsMoveOutcome, FsError> {
        self.0.move_file(src, dst, options, signal).await
    }

    /// Watches a file, absent path or directory's direct entries for invalidations.
    pub async fn watch(
        &self,
        target: &FsTarget,
        changed: FsWatchCallback,
        signal: &CancellationToken,
    ) -> Result<FsWatchHandle, FsError> {
        self.0.watch(target, changed, signal).await
    }

    /// Wraps a provider in the typed service published by Cordis.
    pub fn new(store: impl FileStore) -> Self {
        Self::from_shared(Arc::new(store))
    }

    /// Wraps a provider already shared by the service composition and its owner.
    pub fn from_shared(store: Arc<dyn FileStore>) -> Self {
        Self(store)
    }

    /// Resolves a local path.
    pub async fn resolve(
        &self,
        path: &Path,
        cwd: Option<&Path>,
        signal: &CancellationToken,
    ) -> Result<FsTarget, FsError> {
        self.0.resolve(path, cwd, signal).await
    }

    /// Looks up target metadata.
    pub async fn stat(
        &self,
        target: &FsTarget,
        signal: &CancellationToken,
    ) -> Result<Option<FsStat>, FsError> {
        self.0.stat(target, signal).await
    }

    /// Reads bounded UTF-8 text and its version.
    pub async fn read_text(
        &self,
        target: &FsTarget,
        signal: &CancellationToken,
    ) -> Result<FsTextRead, FsError> {
        self.0.read_text(target, signal).await
    }

    /// Reads the file within the given byte limit.
    pub async fn read_bytes(
        &self,
        target: &FsTarget,
        max_bytes: u64,
        signal: &CancellationToken,
    ) -> Result<Vec<u8>, FsError> {
        self.0.read_bytes(target, max_bytes, signal).await
    }

    /// Creates or replaces a file atomically according to `intent`.
    ///
    /// [`FsWriteIntent::Unconditional`] permits either operation. The receipt
    /// identifies which one committed and contains the text available for a diff.
    pub async fn write_text(
        &self,
        target: &FsTarget,
        content: &str,
        intent: FsWriteIntent,
        signal: &CancellationToken,
    ) -> Result<FsWriteOutcome, FsError> {
        self.0.write_text(target, content, intent, signal).await
    }
}
