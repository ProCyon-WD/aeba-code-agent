//! context-prompt 的事件契约。

use crate::SessionId;

/// 每轮系统提示词组装末尾经查询语义发布 `experimental.chat.system.transform`，供扩展插件改写。
///
/// 订阅方返回 `SystemPromptTransformDecision` 时以其 `system_prompt` 为最终提示词；无订阅方返回
/// 则保持原提示词；分发异常由调用方 fail-open 保留原提示词。`section_names` 为动态段的真实
/// 名称（按输出顺序，模板段不在其中），保护段按尾部对齐据此恢复原内容。
#[derive(Clone, Debug)]
pub struct TransformHookInput {
    pub session_id: SessionId,
    pub system_prompt: Vec<String>,
    pub section_names: Vec<String>,
}

/// `experimental.chat.system.transform` 的返回值，包含改写后的系统提示词。
#[derive(Clone, Debug)]
pub struct SystemPromptTransformDecision {
    /// session_guidance、summarize_tool_results 与 frc 段保留原内容。
    pub system_prompt: Vec<String>,
}
