use crate::context::{
    PostContextDecision, PostContextPayload, PreContextDecision, PreContextPayload,
};
use cordis_rs::Event;

/// 组装请求前发布的 Cordis 事件 `pre/context`，通过 `waterfall` 发布；订阅方的决策为 `Output`。
pub struct ContextPreContextEvent;

impl Event for ContextPreContextEvent {
    const NAME: &'static str = "pre/context";
    type Args = PreContextPayload;
    type Output = PreContextDecision;
}

/// 请求组装完成后发布的 Cordis 事件 `post/context`，通过 `waterfall` 发布；此阶段接受 Final，订阅方的决策为 `Output`。
pub struct ContextPostContextEvent;

impl Event for ContextPostContextEvent {
    const NAME: &'static str = "post/context";
    type Args = PostContextPayload;
    type Output = PostContextDecision;
}
