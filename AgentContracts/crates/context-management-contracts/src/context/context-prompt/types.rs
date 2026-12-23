//! context-prompt 的数据结构与错误类型。

use core_contracts::ModelRef;
use core_contracts::SessionId;
use std::sync::Arc;

use crate::BoxFuture;

/// 组装尾部按名字恢复、不受改写 hook 影响的保护段。
pub const PROTECTED_SECTION_NAMES: [&str; 3] =
    ["session_guidance", "summarize_tool_results", "frc"];

/// 用于从提示词服务注销系统提示词段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptSectionHandle {
    pub id: u64,
}

/// 系统提示组装选项：只标识"为哪个会话、哪个模型组装"。
///
/// 提示词内容不在这里传：工具清单、附加工作目录、MCP 连接指令等由各自业务域注册的段落
/// 自行取数并渲染（`register_section`），组装器只按优先级汇总段落文本。
#[derive(Clone, Debug)]
pub struct PromptOpts {
    /// 被组装的会话。
    pub session_id: SessionId,
    /// 本次请求使用的模型。
    pub model: ModelRef,
}

#[derive(Clone)]
pub struct PromptSection {
    /// 段落名，保护段按 [`PROTECTED_SECTION_NAMES`] 对齐。
    pub name: String,
    pub priority: u32,
    /// `true` 表示易失段：每轮重算，不命中分段缓存。
    pub cache_break: bool,
    /// 段求值函数：按组装选项产出段落文本。
    ///
    /// 异步求值：段落通常要按会话取数（工具清单、附加目录、记忆检索、MCP 连接摘要），
    /// 这些取数入口都是异步的；同步求值会迫使段落绕过正式接口或另建缓存。
    pub get_prompt: PromptSectionFn,
}

/// 段求值函数类型：借入组装选项，产出该段文本。
pub type PromptSectionFn =
    Arc<dyn for<'a> Fn(&'a PromptOpts) -> BoxFuture<'a, String> + Send + Sync>;

impl PromptSection {
    /// 用异步求值函数构造段落。
    pub fn from_fn(
        name: impl Into<String>,
        priority: u32,
        cache_break: bool,
        render: impl for<'a> Fn(&'a PromptOpts) -> BoxFuture<'a, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            priority,
            cache_break,
            get_prompt: Arc::new(render),
        }
    }

    /// 用与组装选项无关的固定正文构造段落。
    pub fn constant(
        name: impl Into<String>,
        priority: u32,
        cache_break: bool,
        text: impl Into<String>,
    ) -> Self {
        let text = text.into();
        Self::from_fn(name, priority, cache_break, move |_opts| {
            let text = text.clone();
            Box::pin(async move { text })
        })
    }
}

/// 接收完整的段落数组和组装选项，返回最终段落数组。
pub type PostSystemPromptTransform = dyn Fn(Vec<String>, &PromptOpts) -> Vec<String> + Send + Sync;

#[derive(Clone)]
pub struct PostSystemPromptHook {
    pub hook: Arc<PostSystemPromptTransform>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookHandle {
    pub id: u64,
}

#[derive(Clone, Debug)]
pub enum PromptError {
    AlreadyRegistered,
    BuildFailed(String),
}
