//! context-token-meter 的Cordis 服务句柄。

use crate::context::context_token_meter::ContextTokenMeterApi;
use cordis_rs::Service;

pub struct ContextTokenMeterService {
    pub api: Box<dyn ContextTokenMeterApi>,
}

impl Service for ContextTokenMeterService {
    const NAME: &'static str = "codeagent.context.token-meter";
}
