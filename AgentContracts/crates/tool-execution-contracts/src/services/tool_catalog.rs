//! 工具清单的消费方端口：按会话读取当前可见的模型侧工具 schema。
//!
//! 可见性由供给方按会话解析；端口只暴露模型侧 schema，不含执行控制、注册句柄或调用入口。

use agent_runtime_contracts::execution_and_scheduling::runtime::AgentIdentity;
use cordis_rs::Service;
use core_contracts::structured_model::ToolSchema;
use core_contracts::{ModelRef, SessionId};
use futures_core::future::BoxFuture;

/// 按会话读取可见工具清单的域端口。
///
/// 可见性分两层：会话级（哪些工具已注册并对该会话可见）由供给方按 `session_id`
/// 解析；代理实例级的 allow/deny 由供给方按 `agent` 解析，`None` 表示按会话级
/// 可见性返回，不施加实例策略。
pub trait ToolCatalogApi: Send + Sync {
    /// 返回该会话当前可见的工具 schema，顺序由供给方稳定约定。
    ///
    /// `model` 是本次清单所属请求使用的模型；清单可以依赖它，例如模型上下文窗口。
    /// `agent` 定位本次清单所属的代理实例；给出时清单按该实例的工具策略过滤。
    /// 统计、状态栏等不针对某个实例的读取传 `None`。
    /// 异步返回清单，派发定义变换事件时需要等待监听器。
    fn list_tools<'a>(
        &'a self,
        session_id: &'a SessionId,
        agent: Option<&'a AgentIdentity>,
        model: &'a ModelRef,
    ) -> BoxFuture<'a, Result<Vec<ToolSchema>, ToolCatalogError>>;
}

/// 工具清单读取失败的原因。
#[derive(Clone, Debug)]
pub enum ToolCatalogError {
    /// 会话不存在或已关闭。
    SessionNotFound,
    /// 工具运行时暂不可用。
    Unavailable(String),
}

/// `codeagent.tool.catalog` 的 Service 槽。
pub struct ToolCatalogService {
    pub api: Box<dyn ToolCatalogApi>,
}

impl Service for ToolCatalogService {
    const NAME: &'static str = "codeagent.tool.catalog";
}
