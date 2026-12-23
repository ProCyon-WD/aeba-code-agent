//! Computed properties composed from public service publication and lease APIs.
use crate::{
    Context, PluginRunContext, ResourceError, Service, ServiceLease, ServiceLookupError,
    ServicePublication,
};
use std::sync::Arc;

/// 为可反射属性定义名称和读写类型。
pub trait Property: Send + Sync + 'static {
    /// 在属性目录中使用的名称。
    const NAME: &'static str;
    /// 访问器读写的值类型。
    type Value: Send + Sync + 'static;
}
/// 读取或写入反射属性时的失败原因。
#[derive(Debug, thiserror::Error)]
pub enum ReflectionError {
    /// 无法定位属性或其服务。
    #[error(transparent)]
    Lookup(#[from] ServiceLookupError),
    /// 访问器执行时发生 panic。
    #[error("property callback panicked")]
    Panicked,
    /// 访问器返回了业务错误。
    #[error(transparent)]
    Callback(#[from] crate::CallbackError),
}
type Getter<P> =
    dyn Fn(Context) -> Result<Arc<<P as Property>::Value>, ReflectionError> + Send + Sync;
type Setter<P> =
    dyn Fn(Context, Arc<<P as Property>::Value>) -> Result<bool, ReflectionError> + Send + Sync;
/// 用于读取以及可选写入属性的访问器。
pub struct Accessor<P: Property> {
    get: Arc<Getter<P>>,
    set: Option<Arc<Setter<P>>>,
}
impl<P: Property> Service for Accessor<P> {
    const NAME: &'static str = P::NAME;
    const KIND: crate::ServiceKind = crate::ServiceKind::Accessor;
}
impl<P: Property> Accessor<P> {
    /// 用读取回调建立只读访问器。
    pub fn readonly(
        get: impl Fn(Context) -> Result<Arc<P::Value>, ReflectionError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            get: Arc::new(get),
            set: None,
        }
    }
    /// 增加允许更新属性的写入回调。
    pub fn with_setter(
        mut self,
        set: impl Fn(Context, Arc<P::Value>) -> Result<bool, ReflectionError> + Send + Sync + 'static,
    ) -> Self {
        self.set = Some(Arc::new(set));
        self
    }
}

fn resolve<P: Property>(context: &Context) -> Result<ServiceLease<Accessor<P>>, ReflectionError> {
    // Resolve the accessor definition directly. TS invokes its getter/setter
    // before internal/get/set; this implementation lookup is not a service read.
    match context
        .service_publication::<Accessor<P>>()
        .and_then(|publication| ServiceLease::new(&publication))
    {
        Ok(lease) => Ok(lease),
        Err(ServiceLookupError::Undeclared { .. }) => Ok(context.lease_visible::<Accessor<P>>()?),
        Err(error) => Err(error.into()),
    }
}
/// 在上下文中按类型访问反射属性的扩展。
pub trait PropertyContextExt {
    /// 获取绑定到该上下文的属性视图。
    fn reflect(&self) -> ReflectView;
    /// 查找并读取指定属性。
    fn read_property<P: Property>(&self) -> Result<Arc<P::Value>, ReflectionError>;
    /// 按属性声明的类型写入新值。
    fn write_property<P: Property>(&self, value: Arc<P::Value>) -> Result<bool, ReflectionError>;
}
impl PropertyContextExt for Context {
    fn reflect(&self) -> ReflectView {
        ReflectView {
            context: self.clone(),
        }
    }
    fn read_property<P: Property>(&self) -> Result<Arc<P::Value>, ReflectionError> {
        resolve::<P>(self)?.call(|accessor| {
            crate::panic_boundary::run(|| (accessor.get)(self.clone()))
                .map_err(|_| ReflectionError::Panicked)
        })?
    }
    fn write_property<P: Property>(&self, value: Arc<P::Value>) -> Result<bool, ReflectionError> {
        resolve::<P>(self)?.call(|accessor| {
            crate::panic_boundary::run(|| match &accessor.set {
                Some(set) => set(self.clone(), value),
                None => Ok(false),
            })
            .map_err(|_| ReflectionError::Panicked)
        })?
    }
}
/// 以绑定的上下文身份访问属性的视图。
#[derive(Clone)]
pub struct ReflectView {
    context: Context,
}
impl ReflectView {
    /// All published properties selected by this view's service positions.
    /// Enumeration never invokes an accessor or a service availability callback.
    pub fn props(&self) -> Vec<crate::ServiceInfo> {
        self.store(crate::ServiceVisibility::Published)
            .into_iter()
            .filter(|row| row.same_position(&self.context))
            .collect()
    }
    /// Inspect all Realms for ownership/leak and startup diagnostics.
    pub fn store(&self, visibility: crate::ServiceVisibility) -> Vec<crate::ServiceInfo> {
        self.context.service_inventory(visibility)
    }
    /// Inspect the selected service position without checking inject declarations
    /// or running internal/get. The returned Arc retains only the service value.
    pub fn get<S: Service>(
        &self,
        visibility: crate::ServiceVisibility,
    ) -> Result<Option<Arc<S>>, ServiceLookupError> {
        self.context.peek_service::<S>(visibility)
    }
    /// 调用属性的读取入口。
    pub fn get_property<P: Property>(&self) -> Result<Arc<P::Value>, ReflectionError> {
        self.context.read_property::<P>()
    }
    /// 调用属性的写入入口，只读时返回错误。
    pub fn set_property<P: Property>(&self, value: Arc<P::Value>) -> Result<bool, ReflectionError> {
        self.context.write_property::<P>(value)
    }
}
/// 注册随插件运行代次撤销的反射成员。
pub trait ReflectionExt {
    /// 为指定属性注册访问器。
    fn accessor<P: Property>(
        &self,
        accessor: Accessor<P>,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError>;
    /// 将已有服务的能力映射到属性。
    fn mixin_service<P: Property, S: Service>(
        &self,
        get: impl Fn(&S, Context) -> Result<Arc<P::Value>, ReflectionError> + Send + Sync + 'static,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError>;
    /// 将普通对象的成员映射到属性。
    fn mixin_object<P: Property, T: Send + Sync + 'static>(
        &self,
        source: Arc<T>,
        get: impl Fn(&T, Context) -> Result<Arc<P::Value>, ReflectionError> + Send + Sync + 'static,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError>;
}
impl ReflectionExt for PluginRunContext {
    fn accessor<P: Property>(
        &self,
        accessor: Accessor<P>,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError> {
        self.provide(Arc::new(accessor))
    }
    fn mixin_service<P: Property, S: Service>(
        &self,
        get: impl Fn(&S, Context) -> Result<Arc<P::Value>, ReflectionError> + Send + Sync + 'static,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError> {
        self.accessor(Accessor::<P>::readonly(move |caller| {
            let source = caller.lease::<S>()?;
            source.call(|service| get(service, caller))
        }))
    }
    fn mixin_object<P: Property, T: Send + Sync + 'static>(
        &self,
        source: Arc<T>,
        get: impl Fn(&T, Context) -> Result<Arc<P::Value>, ReflectionError> + Send + Sync + 'static,
    ) -> Result<ServicePublication<Accessor<P>>, ResourceError> {
        self.accessor(Accessor::<P>::readonly(move |caller| get(&source, caller)))
    }
}
