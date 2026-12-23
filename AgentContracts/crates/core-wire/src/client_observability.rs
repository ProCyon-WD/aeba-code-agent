//! W-D18 version 1 client observation payloads.
//!
//! The canonical definition lives in AgentContracts. Before this contract is
//! published, standalone consumers synchronize their snapshots with
//! AgentContracts/scripts/sync_client_observability.py.

use serde::{Deserialize, Serialize};

pub const VERSION: u8 = 1;

/// Optional on GET /api/v2/global/health from an authenticated local launcher.
/// Carries a registration-only Request and a bounded Response as compact JSON.
/// Missing or invalid negotiation falls back to the regular asynchronous POST.
pub const REGISTRATION_HEADER: &str = "x-codeagent-observation";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u8,
    pub journey_id: String,
    pub monotonic_us: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_epoch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped_through: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<Record>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub close: bool,
}

impl Request {
    pub fn is_empty(&self) -> bool {
        self.activation_epoch.is_some()
            && self.records.is_empty()
            && self.dropped_through.is_none()
            && !self.close
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub version: u8,
    pub activation_epoch: String,
    pub ack: u64,
    pub grants: Vec<Grant>,
    pub rejected: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub sampled: bool,
    pub trace_id: String,
    pub root_span_id: String,
    pub client_span_id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub seq: u64,
    pub monotonic_us: u64,
    pub trace_id: String,
    pub span_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_span_id: Option<String>,
    pub name: String,
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_us: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
}
