//! Match only normalized local files. The permission service supplies the frozen
//! registration source and subject path independently of the model's JSON.
use crate::store::Key;
use permission_contracts::RuleFallbackRequest;
use std::{
    fs,
    io::ErrorKind,
    path::{Component, Path},
};

pub(crate) fn eligible(request: &RuleFallbackRequest) -> bool {
    matches!(request.mode_id.as_str(), "auto" | "default")
        && !request.is_read_only
        && request.subject_id == "agent_runtime"
        && !request.agent_id.is_empty()
        && !request.session_id.is_empty()
        && !request.call_id.is_empty()
        && matches!(
            (request.tool_name.as_str(), request.tool_source.as_str()),
            ("Write", "codeagent/tool/write") | ("Edit", "codeagent/tool/edit")
        )
}

pub(crate) fn protected(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with('.')
        || name.contains([':', '\\'])
        || name.chars().any(char::is_control)
        || matches!(
            lower.as_str(),
            "credentials"
                | "credentials.json"
                | "secrets"
                | "secrets.json"
                | "id_rsa"
                | "id_ed25519"
                | "authorized_keys"
                | "settings.json"
                | "settings.local.json"
                | "aeba.sqlite3"
        )
        || [".key", ".pem", ".p12", ".pfx", ".kdbx"]
            .iter()
            .any(|s| lower.ends_with(s))
}

/// Prefer a missed exemption over an ambiguous binding. In particular, never
/// infer overwrite permission from an earlier create at the same path.
pub(crate) fn key(request: &RuleFallbackRequest, state: &Path) -> Option<Key> {
    if !eligible(request) || !request.working_directory.is_absolute() {
        return None;
    }
    let root = request.working_directory.canonicalize().ok()?;
    let relative = request
        .target_path
        .strip_prefix(&request.working_directory)
        .ok()?;
    let mut path = root.clone();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let Component::Normal(name) = component else {
            return None;
        };
        if protected(name.to_str()?) {
            return None;
        }
        path.push(name);
        if components.peek().is_some() && !fs::symlink_metadata(&path).ok()?.is_dir() {
            return None;
        }
    }
    if path == root || path.starts_with(state.canonicalize().ok()?) {
        return None;
    }
    let exists = match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.nlink() != 1 {
                    return None;
                }
            }
            true
        }
        Err(err) if err.kind() == ErrorKind::NotFound => false,
        _ => return None,
    };
    let operation = match (
        request.tool_name.as_str(),
        request.overwrite.unwrap_or(false),
        exists,
    ) {
        ("Write", false, false) => "create",
        ("Write", true, true) => "overwrite",
        ("Edit", false, true) => "edit",
        _ => return None,
    };
    let physical = if exists {
        path.canonicalize().ok()?
    } else {
        path.parent()?.canonicalize().ok()?.join(path.file_name()?)
    };
    if physical != path || !physical.starts_with(&root) {
        return None;
    }
    // Root agent ids are per session. The data directory, trusted runtime role,
    // optional workspace identity and physical root define the reusable scope.
    let subject = match request.workspace_id.as_deref() {
        Some(id) => format!("{}:main:{id}", request.subject_id),
        None => format!("{}:main", request.subject_id),
    };
    Some(Key {
        subject,
        workspace: root.to_str()?.to_owned(),
        operation: operation.into(),
        path: physical.to_str()?.to_owned(),
    })
}
