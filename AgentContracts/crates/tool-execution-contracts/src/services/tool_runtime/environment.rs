//! Typed Cordis environment-contribution binding on the existing Runtime service.
//!
//! One waterfall produces the environment of a tool call's child processes.
//! Every listener receives the contributions of the listeners after it, adds
//! its own and returns the result, so the earlier listener is applied last
//! and wins. A listener that returns without delegating discards every
//! contribution after it.

use crate::ToolPolicyInput;
use cordis_rs::Event;
use std::{collections::BTreeMap, sync::Arc};

/// One environment variable as a contributor states it: a value sets or
/// overrides the variable, and `None` removes it.
pub type ToolEnvironmentValue = Option<String>;

/// The environment a tool call contributes to its child processes.
///
/// Values are strings because they cross a plugin boundary; the process
/// executor converts them to the platform's native representation.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ToolEnvironmentContribution {
    entries: BTreeMap<String, ToolEnvironmentValue>,
}

impl ToolEnvironmentContribution {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set or override one variable.
    pub fn set(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.entries.insert(name.into(), Some(value.into()));
        self
    }

    /// Remove one variable, including when a later contributor sets it.
    pub fn remove(mut self, name: impl Into<String>) -> Self {
        self.entries.insert(name.into(), None);
        self
    }

    /// The variables this contribution sets or removes.
    pub fn entries(&self) -> &BTreeMap<String, ToolEnvironmentValue> {
        &self.entries
    }

    /// Apply this contribution over another. Within one contribution a
    /// removal and a set of the same name cannot both be present, so the
    /// order of the two loops does not matter.
    pub fn over(self, other: &ToolEnvironmentContribution) -> ToolEnvironmentContribution {
        let mut merged = other.clone();
        for (name, value) in self.entries {
            match value {
                Some(value) => {
                    merged.entries.insert(name, Some(value));
                }
                None => {
                    merged.entries.remove(&name);
                }
            }
        }
        merged
    }

    /// Whether this contribution changes any variable.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Apply a contribution over a host environment of explicit entries, where
/// `None` removes an ambient key. The host's entries win: a contributor can
/// add a variable and remove an ambient one, but neither change nor remove
/// what the host set explicitly. A contribution entry and a host entry of the
/// same name is therefore resolved in favour of the host.
pub fn apply_environment(
    environment: &ToolEnvironmentContribution,
    base: &BTreeMap<std::ffi::OsString, Option<std::ffi::OsString>>,
) -> BTreeMap<std::ffi::OsString, Option<std::ffi::OsString>> {
    let mut merged = base.clone();
    for (name, value) in environment.entries() {
        let name = std::ffi::OsString::from(name);
        if merged.contains_key(&name) {
            continue;
        }
        match value {
            Some(value) => {
                merged.insert(name, Some(std::ffi::OsString::from(value)));
            }
            None => {
                merged.insert(name, None);
            }
        }
    }
    merged
}

/// What a contributor sees: the call and the environment it starts from.
#[derive(Clone)]
pub struct ToolEnvironmentRequest {
    input: Arc<ToolPolicyInput>,
    base_environment: ToolEnvironmentContribution,
}

impl ToolEnvironmentRequest {
    pub fn new(input: Arc<ToolPolicyInput>, base_environment: ToolEnvironmentContribution) -> Self {
        Self {
            input,
            base_environment,
        }
    }

    /// The call this environment is for, with its caller, effective
    /// arguments and origin.
    pub fn input(&self) -> &ToolPolicyInput {
        &self.input
    }

    /// The environment the host assembled for the tool before any
    /// contribution. It is read-only: a contributor adds to it and does not
    /// replace it.
    pub fn base_environment(&self) -> &ToolEnvironmentContribution {
        &self.base_environment
    }
}

/// Collected before a tool runs. The result becomes the environment of the
/// tool's child processes. The terminal of the waterfall is an empty
/// contribution.
pub struct ToolEnvironmentEvent;

impl Event for ToolEnvironmentEvent {
    const NAME: &'static str = "tool.environment";
    type Args = ToolEnvironmentRequest;
    type Output = ToolEnvironmentContribution;
}
