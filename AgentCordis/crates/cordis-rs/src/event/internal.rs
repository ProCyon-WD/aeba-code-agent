//! Typed lifecycle notifications, dispatched after the state is committed.

use crate::{Context, Event, FiberHandle, FiberSnapshot, FiberState, Service, ServiceRealm};
use std::sync::Arc;

/// A committed publication change. The value is a data snapshot, not a service
/// invocation lease; use service_ref for calls that need provider resources.
#[derive(Clone)]
pub struct ServiceChange {
    /// 发生变化的服务名。
    pub name: &'static str,
    /// None denotes the runtime's default position for this service type.
    pub realm: Option<ServiceRealm>,
    /// 提供该服务的插件。
    pub provider: Option<crate::FiberId>,
    /// 服务位置对当前视图是否可见。
    pub visible: bool,
    /// 服务是否可供调用。
    pub available: bool,
    pub(crate) declaration: crate::service::Declaration,
    pub(crate) key: crate::service::ServiceKey,
    pub(crate) value: Option<crate::service::ServiceValue>,
}

impl ServiceChange {
    /// 变化对应的服务对象。
    pub fn value<S: Service>(&self) -> Option<Arc<S>> {
        self.value.as_ref()?.clone().downcast().ok()
    }
}

/// Realm-filtered native counterpart of Events.'internal/service'.
pub struct InternalService;
impl Event for InternalService {
    const NAME: &'static str = "internal/service";
    type Args = ServiceChange;
    type Output = ();
}

impl Context {
    pub(crate) fn notify_internal<E: Event>(
        &self,
        args: E::Args,
        select: impl FnOnce(
            super::EventDispatch<E>,
        ) -> Result<super::EventDispatch<E>, super::SelectionError>,
        failure: &'static str,
    ) {
        if let Ok(dispatch) = self.select::<E>(crate::EventRouting::Broadcast)
            && let Ok(dispatch) = select(dispatch)
        {
            // 只在失败时取日志对象，正常的通知不经过服务目录。
            let context = self.clone();
            let _ = dispatch
                .emit_now_contained(args, move |_| context.named_logger(E::NAME).error(failure));
        }
    }
    pub(crate) fn notify_service(&self, change: ServiceChange) {
        #[cfg(feature = "loader")]
        {
            let notifications = self
                .inner
                .catalog()
                .services
                .change_notifications([change.key]);
            notifications.notify();
        }
        let key = change.key;
        let declaration = change.declaration;
        self.notify_internal::<InternalService>(
            change,
            move |dispatch| {
                dispatch.filter(move |info| {
                    info.context()
                        .is_some_and(|context| context.service_view.position(declaration) == key)
                })
            },
            "service listener failed",
        );
    }
}

/// A committed state transition. `current` preserves the notified revision even
/// when an asynchronous listener resumes after the fiber has moved on.
#[derive(Clone, Debug)]
pub struct StatusChange {
    /// 状态变化的插件实例。
    pub fiber: FiberHandle,
    /// 变化前的插件状态。
    pub previous: FiberState,
    /// 变化后的插件状态。
    pub current: FiberSnapshot,
}

/// The native counterpart of Cordis `Events.'internal/status'`.
/// Only state changes emit this event; configuration-only revisions do not.
pub struct InternalStatus;

impl Event for InternalStatus {
    const NAME: &'static str = "internal/status";
    type Args = StatusChange;
    type Output = ();
}

/// 插件在运行时注册表中的变化。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PluginChangeKind {
    /// 插件加入注册表。
    Added,
    /// 插件开始停止。
    Stopping,
    /// 插件已从注册表移除。
    Removed,
}

/// 插件注册表发出的单次变化通知。
#[derive(Clone, Debug)]
pub struct PluginChange {
    /// 受到影响的插件实例。
    pub fiber: FiberHandle,
    /// 注册关系的变化类型。
    pub kind: PluginChangeKind,
}

/// Registry membership and accepted stop notifications. A plugin's own startup
/// cancellation uses PluginRunContext::cancellation, which works before commit.
pub struct InternalPlugin;
impl Event for InternalPlugin {
    const NAME: &'static str = "internal/plugin";
    type Args = PluginChange;
    type Output = ();
}
