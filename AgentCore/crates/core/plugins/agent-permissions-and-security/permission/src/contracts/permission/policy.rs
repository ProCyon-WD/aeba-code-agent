use super::*;
use std::sync::Arc;

/// Generic policy identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyDescriptor {
    /// Unique business identifier.
    pub policy_id: String,
}

/// 可选判断策略的统一接口；规则模块通过实现它接入权限编排。
pub trait PermissionPolicy: Send + Sync {
    /// Business descriptor.
    fn descriptor(&self) -> PolicyDescriptor;
    /// 使用这个会话当前的数据判断本次请求；同一次权限判断里可能被调用多次。
    fn evaluate<'a>(&'a self, eval: &'a Evaluation) -> PermissionFuture<'a, VoteWithReason>;

    /// 仅原生规则引擎在所有规则均未命中时返回 None。已有策略的每个结果（包括 Ask）
    /// 都是显式结果，不根据诊断文本或票值推断是否命中。
    fn evaluate_match<'a>(
        &'a self,
        eval: &'a Evaluation,
    ) -> PermissionFuture<'a, Option<VoteWithReason>> {
        Box::pin(async move { self.evaluate(eval).await.map(Some) })
    }
}

/// Query currently available generic contributions.
pub trait GetPermissionCheckRules: Send + Sync {
    /// Current callable policies.
    fn get_permission_check_rules(&self) -> PermissionFuture<'_, Vec<Arc<dyn PermissionPolicy>>>;
}
