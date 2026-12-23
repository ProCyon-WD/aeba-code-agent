//! Configuration field changes and update policies.

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum UpdatePolicy {
    HotUpdate,
    FiberUpdate,
    EraReplace,
}

#[derive(Debug, Eq, PartialEq)]
pub struct FieldChange {
    pub path: String,
    pub policy: UpdatePolicy,
    pub old_digest: String,
    pub new_digest: String,
}
