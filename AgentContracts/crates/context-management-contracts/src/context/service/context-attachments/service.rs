//! context-attachments 的 Cordis 服务声明。

use crate::context::context_attachments::ContextAttachmentsApi;
use cordis_rs::Service;

pub struct ContextAttachmentsService {
    pub api: Box<dyn ContextAttachmentsApi>,
}

impl Service for ContextAttachmentsService {
    const NAME: &'static str = "codeagent.context.attachments";
}
