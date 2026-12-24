//! Join a trusted preflight to the actual user request, then to its terminal
//! reply. Never retain tool contents, tool output, or the model's prompt.
use crate::store::{Evidence, Key};
use core_contracts::AgentIdentity;
use permission_contracts::{
    RuleFallbackRequest,
    events::{
        EventEnvelope, PermissionReply, PermissionRequestAskedProperties, PermissionRequestOutcome,
        PermissionRequestResolvedProperties,
    },
};
use std::{
    collections::{HashMap, hash_map::Entry},
    path::PathBuf,
    time::{Duration, Instant},
};

const LIMIT: usize = 1024;
const PREFLIGHT_TTL: Duration = Duration::from_secs(30 * 60);
type Id = (String, String);

#[derive(Debug)]
pub(super) struct CapacityExceeded;

// Session-scoped public events normally omit workspace (permission-contracts).
// If supplied, it must agree with the trusted preflight on both events.
struct Binding {
    key: Key,
    epoch: i64,
    workspace: Option<String>,
    agent: String,
    target: PathBuf,
    time: Instant,
}

#[derive(Default)]
pub(super) struct Pending {
    calls: HashMap<Id, Binding>,
    // Once asked, only the approval service knows when the request is final.
    // Keep these bindings until a reply, expiry, cancellation or plugin shutdown.
    requests: HashMap<Id, Binding>,
}

fn root_agent<'a>(session: &str, identity: Option<&'a AgentIdentity>) -> Option<&'a str> {
    let actor = identity?;
    (actor.session_id.as_str() == session
        && actor.main_session_id == actor.session_id
        && actor.main_agent_id == actor.agent_id
        && actor.parent_agent_id.is_none()
        && actor.source.is_none()
        && actor.parent_session_id.is_none())
    .then(|| actor.agent_id.as_str())
}

impl Pending {
    pub fn track(&mut self, request: &RuleFallbackRequest, key: Key, epoch: i64) {
        self.calls
            .retain(|_, value| value.time.elapsed() < PREFLIGHT_TTL);
        if self.calls.len() >= LIMIT {
            // Most calls will never ask (e.g. Auto allowed them). Bound those
            // entries separately so they cannot displace real pending requests.
            if let Some(id) = self
                .calls
                .iter()
                .min_by_key(|(_, binding)| binding.time)
                .map(|(k, _)| k.clone())
            {
                self.calls.remove(&id);
            }
        }
        self.calls.insert(
            (request.session_id.clone(), request.call_id.clone()),
            Binding {
                key,
                epoch,
                workspace: request.workspace_id.clone(),
                agent: request.agent_id.clone(),
                target: request.target_path.clone(),
                time: Instant::now(),
            },
        );
    }

    pub fn asked(
        &mut self,
        event: &EventEnvelope<PermissionRequestAskedProperties>,
    ) -> Result<(), CapacityExceeded> {
        let p = &event.properties;
        let (Some(session), Some(call)) = (&event.session_id, &p.call_id) else {
            return Ok(());
        };
        let Some(agent) = root_agent(session, p.identity.as_ref()) else {
            return Ok(());
        };
        let Entry::Occupied(preflight) = self.calls.entry((session.clone(), call.clone())) else {
            return Ok(());
        };
        let binding = preflight.get();
        let operation = match (
            p.tool.as_str(),
            p.input.get("overwrite").map(|v| v.as_bool()),
        ) {
            ("Edit", None) => "edit",
            ("Write", None | Some(Some(false))) => "create",
            ("Write", Some(Some(true))) => "overwrite",
            _ => return Ok(()),
        };
        if binding.time.elapsed() >= PREFLIGHT_TTL
            || (event.workspace.is_some() && event.workspace != binding.workspace)
            || p.request_id.is_empty()
            || binding.agent != agent
            || binding.key.operation != operation
            || p.input.get("file_path").and_then(|v| v.as_str()) != binding.target.to_str()
        {
            return Ok(());
        }
        let binding = preflight.remove();
        let full = self.requests.len() >= LIMIT;
        if let Entry::Vacant(slot) = self.requests.entry((session.clone(), p.request_id.clone())) {
            if full {
                return Err(CapacityExceeded);
            }
            slot.insert(binding);
        }
        Ok(())
    }

    pub fn resolved(
        &mut self,
        event: &EventEnvelope<PermissionRequestResolvedProperties>,
    ) -> Option<Evidence> {
        let p = &event.properties;
        let session = event.session_id.as_deref()?;
        let Entry::Occupied(request) = self
            .requests
            .entry((session.to_owned(), p.request_id.clone()))
        else {
            return None;
        };
        let binding = request.get();
        if (event.workspace.is_some() && event.workspace != binding.workspace)
            || root_agent(session, p.identity.as_ref())? != binding.agent
        {
            return None;
        }
        let binding = request.remove();
        let approved = match (p.outcome, p.reply) {
            (
                PermissionRequestOutcome::Approved,
                Some(PermissionReply::Once | PermissionReply::Always),
            ) => true,
            (PermissionRequestOutcome::Rejected, Some(PermissionReply::Reject)) => false,
            _ => return None,
        };
        Some(Evidence {
            key: binding.key,
            epoch: binding.epoch,
            session: session.to_owned(),
            id: p.request_id.clone(),
            approved,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/plugin/collector.rs"]
mod tests;
