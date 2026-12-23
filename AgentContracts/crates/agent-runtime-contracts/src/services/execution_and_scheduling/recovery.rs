//! 宿主拥有执行恢复日志。执行器只在可信的插件上下文中使用该端口。
use crate::execution_and_scheduling::{
    RecoveryKey, RecoveryOperation, RecoveryReceipt, RunAgentRequest, SubmissionId,
};
use core_contracts::SessionId;

/// 该端口与 AgentRuntimeApi 独立发布，旧版实现无需增加方法。
pub trait AgentRecoveryApi: Send + Sync {
    /// 以同一事务登记输入和初始安全点。仅允许保存可按原身份恢复的私有输入。
    /// 已认领的请求必须与旧输入匹配，并且每次认领仅允许一次交付。
    fn admit(
        &self,
        request: &RunAgentRequest,
        submission: &SubmissionId,
        workspace: Option<&str>,
        resumable: bool,
        claim: Option<&RecoveryKey>,
    ) -> Result<RecoveryKey, RecoveryError>;

    /// 返回当前宿主持有的尝试。未登记的内部输入返回 None，旧代次返回错误。
    fn owned(
        &self,
        session: &SessionId,
        submission: &SubmissionId,
    ) -> Result<Option<RecoveryKey>, RecoveryError>;

    /// 执行或对账尚未结束时，归档不能移走该会话。
    fn protects(&self, session: &SessionId) -> Result<bool, RecoveryError>;

    /// checkpoint 只推进已登记的输入。
    /// claim 的胜者取得下一尝试号。reconcile 不触发工具调用。
    fn apply(&self, operation: RecoveryOperation) -> Result<RecoveryReceipt, RecoveryError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryError {
    StaleAttempt,
    UnsafeResume,
    InvalidOperation,
    Unavailable,
}

pub struct AgentRecoveryService {
    pub api: Box<dyn AgentRecoveryApi>,
}

impl cordis_rs::Service for AgentRecoveryService {
    const NAME: &'static str = "agent_runtime.recovery.v1";
}
