//! 本单元的 Cordis 服务槽：任务注册表端口在进程内的发布形态。
//!
//! 槽只持有端口，不实现注册表语义；生产方装配具体实现后按 [`TaskJobsService::NAME`]
//! 发布，消费方按端口调用。

use crate::TaskJobs;
use std::sync::Arc;

/// 注册表对外发布的 Cordis 服务槽。
#[derive(Clone)]
pub struct TaskJobsService(
    /// 底层任务注册表端口；消费方经 [`TaskJobsService::registry`] 借用，不依赖具体实现。
    pub Arc<dyn TaskJobs>,
);

impl TaskJobsService {
    /// 用已装配的注册表端口构造服务槽。
    pub fn new(registry: Arc<dyn TaskJobs>) -> Self {
        Self(registry)
    }

    /// 取出底层注册表端口；消费方按端口调用，不依赖具体实现。
    pub fn registry(&self) -> &Arc<dyn TaskJobs> {
        &self.0
    }
}

impl cordis_rs::Service for TaskJobsService {
    const NAME: &'static str = "codeagent.execution.task-jobs";
}
