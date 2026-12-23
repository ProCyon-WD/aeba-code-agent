use crate::context::context_prompt::{SystemPromptTransformDecision, TransformHookInput};
use cordis_rs::Event;

/// 每轮系统提示词组装末尾发布的 Cordis 事件，通过 `waterfall` 发布，供扩展插件改写系统提示词。
pub struct SystemPromptTransformEvent;

impl Event for SystemPromptTransformEvent {
    const NAME: &'static str = "experimental.chat.system.transform";
    type Args = TransformHookInput;
    type Output = SystemPromptTransformDecision;
}
