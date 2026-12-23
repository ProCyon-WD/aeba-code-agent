//! Local filesystem identities, version guards, and operation results.

use core_contracts::ErrorCategory;
use std::{
    error::Error,
    ffi::OsString,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// A canonical path identity used to serialize writes to one target.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FsTargetKey(PathBuf);

impl FsTargetKey {
    /// Wraps a canonical path computed by the local provider.
    pub fn new(value: impl Into<PathBuf>) -> Self {
        Self(value.into())
    }

    /// Returns the path represented by this key.
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// A resolved filesystem target and the path used to identify it to callers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsTarget {
    key: FsTargetKey,
    display_path: PathBuf,
}

impl FsTarget {
    /// Constructs a target from a resolved key and display path.
    pub fn new(key: FsTargetKey, display_path: PathBuf) -> Self {
        Self { key, display_path }
    }

    /// Returns the identity used for comparisons and locking.
    pub fn key(&self) -> &FsTargetKey {
        &self.key
    }

    /// Returns the path suitable for diagnostics.
    pub fn display_path(&self) -> &Path {
        &self.display_path
    }
}

/// Opaque version used to detect whether one target has changed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsVersion(String);

impl FsVersion {
    /// Wraps a version computed by the provider.
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }
}

/// Kind of filesystem entry returned by the metadata operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsEntryType {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// An entry that cannot be read or written as a regular file.
    Other,
}

/// Metadata about the target at the time of inspection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsStat {
    /// Version identifying the observed entry.
    pub version: FsVersion,
    /// Entry kind.
    pub kind: FsEntryType,
    /// Size in bytes.
    pub size: u64,
    /// Modification time from the same metadata observation, when representable.
    /// This is an ordering hint, not a version token or an authorization fact.
    pub modified: Option<SystemTime>,
}

/// Text and the version read from one regular file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsTextRead {
    /// Complete text within the configured limit.
    pub text: String,
    /// Version corresponding to the returned text.
    pub version: FsVersion,
}

/// Conditional writes serialize per target within one provider. External changes
/// are checked immediately before publication, with races in the final check-to-
/// replacement interval requiring coordination outside this service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FsWriteIntent {
    /// Atomically create or replace without an expected version.
    Unconditional,
    /// Publish only when there is no existing target.
    CreateIfAbsent,
    /// Replace only when the current version matches the expected version.
    ReplaceIfVersion {
        /// Version supplied by the caller.
        version: FsVersion,
    },
}

/// Operation that the provider committed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsWriteOperation {
    /// A new file was created.
    Create,
    /// An existing file was replaced.
    Update,
}

/// Result of a committed write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsWriteOutcome {
    /// The committed operation.
    pub operation: FsWriteOperation,
    /// A committed write may require a reread when its version cannot be attributed.
    pub version: Option<FsVersion>,
    /// Previous LF-normalized text when a bounded diff basis was available.
    pub before: Option<String>,
    /// Published text, LF-normalized for computing a diff.
    pub after: String,
}

/// Entry type when inspecting the path itself, including its final link.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsPathType {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// A symbolic link, including a dangling one.
    Symlink,
    /// Any other host entry, such as a socket.
    Other,
}

/// Metadata from inspecting a path without following the final symlink.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsPathStat {
    /// Kind of the directory entry itself.
    pub kind: FsPathType,
    /// Version of the entry observed by this lookup.
    pub version: FsVersion,
    /// Size in bytes when the host reports it.
    pub size: Option<u64>,
}

/// A direct child of a directory. Names retain their native encoding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsDirEntry {
    /// Original filename within the enumerated directory.
    pub name: OsString,
    /// Kind of the resolved child, or Other when the link target is unavailable.
    pub kind: FsEntryType,
    /// Child identity for subsequent file operations.
    pub target: FsTarget,
    /// Version when the child could be inspected.
    pub version: Option<FsVersion>,
    /// Byte length when the child is a regular file of known size.
    pub size: Option<u64>,
}

/// Condition for changing or removing an existing regular file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FsMutationGuard {
    /// Apply to the existing target after checking its identity and type.
    Any,
    /// Require the same version that the caller observed.
    IfVersion(FsVersion),
}

/// Replace a nonempty literal, requiring uniqueness unless all matches are requested.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsEditRequest {
    /// Nonempty text to find in the LF-normalized input.
    pub old_string: String,
    /// Replacement text. An empty value deletes the match.
    pub new_string: String,
    /// Replace every nonoverlapping match, or require a unique match when false.
    pub replace_all: bool,
}

/// One parsed patch hunk. Line arrays contain content without patch prefixes or newlines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsPatchHunk {
    /// One-based line in the original patch for diagnostics.
    pub line_number: usize,
    /// Optional line anchoring the search before this hunk.
    pub context: Option<String>,
    /// Lines to match at the selected location.
    pub old_lines: Vec<String>,
    /// Lines to insert at the match.
    pub new_lines: Vec<String>,
    /// Restrict matching to the end of the file.
    pub is_end_of_file: bool,
}

