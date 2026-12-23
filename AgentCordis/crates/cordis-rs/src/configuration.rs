//! Erased configuration values and synchronous, lifecycle-owned middleware.
use crate::{Context, FiberHandle, FiberId, ResourceGroup, plugin::PluginPayload};
use std::{
    any::Any,
    cell::RefCell,
    sync::{Arc, Mutex, Weak},
    thread::ThreadId,
};

/// 插件配置的类型擦除视图，保留原始输入的共享所有权。
#[derive(Clone)]
pub struct ConfigValue {
    pub(crate) value: Arc<dyn Any + Send + Sync>,
    projection: Option<Arc<dyn Any + Send + Sync>>,
    name: &'static str,
}
impl ConfigValue {
    /// 把输入保存为可按类型读取的配置。
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self::from_shared(Arc::new(value))
    }
    /// 复用已有 Arc，不复制底层数据。
    pub fn from_shared<T: Any + Send + Sync>(value: Arc<T>) -> Self {
        Self {
            value,
            projection: None,
            name: std::any::type_name::<T>(),
        }
    }
    pub(crate) fn erased(value: Arc<dyn Any + Send + Sync>, name: &'static str) -> Self {
        Self {
            value,
            projection: None,
            name,
        }
    }
    /// 按原始类型读取，类型不符时返回 None。
    pub fn get<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.value.clone().downcast().ok()
    }
    /// 附加由插件提供的通用只读投影。
    #[must_use]
    pub fn with_projection<T: Any + Send + Sync>(mut self, value: T) -> Self {
        self.projection = Some(Arc::new(value));
        self
    }
    /// 读取已附加的投影，未提供时返回 None。
    pub fn projection<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.projection.as_ref()?.clone().downcast().ok()
    }
    /// 比较两个视图是否指向同一份输入。
    pub fn same_object(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.value, &other.value)
    }
    /// 返回擦除前的 Rust 类型名。
    pub fn rust_type(&self) -> &'static str {
        self.name
    }
}
impl std::fmt::Debug for ConfigValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigValue")
            .field("rust_type", &self.name)
            .finish_non_exhaustive()
    }
}
/// 配置解析或拦截失败的原因。
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// 插件未声明配置协议。
    #[error("configuration resolution is unavailable for this plugin")]
    Unsupported,
    /// 目标正在关闭，不再接收配置。
    #[error("configuration target is closing")]
    Closing,
    /// 配置回调发生 panic。
    #[error("configuration preparation or projection panicked")]
    Panicked,
    /// 同一插件的配置解析递归进入。
    #[error("configuration resolution re-entered fiber {0:?}")]
    Recursive(FiberId),
    /// 所属中间件已返回，不能再继续解析。
    #[error("configuration next is expired or already called")]
    ExpiredNext,
    /// 从发起线程以外的位置调用了续链。
    #[error("configuration next must run on its originating thread")]
    ForeignThread,
    /// 预览阶段不能注册运行期副作用。
    #[error("configuration preview cannot own live effects")]
    PreviewEffects,
    /// 本次解析已经结束。
    #[error("configuration resolution has already finished")]
    Finished,
    /// 输入类型与协议声明不符。
    #[error("configuration value uses {actual}, expected {expected}")]
    WrongInput {
        /// 协议要求的输入类型。
        expected: &'static str,
        /// 收到的输入类型。
        actual: &'static str,
    },
    /// 投影未保留原输入的对象身份。
    #[error("configuration projection must preserve input identity")]
    InvalidProjection,
    /// 配置提供方报告的错误说明。
    #[error("configuration resolution failed: {0}")]
    Message(String),
    /// 配置事件分发失败。
    #[error(transparent)]
    Dispatch(#[from] crate::DispatchError),
}
/// 当前配置解析所处的生命周期阶段。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigPhase {
    /// 为新一代插件解析输入。
    Apply,
    /// 为运行中的插件解析更新。
    Update,
    /// 检查候选配置，不提交副作用。
    Preview,
}
type NextCall = Box<dyn FnOnce() -> Result<ConfigValue, ConfigError> + Send>;
struct Continuation {
    thread: ThreadId,
    call: Mutex<Option<NextCall>>,
}
/// Weak one-shot continuation: retaining it does not retain uncalled owners.
#[derive(Clone)]
pub struct ConfigNext(Weak<Continuation>);
impl ConfigNext {
    /// 在当前线程继续一次配置解析，离开中间件后失效。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn call(&self) -> Result<ConfigValue, ConfigError> {
        let continuation = self.0.upgrade().ok_or(ConfigError::ExpiredNext)?;
        if continuation.thread != std::thread::current().id() {
            return Err(ConfigError::ForeignThread);
        }
        let call = continuation
            .call
            .lock()
            .unwrap()
            .take()
            .ok_or(ConfigError::ExpiredNext)?;
        call()
    }
}
struct ResourceState {
    closed: bool,
    group: Option<ResourceGroup>,
}
struct ResolutionResources {
    target: FiberHandle,
    phase: ConfigPhase,
    state: Mutex<ResourceState>,
}
impl ResolutionResources {
    fn group(&self) -> Result<ResourceGroup, ConfigError> {
        if self.phase == ConfigPhase::Preview {
            return Err(ConfigError::PreviewEffects);
        }
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(ConfigError::Finished);
        }
        if state.group.is_none() {
            state.group = Some(self.target.config_resources()?);
        }
        Ok(state.group.as_ref().unwrap().clone())
    }
    fn finish(&self) -> Option<ResourceGroup> {
        let mut state = self.state.lock().unwrap();
        state.closed = true;
        state.group.take()
    }
}
/// 交给配置拦截器的本次解析请求。
#[derive(Clone)]
pub struct ConfigRequest {
    target: FiberHandle,
    phase: ConfigPhase,
    raw: Option<ConfigValue>,
    current: Option<ConfigValue>,
    resources: Arc<ResolutionResources>,
    next: Option<ConfigNext>,
}
impl ConfigRequest {
    /// 读取要配置的插件实例。
    pub fn target(&self) -> &FiberHandle {
        &self.target
    }
    /// 读取解析阶段。
    pub fn phase(&self) -> ConfigPhase {
        self.phase
    }
    /// 获取尚未经过拦截器转换的输入。
    pub fn raw(&self) -> Option<&ConfigValue> {
        self.raw.as_ref()
    }
    /// 读取当前生效的配置视图。
    pub fn current(&self) -> Option<&ConfigValue> {
        self.current.as_ref()
    }
    /// 读取本阶段可用于登记资源的运行上下文。
    pub fn resources(&self) -> Result<ResourceGroup, ConfigError> {
        self.resources.group()
    }
    /// 取得继续解析的入口。
    pub fn next(&self) -> Result<ConfigNext, ConfigError> {
        self.next.clone().ok_or(ConfigError::ExpiredNext)
    }
}
/// 内部配置解析事件，供配置中间件拦截。
pub struct InternalConfig;
impl crate::Event for InternalConfig {
    const NAME: &'static str = "internal/config";
    type Args = ConfigRequest;
    type Output = ConfigValue;
}
pub(crate) struct ConfigResolution {
    result: Result<ConfigValue, ConfigError>,
    resources: Arc<ResolutionResources>,
}
impl ConfigResolution {
    pub(crate) fn take_value(&mut self) -> Result<ConfigValue, ConfigError> {
        std::mem::replace(&mut self.result, Err(ConfigError::Finished))
    }
    pub(crate) fn commit(self) -> Option<ResourceGroup> {
        self.resources.finish()
    }
    pub(crate) async fn discard(self) {
        if let Some(group) = self.resources.finish() {
            let _ = group.close().await;
        }
    }
}
impl Drop for ConfigResolution {
    fn drop(&mut self) {
        if let Some(group) = self.resources.finish() {
            group.request_close();
        }
    }
}
thread_local! { static RESOLVING: RefCell<Vec<FiberId>> = const { RefCell::new(Vec::new()) }; }
struct Resolving;
impl Drop for Resolving {
    fn drop(&mut self) {
        RESOLVING.with(|ids| {
            ids.borrow_mut().pop();
        });
    }
}
fn chain(
    mut callbacks: std::vec::IntoIter<crate::event::SyncInvocation<InternalConfig>>,
    request: ConfigRequest,
    terminal: NextCall,
) -> Result<ConfigValue, ConfigError> {
    let Some(callback) = callbacks.next() else {
        return terminal();
    };
    let inner = request.clone();
    let continuation = Arc::new(Continuation {
        thread: std::thread::current().id(),
        call: Mutex::new(Some(Box::new(move || chain(callbacks, inner, terminal)))),
    });
    let next = ConfigNext(Arc::downgrade(&continuation));
    let mut call = request;
    call.next = Some(next.clone());
    match callback(call)? {
        Some(value) => Ok(value),
        None => next.call(),
    }
}
pub(crate) async fn prepare_payload(
    target: &FiberHandle,
    payload: &PluginPayload,
    phase: ConfigPhase,
) -> Result<(PluginPayload, ConfigResolution), ConfigError> {
    let mut resolution = resolve(target, payload, phase, None)?;
    match resolution
        .take_value()
        .and_then(|value| payload.with_value(&value))
    {
        Ok(payload) => Ok((payload, resolution)),
        Err(error) => {
            resolution.discard().await;
            Err(error)
        }
    }
}

