//! Join a trusted preflight to the actual user request and its terminal event.
//! An opt-in user query can accompany a positive reply. Tool input and reply text stay out.
use crate::store::{CapturedQuery, Evidence, Key};
use core_contracts::AgentIdentity;
use permission_contracts::{
    RuleFallbackRequest,
    events::{
        EventEnvelope, PermissionReply, PermissionRequestAskedProperties, PermissionRequestOutcome,
        PermissionRequestResolvedProperties,
    },
};
use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    path::PathBuf,
    time::{Duration, Instant},
};

const LIMIT: usize = 1024;
const PREFLIGHT_TTL: Duration = Duration::from_secs(30 * 60);
type Id = (String, String);

#[derive(Debug)]
pub(super) struct CapacityExceeded;

struct Binding {
    key: Key,
    // Native Ask or a cancelled fallback lookup can only produce negative evidence.
    epoch: Option<i64>,
    query: Option<CapturedQuery>,
    workspace: Option<String>,
    agent: String,
    target: PathBuf,
    time: Instant,
}

impl Binding {
    fn matches(&self, agent: &str, workspace: &Option<String>) -> bool {
        self.agent == agent && (workspace.is_none() || self.workspace == *workspace)
    }
}

pub(super) struct Asked {
    id: Id,
    agent: String,
    workspace: Option<String>,
    call: String,
    operation: &'static str,
    target: String,
}

pub(super) struct Terminal {
    id: Id,
    agent: String,
    workspace: Option<String>,
    approved: Option<bool>,
}

#[derive(Default)]
pub(super) struct Pending {
    calls: HashMap<Id, Binding>,
    // Once asked, only the approval service knows when the request is final.
    requests: HashMap<Id, Binding>,
    // Publication of Asked can lag a concurrent reply. Never cache the full event.
    early: HashMap<Id, (Instant, Terminal)>,
    // A redelivered terminal must not occupy an early slot for a different call.
    completed: VecDeque<Id>,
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

impl Asked {
    pub fn from_event(event: &EventEnvelope<PermissionRequestAskedProperties>) -> Option<Self> {
        let p = &event.properties;
        let session = event.session_id.as_ref()?;
        let agent = root_agent(session, p.identity.as_ref())?;
        let operation = match (
            p.tool.as_str(),
            p.input.get("overwrite").map(|v| v.as_bool()),
        ) {
            ("Edit", None) => "edit",
            ("Write", None | Some(Some(false))) => "create",
            ("Write", Some(Some(true))) => "overwrite",
            _ => return None,
        };
        Some(Self {
            id: (session.clone(), p.request_id.clone()),
            agent: agent.into(),
            workspace: event.workspace.clone(),
            call: p.call_id.clone()?,
            target: p.input.get("file_path")?.as_str()?.to_owned(),
            operation,
        })
    }
}

impl Terminal {
    pub fn from_event(event: &EventEnvelope<PermissionRequestResolvedProperties>) -> Option<Self> {
        let p = &event.properties;
        let session = event.session_id.as_ref()?;
        let agent = root_agent(session, p.identity.as_ref())?;
        let approved = match (p.outcome, p.reply) {
            (
                PermissionRequestOutcome::Approved,
                Some(PermissionReply::Once | PermissionReply::Always),
            ) => Some(true),
            (PermissionRequestOutcome::Rejected, Some(PermissionReply::Reject)) => Some(false),
            _ => None,
        };
        Some(Self {
            id: (session.clone(), p.request_id.clone()),
            agent: agent.into(),
            workspace: event.workspace.clone(),
            approved,
        })
    }

    fn finish(self, binding: Binding) -> Option<Evidence> {
        let approved = self.approved?;
        if approved && binding.epoch.is_none() {
            return None;
        }
        Some(Evidence {
            key: binding.key,
            epoch: binding.epoch.unwrap_or_default(),
            session: self.id.0,
            id: self.id.1,
            query: if approved { binding.query } else { None },
            approved,
        })
    }
}

impl Pending {
    pub fn track(
        &mut self,
        request: &RuleFallbackRequest,
        key: Key,
        epoch: Option<i64>,
        query: Option<CapturedQuery>,
    ) {
        self.calls.retain(|_, v| v.time.elapsed() < PREFLIGHT_TTL);
        self.early.retain(|_, (at, _)| at.elapsed() < PREFLIGHT_TTL);
        let id = (request.session_id.clone(), request.call_id.clone());
        // The approval event has no run id. On a reused preflight id we
        // cannot determine which run supplied the intent.
        let reused = self.calls.contains_key(&id);
        let query = query.filter(|_| epoch.is_some() && !reused);
        if self.calls.len() >= LIMIT
            && !reused
            && let Some(id) = self
                .calls
                .iter()
                .min_by_key(|(_, b)| b.time)
                .map(|(k, _)| k.clone())
        {
            self.calls.remove(&id);
        }
        self.calls.insert(
            id,
            Binding {
                key,
                epoch,
                query,
                workspace: request.workspace_id.clone(),
                agent: request.agent_id.clone(),
                target: request.target_path.clone(),
                time: Instant::now(),
            },
        );
    }

    fn finish(&mut self, terminal: Terminal, binding: Binding) -> Option<Evidence> {
        if self.completed.len() >= LIMIT {
            self.completed.pop_front();
        }
        self.completed.push_back(terminal.id.clone());
        terminal.finish(binding)
    }

    pub fn asked(&mut self, ask: Asked) -> Result<Option<Evidence>, CapacityExceeded> {
        let Entry::Occupied(preflight) = self.calls.entry((ask.id.0.clone(), ask.call)) else {
            return Ok(None);
        };
        let binding = preflight.get();
        if binding.time.elapsed() >= PREFLIGHT_TTL
            || ask.id.1.is_empty()
            || !binding.matches(&ask.agent, &ask.workspace)
            || binding.key.operation != ask.operation
            || binding.target.to_str() != Some(ask.target.as_str())
            || self.requests.contains_key(&ask.id)
            || self.completed.contains(&ask.id)
        {
            return Ok(None);
        }
        let binding = preflight.remove();
        if let Some((at, early)) = self.early.remove(&ask.id)
            && at >= binding.time
            && binding.matches(&early.agent, &early.workspace)
        {
            return Ok(self.finish(early, binding));
        }
        if self.requests.len() >= LIMIT {
            return Err(CapacityExceeded);
        }
        self.requests.insert(ask.id, binding);
        Ok(None)
    }

    pub fn resolved(&mut self, reply: Terminal) -> Result<Option<Evidence>, CapacityExceeded> {
        if let Entry::Occupied(request) = self.requests.entry(reply.id.clone()) {
            if !request.get().matches(&reply.agent, &reply.workspace) {
                return Ok(None);
            }
            let binding = request.remove();
            return Ok(self.finish(reply, binding));
        }
        // A terminal alone never authorizes or revokes. Only keep it if there
        // is already an eligible preflight in the same session and identity.
        if !reply.id.1.is_empty()
            && !self.completed.contains(&reply.id)
            && self.calls.iter().any(|((session, _), b)| {
                session == &reply.id.0
                    && b.time.elapsed() < PREFLIGHT_TTL
                    && b.matches(&reply.agent, &reply.workspace)
            })
        {
            let full = self.early.len() >= LIMIT;
            if let Entry::Vacant(slot) = self.early.entry(reply.id.clone()) {
                if full {
                    return Err(CapacityExceeded);
                }
                slot.insert((Instant::now(), reply));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/plugin/collector.rs"]
mod tests;
