//! 类型化服务的声明、精确 Realm 解析和发布目录。

use std::{
    any::{Any, TypeId, type_name},
    collections::HashMap,
    sync::Arc,
};

mod bindings;
mod call;
pub(crate) mod control;
pub use control::{
    InternalGet, InternalSet, ServiceControlError, ServiceGet, ServiceNext, ServiceRead, ServiceSet,
};
mod directory;
mod index;
mod lease;
mod store;
mod trace;
mod view;
pub use call::{
    ExtendedServiceRef, InterceptError, InterceptedService, InvocableService, ProviderBinding,
    ProviderService, ServiceCallError, ServiceExtension, ServiceRef,
};
pub use trace::{CallbackContext, TraceContext, Traceable, get_traceable};

pub(crate) use bindings::{PublicationReaders, ServiceBindings};
pub use directory::{ServiceInfo, ServiceKind};
pub(crate) use index::{DependencyNotifications, DependencyWatch};
pub use lease::ServiceLease;
pub(crate) use store::{Publication, ServiceStore};
pub(crate) use view::ServiceView;

/// 同一运行时内的服务名称只能对应一种 Rust 类型。
pub trait Service: Send + Sync + 'static {
    /// 运行时查找和发布该服务使用的名称。
    const NAME: &'static str;
    /// Directory classification; accessors override this without evaluating them.
    const KIND: ServiceKind = ServiceKind::Service;
}

/// Which publications an unrestricted directory inspection can observe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceVisibility {
    /// Only publications whose provider has committed its current startup.
    Published,
    /// Also inspect staged publications; this does not satisfy dependencies.
    IncludingStaged,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Declaration {
    name: &'static str,
    kind: TypeId,
    rust_type: &'static str,
    category: ServiceKind,
}

impl Declaration {
    fn of<S: Service>() -> Self {
        Self {
            name: S::NAME,
            kind: TypeId::of::<S>(),
            rust_type: type_name::<S>(),
            category: S::KIND,
        }
    }
}

pub(crate) type ServiceValue = Arc<dyn Any + Send + Sync>;
pub(crate) type AvailabilityCheck = dyn Fn(Option<ServiceValue>) -> bool + Send + Sync;
pub(crate) type ConsumerCheck = dyn Fn(Option<ServiceValue>, &crate::Context) -> bool + Send + Sync;

