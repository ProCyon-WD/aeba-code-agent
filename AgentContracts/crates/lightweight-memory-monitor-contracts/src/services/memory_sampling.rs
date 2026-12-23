//! `MemorySamplingService` 的服务槽与它转发的只读查询 trait；查询语义由实现承担。
use crate::{LifecycleSample, LifecycleTrigger, MemorySample, SampleRange};
use std::sync::Arc;

/// 只读查询内存样本：最新样本、一段时间内的样本和边界点样本。
/// 实现同步返回，只读内存，不加锁，不做 I/O；样本不存在时返回空。
pub trait MemorySampling: Send + Sync + 'static {
    /// 最新样本；样本还不存在时返回空。
    fn latest(&self) -> Option<MemorySample>;
    /// 采集时刻落在 `range` 内的样本，按采集顺序升序；样本不存在时返回空列表。
    fn recent(&self, range: SampleRange) -> Vec<MemorySample>;
    /// 指定触发点的边界点样本；该边界点还不存在时返回空。
    fn lifecycle(&self, trigger: LifecycleTrigger) -> Option<LifecycleSample>;
}

/// 只读查询内存样本的槽位。
pub struct MemorySamplingService(Arc<dyn MemorySampling>);

impl MemorySamplingService {
    /// 以给定实现构造服务槽。
    pub fn new(backend: impl MemorySampling) -> Self {
        Self(Arc::new(backend))
    }
    /// 最新样本；样本还不存在时返回空。
    pub fn latest(&self) -> Option<MemorySample> {
        self.0.latest()
    }
    /// 采集时刻落在 `range` 内的样本，按采集顺序升序。
    pub fn recent(&self, range: SampleRange) -> Vec<MemorySample> {
        self.0.recent(range)
    }
    /// 指定触发点的边界点样本；该边界点还不存在时返回空。
    pub fn lifecycle(&self, trigger: LifecycleTrigger) -> Option<LifecycleSample> {
        self.0.lifecycle(trigger)
    }
}

impl cordis_rs::Service for MemorySamplingService {
    const NAME: &'static str = "codeagent.observability.lightweightmemory";
}
