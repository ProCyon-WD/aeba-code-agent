//! 原生规则未命中后的可选判断。服务只收到调用关联信息、注册声明的目标和写入标记，
//! 不接收原始参数对象、文件内容、执行凭据或审批控制权。
use crate::BoxFuture;
use cordis_plugin_sdk::Service;
use std::{path::PathBuf, sync::Arc};

/// 当前交互式主代理的写操作。字段由工具运行时和权限引擎提供。
/// 路径可能包含符号链接或尚不存在的部分，服务需要按自己的边界校验实际目标。
#[derive(Clone, Eq, PartialEq)]
pub struct RuleFallbackRequest {
    pub subject_id: String,
    pub workspace_id: Option<String>,
    pub session_id: String,
    pub agent_id: String,
    pub run_id: Option<String>,
    pub turn_id: String,
    pub call_id: String,
    pub mode_id: String,
    pub tool_name: String,
    pub tool_source: String,
    pub target_path: PathBuf,
    pub working_directory: PathBuf,
    pub is_read_only: bool,
    /// 改写后的有效 overwrite 参数。仅供区分写入意图，不代表对文件现状的验证。
    pub overwrite: Option<bool>,
    /// 批准后只做复核。不可再次登记待学习操作或重复记账。
    pub is_recheck: bool,
}

/// 只允许补充未命中的规则票。权限模式、路径检查和其他执行前约束仍然生效。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuleFallbackDecision {
    /// 此次调用视为命中允许规则，不写入任何规则存储。
    Allow,
    /// 沿用原来的未命中流程。
    Abstain,
}

/// 服务不可用或无法完成判断。不得隐含许可。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("permission rule fallback unavailable")]
pub struct RuleFallbackError;

/// 可选的未命中判断端口。审批后可能再次判断同一调用，调用方也可能取消等待。
pub trait PermissionRuleFallback: Send + Sync {
    /// 原生规则已要求询问。仅登记拒绝关联，不允许查授权、补票或学习批准。
    /// 实现必须立即返回，不得在回调中访问文件系统或数据库。
    fn observe_rejection(&self, _request: &RuleFallbackRequest) {}

    fn evaluate<'a>(
        &'a self,
        request: &'a RuleFallbackRequest,
    ) -> BoxFuture<'a, Result<RuleFallbackDecision, RuleFallbackError>>;
}

/// 扩展插件发布此服务，权限插件在每次判断时按需取得当前版本。
#[derive(Clone)]
pub struct PermissionRuleFallbackService(Arc<dyn PermissionRuleFallback>);

impl PermissionRuleFallbackService {
    pub fn new(backend: Arc<dyn PermissionRuleFallback>) -> Self {
        Self(backend)
    }
}

impl Service for PermissionRuleFallbackService {
    const NAME: &'static str = "codeagent.permission.rule_fallback";
}

impl PermissionRuleFallback for PermissionRuleFallbackService {
    fn observe_rejection(&self, request: &RuleFallbackRequest) {
        self.0.observe_rejection(request);
    }

    fn evaluate<'a>(
        &'a self,
        request: &'a RuleFallbackRequest,
    ) -> BoxFuture<'a, Result<RuleFallbackDecision, RuleFallbackError>> {
        self.0.evaluate(request)
    }
}
