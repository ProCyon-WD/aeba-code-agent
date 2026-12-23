//! context-prompt 的Cordis 服务句柄。

use crate::context::context_prompt::ContextPromptApi;
use cordis_rs::Service;

pub struct ContextPromptService {
    pub api: Box<dyn ContextPromptApi>,
}

impl Service for ContextPromptService {
    const NAME: &'static str = "codeagent.context.prompt";
}
