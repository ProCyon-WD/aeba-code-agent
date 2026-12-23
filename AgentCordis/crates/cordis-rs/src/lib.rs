//! CodeAgent 进程内插件运行时。
//!
//! A host starts plugins on a [Runtime]. A [FiberHandle] identifies the instance,
//! while each [PluginRunContext] owns the effects of one running generation.
//! [FiberHandle::settle] reports a snapshot, including failed startup.
//! [FiberHandle::ready] rejects activation failures. Check [FiberState::Active]
//! separately before relying on a required service.
//!
//! Read declared dependencies with [Context::get]. Keep provider identity separate
//! from caller metadata with [PluginRunContext::callback_context]. Group failures
//! by [LifecycleError::code] and retain their sources for trusted diagnostics.

#![warn(missing_docs)]

mod configuration;
mod context;
pub use configuration::{
    ConfigError, ConfigNext, ConfigPhase, ConfigRequest, ConfigValue, InternalConfig,
};
mod effect;
mod event;
mod execution;
mod lifecycle;
#[cfg(feature = "loader")]
pub mod loader;
mod logger;
mod microtask;
mod operation;
mod operation_sink;
mod panic_boundary;
mod plugin;
mod registry;
mod resources;
mod runtime;
pub mod sdk;
mod service;
#[cfg(feature = "timer")]
pub mod timer;
mod wait_graph;

pub use context::{Context, ContextView, ContextViewId};
pub use effect::{
    AdoptCleanupError, CleanupFailure, CleanupFailureKind, CleanupOwnershipError,
    DetachCleanupError, DetachedCleanup, EffectHandle, EffectMeta, GenerationCancellation,
    GenerationClosed, OwnedCleanup,
};
pub use event::*;
pub use lifecycle::*;
pub use logger::*;
pub use operation::{
    CleanupOutcome, EffectEvent, EffectId, EffectPhase, FiberTransition, HooksInstalled,
    LifecycleHooks, OperationAuthority, OperationContext, OperationId, TraceFlags, TraceId,
};
pub use operation_sink::{
    Clock, ClockInstalled, OperationOutcome, OperationScope, OperationSink, OperationSinkInstalled,
    OperationStart, TraceCodecInstalled, TraceContextCodec, TraceHeaders,
};
pub use plugin::*;
pub use registry::{PluginGroupSnapshot, RegistryView, RemovalReport};
pub use resources::{
    AdoptPluginError, DetachPluginError, DetachedPlugin, EffectGroupFailure, MountError,
    OwnedPlugin, PluginRunContext, ResourceError, ResourceGroup, ServicePublication, TaskError,
    TaskHandle,
};
pub use runtime::{Runtime, RuntimeSnapshot};
pub use service::{
    CallbackContext, DependencyInfo, ExtendedServiceRef, InjectSpec, InterceptError,
    InterceptedService, InternalGet, InternalSet, InvocableService, ProviderBinding,
    ProviderService, Service, ServiceCallError, ServiceControlError, ServiceExtension, ServiceGet,
    ServiceInfo, ServiceKind, ServiceLease, ServiceLookupError, ServiceNext, ServicePublishError,
    ServiceRead, ServiceRealm, ServiceRealmError, ServiceRef, ServiceSet, ServiceUpdateError,
    ServiceVisibility, TraceContext, Traceable, get_traceable,
};

#[cfg(test)]
#[path = "../tests/support/subprocess.rs"]
pub(crate) mod test_subprocess;

/// 将框架的稳定分类键转换为 Cordis 命名空间内的整数码。
///
/// 1xxx 表示准备与生命周期，2xxx 表示依赖，3xxx 表示清理，4xxx 表示加载。
/// 已发布的编号不复用。未知键返回 None，不对插件私有码或本地化文案做推断。
/// 跨系统汇总时同时保留命名空间，不将这些局部编号用作全局错误码。
#[must_use]
pub fn diagnostic_number(code: &str) -> Option<u32> {
    Some(match code {
        "cordis.prepare" => 1001,
        "cordis.activate" => 1002,
        "cordis.closing" => 1003,
        "cordis.recursive_wait" => 1004,
        "cordis.stale_change" => 1005,
        "cordis.update_denied" => 1006,
        "cordis.update_panicked" => 1007,
        "cordis.driver_stopped" => 1008,
        "cordis.event_scope" => 1009,
        "cordis.dependency.control" => 2001,
        "cordis.dependency.undeclared" => 2002,
        "cordis.dependency.inactive" => 2003,
        "cordis.dependency.invalid_name" => 2004,
        "cordis.dependency.missing" => 2005,
        "cordis.dependency.type_conflict" => 2006,
        "cordis.dependency.mismatch" => 2007,
        "cordis.cleanup.action" => 3001,
        "cordis.cleanup.panicked" => 3002,
        "cordis.cleanup.cancelled" => 3003,
        "cordis.cleanup.recursive_wait" => 3004,
        "cordis.load" => 4000,
        "cordis.load.placement" => 4001,
        "cordis.load.group_config" => 4002,
        "cordis.load.resolve" => 4003,
        _ => return None,
    })
}
