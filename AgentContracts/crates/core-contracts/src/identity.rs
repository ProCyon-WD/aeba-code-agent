//! 代理实例的身份：它在代理继承结构中的位置，以及它在运行时里的定位。
//!
//! 这是跨插件可见的唯一身份事实：`CallContext`、`ToolCallOrigin` 与 Agent 生命周期事件都携带它，
//! 因此它只依赖本 crate 的标识类型，不依赖执行域、会话域或工具域的任何契约。
//!
//! 它**不**携带配置（模型、工具策略、系统提示），也**不**携带继承结构本身：根节点已经
//! 扁平化成 [`AgentIdentity::main_session_id`] 与 [`AgentIdentity::main_agent_id`]，读取方
//! 不需要再遍历任何树，也就不需要认识 Agent Runtime 的内部类型。
//!
//! 类型定义在这里（而不是 `agent-runtime-contracts`）的原因是 `core_contracts::CallContext`
//! 要携带它：身份属于"谁在调用"这一层事实，跨所有业务单元。执行契约按原路径转出，
//! 调用方的 `use` 不需要改动。

use crate::ids::{AgentId, AgentInstanceId, RuntimeId, SessionId};
use serde::{Deserialize, Serialize};

/// 一个代理实例的身份。
///
/// 字段分成两组，不能互换：
///
/// - **寻址**（`session_id`、`agent_id`）：这条实例自己的会话与代理标识。会话读写、实例注册表、
///   事件寻址必须用它，否则子代理的消息会写进别的会话。
/// - **归属**（`main_session_id`、`main_agent_id`、`parent_session_id`、`parent_agent_id`）：
///   它在继承结构里的位置。对外路由与跨插件归属用它，例如子代理的权限询问路由回主会话。
///
/// 根代理满足 `main_session_id == session_id`、`main_agent_id == agent_id`，两个 `parent_*` 为
/// `None`。构造方是 Agent Runtime：身份在一次实例代次内不变，由受理时的会话位置冻结。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentIdentity {
    /// 运行时标识；同一插件代次内唯一。
    pub runtime_id: RuntimeId,
    /// 实例标识；同一会话重建实例时变化。
    pub agent_instance_id: AgentInstanceId,
    /// 本代理实例的代理标识。
    #[serde(default)]
    pub agent_id: AgentId,
    /// 代理显示名。
    #[serde(default)]
    pub agent_name: String,
    /// 代理类型标签；空串表示未声明。
    #[serde(default)]
    pub agent_type: String,
    /// 实例来源标签（例如 `subagent`、`team`、`compact`）；`None` 表示未声明。
    #[serde(default)]
    pub source: Option<String>,
    /// 本代理实例自己的会话标识。会话读写、实例注册表与事件寻址用它。
    ///
    /// 沿用本字段原有的语义：它一直是"实例所在会话"，没有改成根会话。根会话见
    /// [`Self::main_session_id`]。
    pub session_id: SessionId,
    /// 主会话标识：代理继承树根节点所属的会话。对外路由与跨插件归属用它。
    ///
    /// 未声明时与 [`Self::session_id`] 相同，表示该实例自己就是根。
    #[serde(default)]
    pub main_session_id: SessionId,
    /// 父代理实例的会话标识；根代理为 `None`。
    #[serde(default)]
    pub parent_session_id: Option<SessionId>,
    /// 代理继承树根节点的代理标识。
    ///
    /// 未声明时与 [`Self::agent_id`] 相同，表示该实例自己就是根。
    #[serde(default)]
    pub main_agent_id: AgentId,
    /// 父代理标识；根代理为 `None`。
    #[serde(default)]
    pub parent_agent_id: Option<AgentId>,
}

impl AgentIdentity {
    /// 这个实例是不是某个代理的后代（主代理为 `false`）。
    ///
    /// 判定只看父代理标识：它是受理时冻结的事实，比"主会话与当前会话是否相等"更稳——后者在
    /// 根未知时会退化成相等。
    pub fn is_descendant(&self) -> bool {
        self.parent_agent_id.is_some()
    }
}
