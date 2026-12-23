//! 单个代次内按登记顺序执行的更新控制。

use super::{FiberId, LifecycleError, in_fiber};
use crate::{panic_boundary, plugin::BoxError};
use futures_util::{FutureExt, future::BoxFuture};
use std::{
    collections::BTreeMap,
    panic::AssertUnwindSafe,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// 提交更新前供插件比较的新旧配置。
#[derive(Debug, Clone)]
pub struct UpdatePreview {
    /// 接收更新的实例。
    pub fiber_id: FiberId,
    /// 更新前的配置修订号。
    pub config_revision: u64,
    /// 拟提交的修订号。
    pub candidate_config_revision: u64,
    pub(crate) previous_input: Arc<dyn std::any::Any + Send + Sync>,
    pub(crate) candidate_input: Arc<dyn std::any::Any + Send + Sync>,
    pub(crate) plugin_type: std::any::TypeId,
}

impl UpdatePreview {
    /// 当前正在使用的配置。
    pub fn previous<P: crate::Plugin>(&self) -> Option<Arc<P::Input>> {
        if self.plugin_type != std::any::TypeId::of::<P>() {
            return None;
        }
        self.previous_input.clone().downcast().ok()
    }
    /// 尚未提交的候选配置。
    pub fn candidate<P: crate::Plugin>(&self) -> Option<Arc<P::Input>> {
        if self.plugin_type != std::any::TypeId::of::<P>() {
            return None;
        }
        self.candidate_input.clone().downcast().ok()
    }
}

/// 插件同意更新后对当前运行代次的处理方式。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpdateDecision {
    /// 重启插件并使用新配置。
    Restart,
    /// 保留当前代次并更新配置。
    Keep,
}

/// 无法读取插件配置的原因。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ConfigReadError {
    /// 目标运行代次已失效。
    #[error("configuration context is inactive")]
    Inactive,
    /// 请求的插件类型与存储的配置不匹配。
    #[error("configuration belongs to another plugin type")]
    WrongPlugin,
}

/// 同一修订下成对读取的配置值和版本。
pub struct ConfigSnapshot<T> {
    /// 读取时配置的修订号。
    pub revision: u64,
    /// 该修订对应的共享输入。
    pub input: Arc<T>,
}

/// Stable typed reference to committed prepared input, without retaining its Fiber.
pub struct ConfigRef<P: crate::Plugin> {
    fiber: std::sync::Weak<super::Fiber>,
    generation: std::sync::Weak<crate::effect::Generation>,
    marker: std::marker::PhantomData<fn() -> P>,
}
impl<P: crate::Plugin> Clone for ConfigRef<P> {
    fn clone(&self) -> Self {
        Self {
            fiber: self.fiber.clone(),
            generation: self.generation.clone(),
            marker: std::marker::PhantomData,
        }
    }
}
impl<P: crate::Plugin> ConfigRef<P> {
    pub(crate) fn new(
        fiber: &Arc<super::Fiber>,
        generation: &Arc<crate::effect::Generation>,
    ) -> Self {
        Self {
            fiber: Arc::downgrade(fiber),
            generation: Arc::downgrade(generation),
            marker: std::marker::PhantomData,
        }
    }
    /// 原子读取配置和对应修订，代次失效时返回错误。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn snapshot(&self) -> Result<ConfigSnapshot<P::Input>, ConfigReadError> {
        let generation = self.generation.upgrade().ok_or(ConfigReadError::Inactive)?;
        let fiber = self.fiber.upgrade().ok_or(ConfigReadError::Inactive)?;
        let control = fiber.control.lock().unwrap();
        if generation.is_closed()
            || !control
                .generation
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, &generation))
        {
            return Err(ConfigReadError::Inactive);
        }
        let payload = control.payload.as_ref().ok_or(ConfigReadError::Inactive)?;
        if !payload.is::<P>() {
            return Err(ConfigReadError::WrongPlugin);
        }
        let input = payload
            .input::<P::Input>()
            .ok_or(ConfigReadError::WrongPlugin)?;
        Ok(ConfigSnapshot {
            revision: control.config_revision,
            input,
        })
    }
}

pub(crate) type UpdateControl =
    dyn Fn(UpdatePreview) -> BoxFuture<'static, Result<UpdateDecision, BoxError>> + Send + Sync;

#[derive(Default)]
pub(crate) struct UpdateControls {
    next: AtomicU64,
    callbacks: Mutex<BTreeMap<u64, Arc<UpdateControl>>>,
}

impl UpdateControls {
    pub(crate) fn insert(&self, callback: Arc<UpdateControl>) -> u64 {
        let mut callbacks = self.callbacks.lock().unwrap();
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        callbacks.insert(id, callback);
        id
    }

    pub(crate) fn remove(&self, id: u64) -> Option<Arc<UpdateControl>> {
        self.callbacks.lock().unwrap().remove(&id)
    }

    pub(super) async fn review(
        &self,
        preview: UpdatePreview,
    ) -> Result<UpdateDecision, LifecycleError> {
        let callbacks: Vec<_> = self.callbacks.lock().unwrap().values().cloned().collect();
        let mut decision = UpdateDecision::Restart;
        // 控制回调在锁外运行，并继承当前 Fiber 的等待限制。
        for callback in callbacks {
            let result = in_fiber(
                preview.fiber_id,
                AssertUnwindSafe(async { callback(preview.clone()).await }).catch_unwind(),
            )
            .await
            .map_err(|payload| {
                panic_boundary::discard(payload);
                LifecycleError::UpdatePanicked
            })?;
            if result.map_err(LifecycleError::UpdateDenied)? == UpdateDecision::Keep {
                decision = UpdateDecision::Keep;
            }
        }
        Ok(decision)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/lifecycle/controls.rs"]
mod tests;
