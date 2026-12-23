//! 跨插件共享的预算数据及其不变量。

use crate::{ErrorCategory, TurnState};

/// 单个 Turn 的资源上限与已用计数。
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub max_steps: u32,
    pub max_tool_calls: u32,
    pub used_steps: u32,
    pub used_tool_calls: u32,
}

impl Budget {
    /// 创建计数归零、步骤和工具调用上限固定的预算。
    pub fn new(max_steps: u32, max_tool_calls: u32) -> Self {
        Self {
            max_steps,
            max_tool_calls,
            used_steps: 0,
            used_tool_calls: 0,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum KernelError {
    InvalidTransition { from: TurnState, to: TurnState },
    StateVersionExhausted,
    BudgetExceeded,
    Cancelled,
}

impl KernelError {
    /// 把内核失败映射为与传输协议无关的错误类别。
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::InvalidTransition { .. } => ErrorCategory::Conflict,
            Self::BudgetExceeded | Self::StateVersionExhausted => ErrorCategory::ResourceExhausted,
            Self::Cancelled => ErrorCategory::Cancelled,
        }
    }
}