pub(crate) fn resolve(
    target: &FiberHandle,
    payload: &PluginPayload,
    phase: ConfigPhase,
    raw: Option<ConfigValue>,
) -> Result<ConfigResolution, ConfigError> {
    if RESOLVING.with(|ids| ids.borrow().contains(&target.id())) {
        return Err(ConfigError::Recursive(target.id()));
    }
    RESOLVING.with(|ids| ids.borrow_mut().push(target.id()));
    let _guard = Resolving;
    let resources = Arc::new(ResolutionResources {
        target: target.clone(),
        phase,
        state: Mutex::new(ResourceState {
            closed: false,
            group: None,
        }),
    });
    let current = if phase == ConfigPhase::Apply {
        None
    } else {
        Some(target.effective_config()?)
    };
    let request = ConfigRequest {
        target: target.clone(),
        phase,
        raw: raw.clone(),
        current,
        resources: resources.clone(),
        next: None,
    };
    let context: Context = target.parent_context();
    let input = payload.clone();
    let terminal: NextCall = Box::new(move || match raw {
        Some(raw) => input.resolve_raw(raw),
        None => input.base_value(),
    });
    let result = (|| {
        let (selection, request) = context.prepare_dispatch::<InternalConfig>(
            crate::EventRouting::Broadcast,
            request,
            crate::DispatchMode::Bail,
        )?;
        let dispatch = crate::Dispatch::bind(
            selection,
            request.clone(),
            crate::DispatchMode::Bail,
            context.clone(),
        );
        chain(
            dispatch.into_sync_callbacks().into_iter(),
            request,
            terminal,
        )
    })();
    Ok(ConfigResolution { result, resources })
}
