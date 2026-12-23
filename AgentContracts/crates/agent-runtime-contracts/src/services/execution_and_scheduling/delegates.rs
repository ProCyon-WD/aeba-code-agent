//! 三个执行阶段的接口，适配器由装配方提供。

use crate::execution_and_scheduling::{
    ContextAssemblyError, ContextAssemblyInput, ContextAssemblyOutput, ModelRequestFailure,
    ModelRequestInput, ModelRequestOutput, ToolExecutionError, ToolExecutionInput,
    ToolExecutionOutput,
};
use core_contracts::CancellationToken;

/// 负责从当前输入及历史构造模型消息。
pub trait ContextAssemblyDelegate: Send + Sync {
    /// 装配期间监听当前 Run 的取消信号。
    fn execute_context_assembly(
        &self,
        input: ContextAssemblyInput,
        cancellation: CancellationToken,
    ) -> impl std::future::Future<Output = Result<ContextAssemblyOutput, ContextAssemblyError>> + Send;
}
/// 向选定模型提交消息，并区分提交前与提交后的失败。
pub trait ModelRequestDelegate: Send + Sync {
    /// 执行一次模型交互，返回可交付文本、工具请求及用量。
    fn execute_model_request(
        &self,
        input: ModelRequestInput,
        cancellation: CancellationToken,
    ) -> impl std::future::Future<Output = Result<ModelRequestOutput, ModelRequestFailure>> + Send;
}
/// 处理有序工具批次，对外保留输入与结果的槽位对应关系。
pub trait ToolExecutionDelegate: Send + Sync {
    /// 执行或跳过各项调用，取消时结束正在等待的操作。
    fn execute_tool_execution(
        &self,
        input: ToolExecutionInput,
        cancellation: CancellationToken,
    ) -> impl std::future::Future<Output = Result<ToolExecutionOutput, ToolExecutionError>> + Send;
}