/// 服务提供者无法完成更新的原因。
#[derive(Debug, thiserror::Error)]
pub enum ServiceUpdateError {
    /// 更新被服务控制逻辑拒绝。
    #[error(transparent)]
    Control(#[from] control::ServiceControlError),
    /// 服务所属代次已经关闭。
    #[error(transparent)]
    Closed(#[from] crate::GenerationClosed),
    /// 当前提供者未发布该服务。
    #[error("service {name} was not provided by this generation")]
    NotProvided {
        /// 未发布的服务名。
        name: &'static str,
    },
    /// 变更检查回调发生 panic。
    #[error("service availability check panicked")]
    CheckPanicked,
    /// 检查期间服务已发生其他变更。
    #[error("service changed while its availability was being checked")]
    StaleChange,
}

/// 同一服务在运行时中的一个独立可见范围。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ServiceRealm {
    runtime_id: u64,
    identity: u64,
    declaration: Declaration,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ServiceKey {
    pub(crate) name: &'static str,
    realm: (u64, u64),
}

pub(crate) type ServiceOccurrence = u64;

/// A service could not be read through the selected view.
#[derive(Debug, thiserror::Error)]
pub enum ServiceLookupError {
    /// 读取被服务控制逻辑拒绝。
    #[error(transparent)]
    Control(#[from] control::ServiceControlError),
    /// 插件没有声明所需依赖。
    #[error("service {name} was not declared in this generation's inject specification")]
    Undeclared {
        /// 未声明的服务名。
        name: &'static str,
    },
    /// 发起读取的插件代次已失效。
    #[error("the service access context has finished cleanup")]
    InactiveContext,
    /// 请求的服务名不符合注册要求。
    #[error("service name is empty")]
    InvalidName,
    /// 当前范围内找不到可用服务。
    #[error("service {name} is unavailable in the selected realm")]
    Missing {
        /// 未找到的服务名。
        name: &'static str,
    },
    /// 同名服务绑定到了不同的具体类型。
    #[error("service {name} uses {actual}, requested {expected}")]
    TypeConflict {
        /// 发生类型冲突的服务名。
        name: &'static str,
        /// 查找方要求的类型。
        expected: &'static str,
        /// 已注册的实际类型。
        actual: &'static str,
    },
}

impl ServiceLookupError {
    /// Stable failure key for a dependency read, excluding names and type strings.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Control(_) => "cordis.dependency.control",
            Self::Undeclared { .. } => "cordis.dependency.undeclared",
            Self::InactiveContext => "cordis.dependency.inactive",
            Self::InvalidName => "cordis.dependency.invalid_name",
            Self::Missing { .. } => "cordis.dependency.missing",
            Self::TypeConflict { .. } => "cordis.dependency.type_conflict",
        }
    }
}

/// 服务不能在指定位置发布的原因。
#[derive(Debug, thiserror::Error)]
pub enum ServicePublishError {
    /// 发布此服务将形成依赖环。
    #[error("service publication would introduce a dependency cycle between provider generations")]
    DependencyCycle,
    /// 服务名不合法。
    #[error("service name is empty")]
    InvalidName,
    /// 同名服务已绑定到其他类型。
    #[error("service {name} uses {actual}, attempted to register {expected}")]
    TypeConflict {
        /// 发生冲突的服务名。
        name: &'static str,
        /// 已登记的服务类型。
        expected: &'static str,
        /// 本次请求发布的类型。
        actual: &'static str,
    },
    /// 目标位置已经有该服务的提供者。
    #[error("service {name} is already published in the selected realm")]
    Duplicate {
        /// 重复发布的服务名。
        name: &'static str,
    },
    /// 发布位置不符合服务声明。
    #[error("service {name} does not match publication position {position}")]
    WrongPosition {
        /// 尝试发布的服务名。
        name: &'static str,
        /// 发生冲突的服务位置。
        position: &'static str,
    },
}

/// 服务位置不能用于当前视图的原因。
#[derive(Debug, thiserror::Error)]
pub enum ServiceRealmError {
    /// 该服务位置属于另一个运行时。
    #[error("service realm belongs to a different runtime")]
    ForeignRuntime,
    /// 该位置是为另一个服务创建的。
    #[error("service realm belongs to {actual}, requested {expected}")]
    WrongService {
        /// 本次请求要求的服务。
        expected: &'static str,
        /// 该位置实际绑定的服务。
        actual: &'static str,
    },
}

/// 声明 Fiber 对类型化服务的必需或可选依赖。
#[derive(Clone, Debug, Default)]
pub struct InjectSpec {
    requests: Vec<Dependency>,
}

/// Declaration metadata only; reading or editing this snapshot grants no access.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyInfo {
    /// 被依赖服务的名称。
    pub name: &'static str,
    /// 对应的 Rust 服务类型。
    pub rust_type: &'static str,
    /// 缺失该依赖时是否阻止激活。
    pub required: bool,
    /// 查找该依赖时使用的服务位置。
    pub realm: Option<ServiceRealm>,
    /// Number of configuration layers declared on this dependency.
    pub intercept_layers: usize,
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct Dependency {
    declaration: Declaration,
    realm: Option<ServiceRealm>,
    required: bool,
    intercepts: Vec<view::InterceptEntry>,
}

impl InjectSpec {
    /// One row per declared service position, in declaration order.
    /// Missing optional services are included; inherited context data is not.
    pub fn entries(&self) -> Vec<DependencyInfo> {
        self.requests
            .iter()
            .map(|request| DependencyInfo {
                name: request.declaration.name,
                rust_type: request.declaration.rust_type,
                required: request.required,
                realm: request.realm,
                intercept_layers: request.intercepts.len(),
            })
            .collect()
    }
    /// 建立不含任何服务依赖的声明。
    pub fn none() -> Self {
        Self::default()
    }

    /// 加入激活前必须就绪的服务。
    #[must_use]
    pub fn require<S: Service>(self) -> Self {
        self.add::<S>(true)
    }

    /// 允许访问服务但不要求其存在。
    #[must_use]
    pub fn optional<S: Service>(self) -> Self {
        self.add::<S>(false)
    }

    /// Require an exact service position. Multiple positions of the same Rust
    /// service type remain separate dependencies, useful for protocol adapters.
    pub fn require_in<S: Service>(self, realm: ServiceRealm) -> Result<Self, ServiceRealmError> {
        self.add_in::<S>(realm, true)
    }