/// LF-normalized text before and after one committed edit or patch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsEditOutcome {
    /// Text read and matched under the mutation lock.
    pub before: String,
    /// Text published by this operation.
    pub after: String,
    /// Version when it can be attributed to this publication.
    pub version: Option<FsVersion>,
    /// Nonoverlapping replacements for an edit, or applied hunks for a patch.
    pub replacements: usize,
}

/// Successful removal of a regular file, with its optional bounded diff basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsDeleteOutcome {
    /// LF-normalized contents when available within the diff budget.
    pub before: Option<String>,
}

/// Independent conditions for the two targets of a move, with an optional source patch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsMoveOptions {
    /// Condition on the observed source file.
    pub source_guard: FsMutationGuard,
    /// Creation or replacement condition on the destination.
    pub destination_intent: FsWriteIntent,
    /// Optional patch to apply to the source text for the destination.
    pub hunks: Option<Vec<FsPatchHunk>>,
}

/// Source cleanup after the destination has been published.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FsMoveSourceStatus {
    /// Source removal completed.
    Deleted,
    /// The destination committed but source removal could not be confirmed.
    RemovalFailed {
        /// Failure category for the source removal.
        code: FsErrorCode,
        /// Diagnostic from the attempted removal.
        message: String,
    },
}

/// Destination publication is final, including when source cleanup failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsMoveOutcome {
    /// Original LF-normalized source text when available within the diff budget.
    pub source_before: Option<String>,
    /// Committed destination operation and its diff material.
    pub destination: FsWriteOutcome,
    /// Outcome of source cleanup after publishing the destination.
    pub source_status: FsMoveSourceStatus,
}

/// Stable failure classification shared by the provider and its callers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsErrorCode {
    /// A directory listing was requested for a different kind of target.
    NotDirectory,
    /// The edit's literal was empty or absent.
    EditNotFound,
    /// A unique replacement was requested but several matches were found.
    AmbiguousEdit,
    /// A patch hunk did not match the current text.
    PatchMismatch,
    /// Move source and destination resolve to the same target.
    SameTarget,
    /// The requested path or entry is missing.
    NotFound,
    /// The file cannot be treated as UTF-8 text.
    NotText,
    /// A regular file operation was requested for a different kind of entry.
    NotRegularFile,
    /// Host filesystem permissions prevent the operation.
    PermissionDenied,
    /// The host filesystem operation failed.
    IoError,
    /// The request was cancelled before completion.
    Aborted,
    /// The operation exceeds its byte bound.
    TooLarge,
    /// The target identity or version changed.
    StaleVersion,
    /// An atomic create found an existing regular file.
    AlreadyExists,
    /// The service provider is retired.
    Unavailable,
}

impl FsErrorCode {
    /// Returns the stable error identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotDirectory => "not_directory",
            Self::EditNotFound => "edit_not_found",
            Self::AmbiguousEdit => "ambiguous_edit",
            Self::PatchMismatch => "patch_mismatch",
            Self::SameTarget => "same_target",
            Self::NotFound => "not_found",
            Self::NotText => "not_text",
            Self::NotRegularFile => "not_regular_file",
            Self::PermissionDenied => "permission_denied",
            Self::IoError => "io_error",
            Self::Aborted => "aborted",
            Self::TooLarge => "too_large",
            Self::StaleVersion => "stale_version",
            Self::AlreadyExists => "already_exists",
            Self::Unavailable => "unavailable",
        }
    }

    /// Maps the filesystem error to the common Core error category.
    pub fn category(self) -> ErrorCategory {
        match self {
            Self::NotDirectory | Self::SameTarget => ErrorCategory::Validation,
            Self::EditNotFound | Self::AmbiguousEdit | Self::PatchMismatch => {
                ErrorCategory::Conflict
            }
            Self::NotFound => ErrorCategory::NotFound,
            Self::NotText | Self::NotRegularFile => ErrorCategory::Validation,
            Self::TooLarge => ErrorCategory::ResourceExhausted,
            Self::StaleVersion | Self::AlreadyExists => ErrorCategory::Conflict,
            Self::PermissionDenied => ErrorCategory::PermissionDenied,
            Self::Aborted => ErrorCategory::Cancelled,
            Self::IoError => ErrorCategory::Internal,
            Self::Unavailable => ErrorCategory::Unavailable,
        }
    }
}

/// A local filesystem failure and its optional underlying error.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct FsError {
    /// Stable error classification.
    pub code: FsErrorCode,
    /// Diagnostic text.
    pub message: String,
    /// Underlying I/O or runtime error, when available.
    #[source]
    pub cause: Option<Box<dyn Error + Send + Sync>>,
}

impl FsError {
    /// Constructs a filesystem failure with no underlying error.
    pub fn new(code: FsErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            cause: None,
        }
    }

    /// Constructs a filesystem failure and preserves its cause.
    pub fn with_cause(
        code: FsErrorCode,
        message: impl Into<String>,
        cause: impl Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            cause: Some(Box::new(cause)),
            ..Self::new(code, message)
        }
    }
}
