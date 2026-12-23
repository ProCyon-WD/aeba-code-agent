//! 可由 AgentLoop 和其他可信插件注入的模型推理服务槽。

use crate::inference::{CoreError, LlmRuntimeApi};
use cordis_rs::Service;
use core_contracts::{CallContext, ModelRouteScope};

/// 宿主按调用上下文和模型可见范围提供推理 API。
pub trait LlmRuntimeBinder: Send + Sync + 'static {
    fn bind<'a>(
        &'a self,
        context: CallContext,
        routes: Option<&'a ModelRouteScope>,
    ) -> Result<Box<dyn LlmRuntimeApi + 'a>, CoreError>;
}

/// Cordis 注册的模型推理入口。
pub struct LlmRuntimeService(Box<dyn LlmRuntimeBinder>);

impl LlmRuntimeService {
    pub fn new(binder: impl LlmRuntimeBinder) -> Self {
        Self(Box::new(binder))
    }

    /// 通过宿主绑定授权后的调用上下文，获得用于准备推理调用的 API。
    pub fn bind<'a>(
        &'a self,
        context: CallContext,
        routes: Option<&'a ModelRouteScope>,
    ) -> Result<Box<dyn LlmRuntimeApi + 'a>, CoreError> {
        self.0.bind(context, routes)
    }
}

impl Service for LlmRuntimeService {
    const NAME: &'static str = "codeagent.model.inference";
}
