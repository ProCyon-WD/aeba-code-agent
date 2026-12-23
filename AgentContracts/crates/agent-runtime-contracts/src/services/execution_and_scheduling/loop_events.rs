//! Loop 阶段通知和各类 Waterfall 的载荷。对应的事件类型定义在 [`super::events`]。

use crate::execution_and_scheduling::{
    LoopError, LoopErrorReason, LoopOutcome, LoopPayload, Phase, PhaseResult, RunId, SkipReason,
    StopReason, TurnSummary, UsageSummary,
};
use core_contracts::{SessionId, TurnId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopStageNotification {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: Option<TurnId>,
    pub stage: LoopStage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopStage {
    LoopStart,
    TurnStart,
    Before(Phase),
    After {
        phase: Phase,
        result: PhaseResult,
        skipped: Option<SkipReason>,
        error: Option<LoopErrorReason>,
        tool_call_count: Option<usize>,
    },
    TurnEnd,
    Finalized {
        finalize_complete: bool,
        succeeded: bool,
        stop_reason: Option<StopReason>,
    },
    LoopEnd {
        outcome: LoopOutcome,
        stop_reason: Option<StopReason>,
        turn_count: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopLifecycleStage {
    BeforeLoopStart,
    BeforeTurnStart,
    AfterTurnEnd,
    BeforeLoopEnd,
}

#[derive(Clone)]
pub struct LoopLifecycleHook {
    pub session_id: SessionId,
    pub run_id: RunId,
    /// 仅 Turn 级 Waterfall 携带当前 TurnId。
    pub turn_id: Option<TurnId>,
    pub stage: LoopLifecycleStage,
    pub payload: LoopPayload,
    /// 本次 Run 到此刻的累计用量。
    pub run_usage: UsageSummary,
    /// 刚结算的 Turn 的用量；只在 `AfterTurnEnd` 阶段有值。
    pub turn_usage: Option<UsageSummary>,
}

#[derive(Clone)]
pub struct LoopPhaseHook {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub phase: Phase,
    /// 前置链为 None，后置链携带阶段处理结果。
    pub result: Option<PhaseResult>,
    pub payload: LoopPayload,
}

#[derive(Clone)]
pub struct LoopContinuationInput {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn: TurnSummary,
    pub turn_count: usize,
    pub tool_call_count: usize,
    /// 本轮出错时携带最后一个错误，供监听器判断是否要求重试。
    pub error: Option<LoopError>,
}
