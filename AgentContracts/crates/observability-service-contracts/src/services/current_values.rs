//! ITF-I16 当前值登记的服务槽；登记语义由实现承担。
use crate::current_values::{
    CurrentValueCallback, CurrentValueStats, CurrentValues, Registration, RegistrationError,
};
use crate::registry::{AttributeId, MetricId};
use cordis_rs::Context;
use std::sync::Arc;

/// 把当前值回调登记给可观测服务的槽位。
pub struct CurrentValueRegistrationService(Arc<dyn CurrentValues>);

impl CurrentValueRegistrationService {
    /// 以给定实现构造服务槽。
    pub fn new(backend: impl CurrentValues) -> Self {
        Self(Arc::new(backend))
    }
    /// 登记 Observable Gauge 的回调。
    pub fn register_gauge(
        &self,
        caller: &Context,
        metric: MetricId,
        dimensions: &[AttributeId],
        callback: CurrentValueCallback,
    ) -> Result<Registration, RegistrationError> {
        self.0.register_gauge(caller, metric, dimensions, callback)
    }
    /// 登记 Observable UpDownCounter 的回调。
    pub fn register_up_down_counter(
        &self,
        caller: &Context,
        metric: MetricId,
        dimensions: &[AttributeId],
        callback: CurrentValueCallback,
    ) -> Result<Registration, RegistrationError> {
        self.0
            .register_up_down_counter(caller, metric, dimensions, callback)
    }
    /// 读取统计。
    pub fn stats(&self) -> CurrentValueStats {
        self.0.stats()
    }
}

impl cordis_rs::Service for CurrentValueRegistrationService {
    const NAME: &'static str = "codeagent.observability.currentvalues";
}
