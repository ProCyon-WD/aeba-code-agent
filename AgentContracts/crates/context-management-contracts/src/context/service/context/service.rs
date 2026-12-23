//! context 的Cordis 服务句柄。

use crate::context::ContextApi;
use cordis_rs::Service;

pub struct ContextService {
    pub api: Box<dyn ContextApi>,
}

impl Service for ContextService {
    const NAME: &'static str = "codeagent.context";
}
