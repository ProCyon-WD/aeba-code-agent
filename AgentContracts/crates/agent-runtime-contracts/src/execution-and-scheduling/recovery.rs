//! 共享宿主与执行器之间的恢复记录。正文、工具输出和设备凭据留在各自的持久化存储中。

use crate::execution_and_scheduling::{RunId, SubmissionId};
use core_contracts::SessionId;
use serde::{Deserialize, Serialize};

/// 同一提交的尝试号只增不减。旧尝试的工具回执不得覆盖新代次。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryKey {
    pub session_id: SessionId,
    pub submission_id: SubmissionId,
    pub attempt: u64,
}

/// 只有 Queued 表示输入尚未交给执行循环。其他非终态必须从已验证的执行安全点恢复。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryPhase {
    Queued,
    Running,
    Consumed,
    Waiting,
    Finished,
    Cancelled,
    NeedsReview,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolEvidence {
    Started,
    Completed,
    NotExecuted,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum RecoveryOperation {
    /// 受理时引用原输入，启动前登记 run_id，结束或取消时封闭提交。
    Checkpoint {
        key: RecoveryKey,
        phase: RecoveryPhase,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        run_id: Option<RunId>,
    },
    /// 比较并交换旧尝试号。截止时间和主体资格由宿主判定。
    Claim { key: RecoveryKey },
    /// started 必须先于工具执行持久化。unknown 不能被视为未执行。
    Reconcile {
        key: RecoveryKey,
        run_id: RunId,
        call_id: String,
        evidence: ToolEvidence,
    },
}

/// 调用方使用返回的尝试号继续写入。重复认领或迟到回执不产生新的执行许可。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryReceipt {
    pub key: RecoveryKey,
    pub phase: RecoveryPhase,
}
