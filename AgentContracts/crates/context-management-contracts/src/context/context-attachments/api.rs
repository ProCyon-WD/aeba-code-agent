//! context-attachments 的业务接口：附件的收集、附件序列化服务的登记、附件到模型消息的转换与
//! 静态附件段的注册。这里只定义接口，实现由使用方提供。

use super::AttachmentSectionHandle;
use super::{AttachmentCollectPayload, AttachmentContext};
use crate::BoxFuture;
use crate::SessionId;
use crate::session::{AttachmentMessage, SessionError};
use core_contracts::structured_model::AdapterMessage;
use std::sync::Arc;

/// 静态附件段的生成函数：按当前的 [`AttachmentContext`] 给出这一段的附件消息。
pub type StaticAttachmentProvider =
    dyn Fn(&AttachmentContext) -> Result<Vec<AttachmentMessage>, SessionError> + Send + Sync;

/// 把一条附件消息转换成发给模型的消息，由附件的提供方实现并按提供方类型登记。
///
/// 组装请求时由 [`ContextAttachmentsApi::serialize_attachment`] 按提供方类型调用；缓存不在这里做。
pub trait AttachmentSerializeService: Send + Sync {
    /// 把一条附件消息转换成给模型的消息。
    /// # 参数
    /// - `attachment`：待转换的附件消息，`subtype` 是提供方类型，`content` 是提供方给出的元数据。
    /// # 返回值
    /// `Ok`：给模型的消息；`Err`：这条附件转换不了，不发给模型。
    fn serialize_attachment(
        &self,
        attachment: &AttachmentMessage,
    ) -> Result<AdapterMessage, SessionError>;
}

/// context-attachments 的业务接口，提供附件的收集、附件序列化服务的登记、附件到模型消息的转换与
/// 静态附件段的注册。实现方由使用方提供。
pub trait ContextAttachmentsApi: Send + Sync {
    /// 按 `phase` 分发一次附件收集 waterfall，返回累加后的附件列表。
    ///
    /// 本调用只做分发和注入决策，不写会话：收集到的附件由调用方写入会话。
    /// # 参数
    /// - `payload`：本次收集的会话、来源、模型、消息、取消信号、时机与累加器。
    /// # 返回值
    /// `Ok`：订阅方按顺序累加并经过注入决策后的附件消息；`Err`：这次收集没能完成。
    fn collect_attachments<'a>(
        &'a self,
        payload: AttachmentCollectPayload,
    ) -> BoxFuture<'a, Result<Vec<AttachmentMessage>, SessionError>>;

    /// 组装会话级的静态附件段，供请求组装时前置到本次请求消息列表。
    ///
    /// 静态段是**请求级**内容，不写入会话/transcript：每次 `request_context` 调用都按当前
    /// `AttachmentContext` 重新求值，因此恢复会话时不会在历史里插入静态消息，也不会重复落盘。
    /// # 参数
    /// - `context`：本次请求的会话、收集类型、消息列表、上下文窗口与目标模型。
    /// # 返回值
    /// `Ok`：按注册顺序展开的静态附件消息，超过静态段预算时按注册顺序从尾部截断；
    /// `Err`：静态段没能组装完成。
    fn static_attachments(
        &self,
        context: &AttachmentContext,
    ) -> Result<Vec<AttachmentMessage>, SessionError>;

    /// 把一条附件消息转成给模型的消息：请求组装遇到附件消息时调用。
    ///
    /// 先按会话和消息查缓存；没有缓存时按提供方类型调用已登记的序列化服务
    /// （[`AttachmentSerializeService::serialize_attachment`]），并把结果缓存，不落盘。
    /// # 参数
    /// - `session_id`：附件消息所在的会话。
    /// - `attachment`：待转换的附件消息。
    /// # 返回值
    /// `Ok`：给模型的消息；`Err(SessionError::InvalidInput)`：该提供方类型没有登记序列化服务；
    /// 序列化服务转换失败时返回它给出的错误。返回 `Err` 的附件不发给模型。
    fn serialize_attachment(
        &self,
        session_id: &SessionId,
        attachment: &AttachmentMessage,
    ) -> Result<AdapterMessage, SessionError>;

    /// 按提供方类型注册附件的序列化服务；组装请求时附件按 `subtype` 分发到对应的服务。
    /// # 参数
    /// - `subtype`：提供方类型，作为分发键。
    /// - `service`：该提供方类型的序列化服务。
    /// # 返回值
    /// `Ok(())`：登记成功；`Err(SessionError::InvalidInput)`：该提供方类型已注册过序列化服务，不覆盖。
    fn register_attachment_serialize_service(
        &self,
        subtype: &str,
        service: Box<dyn AttachmentSerializeService>,
    ) -> Result<(), SessionError>;

    /// 注册静态附件段（始终固定在附件列表头部的段）：每次请求组装时优先求值，排在动态附件之前；静态段总 token 超过 `max(上下文窗口 × 20%, 50000)` 时按注册顺序从尾部截断。
    /// # 参数
    /// - `name`：静态段的唯一名称。
    /// - `get_attachment`：附件生成函数；每次收集时传入当前 `AttachmentContext`（含 `collect_type`、消息列表与上下文窗口），返回该段的附件消息。
    /// # 返回值
    /// `Ok`：用于注销的静态段句柄；`Err(SessionError::InvalidInput)`：`name` 为空或已被占用。
    fn register_static_section(
        &self,
        name: &str,
        get_attachment: Arc<StaticAttachmentProvider>,
    ) -> Result<AttachmentSectionHandle, SessionError>;

    /// 注销静态附件段。
    /// # 参数
    /// - `handle`：注册时返回的静态段句柄。
    /// # 返回值
    /// `Ok(())`：句柄已注销或本就不存在。
    fn unregister_static_section(
        &self,
        handle: AttachmentSectionHandle,
    ) -> Result<(), SessionError>;
}
