//! Agent Runtime 的对外服务契约：由插件实现，宿主通过它提交输入、控制实例并领取报告。
//!
//! 契约只依赖本 crate 的数据结构，不携带任何插件实现类型。提交输入和领取终态
//! 都通过本接口完成；实例控制句柄是插件自身的具体类型，不属于本契约。

use crate::execution_and_scheduling::{
    AbortReceipt, AgentError, AgentSnapshot, RunAgentReceipt, RunAgentRequest, RunId,
    RuntimeLifecycle, ShutdownMode, SubmissionId, SubmissionReport,
};
use cordis_rs::Service;
use core_contracts::SessionId;
use futures_util::future::BoxFuture;

/// Runtime 对外暴露的业务接口。
///
/// 实现方持有 `sessionId → AgentInstance` 的实例目录，并在内部按实例的 FIFO 队列
/// 调度 worker 执行。异步方法返回已装箱的 Future，使接口可以作为 trait 对象经
/// [`AgentRuntimeService`] 发布给其他插件。
pub trait AgentRuntimeApi: Send + Sync {
    /// 受理一条输入；返回回执后由该实例的 worker 执行。
    fn run_agent<'a>(
        &'a self,
        request: RunAgentRequest,
    ) -> BoxFuture<'a, Result<RunAgentReceipt, AgentError>>;
    /// 等待一条已受理输入的终态；报告尚未产生时挂起，直到结算、取消或实例关闭。
    ///
    /// 排队中的输入同样等待到出队执行后返回。超时由调用方在返回的 Future 外处理。
    fn wait_submission<'a>(
        &'a self,
        session_id: &'a SessionId,
        submission_id: &'a SubmissionId,
    ) -> BoxFuture<'a, Result<SubmissionReport, AgentError>>;
    /// 读取指定会话已发布代次的快照。
    fn status(&self, session_id: &SessionId) -> Result<AgentSnapshot, AgentError>;
    /// 列出全部公开会话的实例快照。
    fn list(&self) -> Result<Vec<AgentSnapshot>, AgentError>;
    /// 中断会话当前活动 Run；排队输入不受影响。
    fn abort<'a>(
        &'a self,
        session_id: &'a SessionId,
    ) -> BoxFuture<'a, Result<AbortReceipt, AgentError>>;
    /// 读取指定会话的活动任务。旧执行器不提供目标时，客户端应隐藏精确取消入口。
    fn active_run(&self, _session_id: &SessionId) -> Result<Option<RunId>, AgentError> {
        Ok(None)
    }
    /// 在同一临界区比较任务标识并请求中断。旧执行器必须拒绝，不能降级成会话级取消。
    fn abort_run<'a>(
        &'a self,
        _session_id: &'a SessionId,
        _expected: RunId,
    ) -> BoxFuture<'a, Result<AbortReceipt, AgentError>> {
        Box::pin(async { Err(AgentError::SessionUnavailable) })
    }
    /// 关闭实例并移出实例目录；不卸载、不删除会话。
    fn dispose<'a>(&'a self, session_id: &'a SessionId) -> BoxFuture<'a, Result<(), AgentError>>;
    /// 关闭全局受理门禁，并按模式收敛所有实例。
    fn shutdown<'a>(&'a self, mode: ShutdownMode) -> BoxFuture<'a, Result<(), AgentError>>;
    /// 读取全局受理门禁状态。
    fn lifecycle(&self) -> RuntimeLifecycle;
}

/// Agent Runtime 在 Cordis 服务目录中的句柄。
///
/// 消费方只依赖本契约，通过 `require::<AgentRuntimeService>()` 取得当前代次的
/// Runtime，不需要依赖实现插件。
pub struct AgentRuntimeService {
    pub api: Box<dyn AgentRuntimeApi>,
}

impl Service for AgentRuntimeService {
    const NAME: &'static str = "agent_runtime";
}