    /// 声明仅在指定范围内查找的可选依赖。
    pub fn optional_in<S: Service>(self, realm: ServiceRealm) -> Result<Self, ServiceRealmError> {
        self.add_in::<S>(realm, false)
    }

    fn add_in<S: Service>(
        mut self,
        realm: ServiceRealm,
        required: bool,
    ) -> Result<Self, ServiceRealmError> {
        let declaration = Declaration::of::<S>();
        if realm.declaration != declaration {
            return Err(ServiceRealmError::WrongService {
                expected: declaration.rust_type,
                actual: realm.declaration.rust_type,
            });
        }
        if let Some(existing) = self
            .requests
            .iter_mut()
            .find(|entry| entry.declaration == declaration && entry.realm == Some(realm))
        {
            existing.required |= required;
        } else {
            self.requests.push(Dependency {
                declaration,
                realm: Some(realm),
                required,
                intercepts: Vec::new(),
            });
        }
        Ok(self)
    }

    /// Configure this consumer's required service using the service's own type.
    /// Layers follow inherited context settings and precede local/head settings.
    pub fn require_configured<S: InterceptedService>(self, config: S::Intercept) -> Self {
        self.configured::<S>(true, config)
    }

    /// An absent optional service does not prevent the plugin from starting.
    pub fn optional_configured<S: InterceptedService>(self, config: S::Intercept) -> Self {
        self.configured::<S>(false, config)
    }

    fn configured<S: InterceptedService>(self, required: bool, config: S::Intercept) -> Self {
        let mut spec = self.add::<S>(required);
        spec.requests
            .iter_mut()
            .find(|request| {
                request.declaration == Declaration::of::<S>() && request.realm.is_none()
            })
            .expect("dependency was inserted")
            .intercepts
            .push(view::InterceptEntry::new(config));
        spec
    }

    pub(crate) fn valid(&self) -> bool {
        let mut types = HashMap::new();
        self.requests.iter().all(|dependency| {
            let declaration = dependency.declaration;
            !declaration.name.trim().is_empty()
                && *types.entry(declaration.name).or_insert(declaration.kind) == declaration.kind
        })
    }

    pub(crate) fn same_requirements(&self, other: &Self) -> bool {
        self.requests.len() == other.requests.len()
            && self
                .requests
                .iter()
                .all(|request| other.requests.contains(request))
    }

    #[cfg(feature = "loader")]
    pub(crate) fn same_declarations(&self, other: &Self) -> bool {
        self.requests.len() == other.requests.len()
            && self.requests.iter().all(|request| {
                other.requests.iter().any(|candidate| {
                    request.declaration == candidate.declaration
                        && request.realm == candidate.realm
                        && request.required == candidate.required
                })
            })
    }

    fn add<S: Service>(mut self, required: bool) -> Self {
        let declaration = Declaration::of::<S>();
        if let Some(existing) = self
            .requests
            .iter_mut()
            .find(|dependency| dependency.declaration == declaration && dependency.realm.is_none())
        {
            existing.required |= required;
        } else {
            self.requests.push(Dependency {
                declaration,
                realm: None,
                required,
                intercepts: Vec::new(),
            });
        }
        self
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct BoundDependency {
    pub(crate) key: ServiceKey,
    pub(crate) required: bool,
    declaration: Declaration,
    intercepts: Vec<view::InterceptEntry>,
}

#[derive(Clone, Debug)]
pub(crate) struct DependencyTarget {
    pub(crate) dependency: BoundDependency,
    pub(crate) occurrence: Option<ServiceOccurrence>,
    availability_revision: u64,
    pub(crate) accepted: bool,
    // Validation evidence, not a reason to restart an otherwise unchanged binding.
    pub(crate) check_revision: Option<(u64, u64)>,
}

impl PartialEq for DependencyTarget {
    fn eq(&self, other: &Self) -> bool {
        self.dependency == other.dependency
            && self.occurrence == other.occurrence
            && self.availability_revision == other.availability_revision
            && self.accepted == other.accepted
    }
}
impl Eq for DependencyTarget {}

impl DependencyTarget {
    pub(crate) fn missing_name(&self) -> Option<&'static str> {
        (self.dependency.required && !self.accepted).then_some(self.dependency.key.name)
    }
}

#[cfg(test)]
#[path = "../tests/unit/service/tests.rs"]
mod tests;
