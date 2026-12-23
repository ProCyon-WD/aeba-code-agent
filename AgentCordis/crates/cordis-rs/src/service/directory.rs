//! Read-only directory data, separate from dependency bindings and call leases.
use super::{Declaration, ServiceKey, ServiceValue};
use crate::{Context, FiberHandle, FiberId, Service, ServiceRealm, ServiceVisibility};
use std::sync::Arc;

/// 服务目录中成员的实现形式。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ServiceKind {
    /// 直接发布的服务实例。
    Service,
    /// 按访问请求求值的成员。
    Accessor,
}

/// An owned data snapshot. Holding it never pins provider resources for calls.
#[derive(Clone)]
pub struct ServiceInfo {
    /// 目录中登记的服务名。
    pub name: &'static str,
    /// 注册服务的 Rust 类型名。
    pub rust_type: &'static str,
    /// 该位置的服务实现形式。
    pub kind: ServiceKind,
    /// 服务所在的可见范围。
    pub realm: Option<ServiceRealm>,
    /// 发布该服务的插件实例。
    pub provider: Option<FiberId>,
    /// 检查当前位置是否已经发布对象。
    pub published: bool,
    /// 检查调用方是否能取得该服务。
    pub available: bool,
    pub(super) declaration: Declaration,
    pub(super) key: ServiceKey,
    pub(super) value: Option<ServiceValue>,
    pub(super) runtime_id: u64,
}
impl ServiceInfo {
    /// A data value, not a service lease. No getter or availability check runs.
    pub fn value<S: Service>(&self) -> Option<Arc<S>> {
        self.value.as_ref()?.clone().downcast().ok()
    }
    /// 检查两条记录是否指向同一个服务位置。
    pub fn same_position(&self, context: &Context) -> bool {
        self.runtime_id == context.inner.id
            && context.service_view.position(self.declaration) == self.key
    }
    /// Resolve the original owner only in the originating runtime's registry.
    pub fn provider_fiber(&self, context: &Context) -> Option<FiberHandle> {
        if self.runtime_id != context.inner.id {
            return None;
        }
        context
            .inner
            .registry
            .get(self.provider?)
            .map(FiberHandle::from_fiber)
    }
}
impl Context {
    /// Inspect every service position, including other Realms. Inspection does
    /// not grant inject access; choose staged visibility explicitly.
    pub fn service_inventory(&self, visibility: ServiceVisibility) -> Vec<ServiceInfo> {
        self.inner
            .catalog()
            .services
            .inventory(visibility, self.inner.id)
    }
}
