use crate::context::context_token_meter::{
    PostUsageDecision, PostUsagePayload, PreUsageDecision, PreUsagePayload,
};
use cordis_rs::Event;

/// token 估算链开始前发布的 Cordis 事件 `pre/context-usage`，通过 `waterfall` 发布；Abort 返回零 token，Final 采用订阅方的计量结果。
pub struct ContextPreUsageEvent;

impl Event for ContextPreUsageEvent {
    const NAME: &'static str = "pre/context-usage";
    type Args = PreUsagePayload;
    type Output = PreUsageDecision;
}

/// token 估算链完成后发布的 Cordis 事件 `post/context-usage`，通过 `waterfall` 发布；此阶段接受 Final，用订阅方的计量结果覆盖估算结果。
pub struct ContextPostUsageEvent;

impl Event for ContextPostUsageEvent {
    const NAME: &'static str = "post/context-usage";
    type Args = PostUsagePayload;
    type Output = PostUsageDecision;
}
