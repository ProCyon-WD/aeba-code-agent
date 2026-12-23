//! 附件收集相关事件：收集 waterfall 本身与执行侧发起的收集触发。
//!
//! `AttachmentCollectTrigger` 由执行侧在生命周期节点上发出（用户输入提交 / 轮次开始 / 轮次结束），
//! 上下文侧收到后自行准备消息与累加器，再派发 [`AttachmentCollectEvent`] 完成收集。
//! 旧的 `AttachmentsCollectEvent` 暂时保留并标记 `deprecated`，只为让尚未迁移的订阅方继续编译。

use crate::context::context_attachments::{
    AttachmentCollectPayload, AttachmentCollectRequest, AttachmentsCollectPayload,
};
use crate::session::AttachmentMessage;
use cordis_rs::Event;

/// 附件收集事件 `context/attachments/collect`：一个事件的累加式 waterfall。
///
/// 订阅方以 Mapper 形式接收 [`AttachmentCollectPayload`]，把自己的附件追加到
/// `payload.attachments` 后返回；终端返回最终累加列表。时机由 `payload.phase` 区分。
pub struct AttachmentCollectEvent;

impl Event for AttachmentCollectEvent {
    const NAME: &'static str = "context/attachments/collect";
    type Args = AttachmentCollectPayload;
    type Output = Vec<AttachmentMessage>;
}

/// 附件收集触发事件 `context/attachments/trigger`：执行侧在生命周期节点上发出的通知。
///
/// 它只承载发起收集所需的最小信息，不承载消息与累加器；上下文侧收到后自行组装
/// [`AttachmentCollectPayload`] 并派发 [`AttachmentCollectEvent`]。
pub struct AttachmentCollectTriggerEvent;

impl Event for AttachmentCollectTriggerEvent {
    const NAME: &'static str = "context/attachments/trigger";
    type Args = AttachmentCollectRequest;
    type Output = ();
}

/// 附件收集事件 `context/attachments`：累加式 waterfall。
///
/// 订阅方以 Mapper 形式接收 [`AttachmentsCollectPayload`]，把自己的附件追加到
/// `payload.attachments` 后返回；终端返回最终累加列表。阶段由 `payload.scope` 区分。
#[deprecated(note = "改用 `AttachmentCollectEvent`：时机用 `phase`、来源用 `query_source`")]
pub struct AttachmentsCollectEvent;

#[allow(deprecated)]
impl Event for AttachmentsCollectEvent {
    const NAME: &'static str = "context/attachments";
    type Args = AttachmentsCollectPayload;
    type Output = Vec<AttachmentMessage>;
}
