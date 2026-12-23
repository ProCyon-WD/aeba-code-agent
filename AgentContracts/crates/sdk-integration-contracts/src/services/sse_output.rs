//! 规范事件到 Server 传输协议的独立出口，转换失败必须向连接传播。

use core_contracts::sse_event::PublicEventEnvelope;
use serde_json::Value;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum SseOutputFrame {
    Data {
        event: PublicEventEnvelope,
        fact_id: String,
        parent_session_id: Option<String>,
        global: bool,
    },
    Connected {
        /// 历史客户端用它识别总线重启；不能复用跨重启保留的 journal_id。
        epoch: String,
        journal_id: String,
        workspace: Option<String>,
        global: bool,
        cursor: String,
    },
    Heartbeat {
        interval_ms: u64,
    },
    Checkpoint {
        cursor: String,
        replay_complete: bool,
    },
    Reset {
        reason: String,
        cursor: String,
        current_event_id: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct SseWireFrame {
    pub event: String,
    pub data: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SseOutputError {
    #[error("invalid public event envelope")]
    InvalidEnvelope,
    #[error("SSE output adapter is unavailable")]
    Unavailable,
    #[error("SSE output conversion failed")]
    ConversionFailed,
}

pub trait SseOutputAdapter: Send + Sync {
    fn convert(&self, frame: &SseOutputFrame) -> Result<SseWireFrame, SseOutputError>;
}

pub struct SseOutputService(pub Arc<dyn SseOutputAdapter>);

impl cordis_rs::Service for SseOutputService {
    const NAME: &'static str = "sdk.sse.output";
}
