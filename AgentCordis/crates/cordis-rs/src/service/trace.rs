//! Typed object tracking; context travels with nested views, never in a global.
use crate::{Context, ServiceLookupError};
use std::{
    future::Future,
    sync::{Arc, Weak},
};

/// Caller and definition views for a tracked object. A trace does not
/// extend a generation's lifetime or grant a lease on a service.
#[derive(Clone)]
pub struct TraceContext {
    caller: Context,
    definition: Context,
}
/// 服务实现或监听器收到的执行视图。默认使用执行者的权限、资源和日志归属，
/// 仅从本次请求继承操作标识。通过 [Self::caller] 显式读取来源。
#[derive(Clone)]
pub struct CallbackContext {
    execution: Context,
    caller: Context,
}

impl CallbackContext {
    pub(super) fn new(mut execution: Context, caller: &Context) -> Self {
        // Never carry a registration-time operation into a different request.
        execution.operation = caller.operation.clone();
        Self {
            execution,
            caller: caller.clone(),
        }
    }

    /// 发起本次调用或事件分发的视图。仅代表发起方登记资源时才使用它。
    pub fn caller(&self) -> &Context {
        &self.caller
    }

    /// 在执行者当前代次登记一组资源。代次失效后拒绝登记，不回退到调用方。
    pub fn new_resource_group(
        &self,
        label: impl Into<Arc<str>>,
    ) -> Result<crate::ResourceGroup, crate::GenerationClosed> {
        resource_group(&self.execution, label)
    }
}

impl std::ops::Deref for CallbackContext {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.execution
    }
}

impl crate::PluginRunContext {
    /// 配对本代的定义视图与调用方视图。[TraceContext::new_resource_group] 登记的资源随调用方代次清理。
    #[must_use]
    pub fn callback_context(&self, caller: &Context) -> TraceContext {
        TraceContext {
            definition: self.context().clone(),
            caller: caller.clone(),
        }
    }

    /// 以本代身份处理调用方的当前操作。[CallbackContext::new_resource_group] 登记的资源随本代清理。
    #[must_use]
    pub fn execution_context(&self, caller: &Context) -> CallbackContext {
        CallbackContext::new(self.context().clone(), caller)
    }
}

impl crate::ListenerContext {
    /// 返回本次监听的执行视图，使用注册者身份和发送方的当前操作。
    /// 缺少发送方或注册视图已失效时返回 None。
    pub fn callback_context(&self) -> Option<CallbackContext> {
        Some(CallbackContext::new(
            self.registration_context()?,
            self.caller_context()?,
        ))
    }
}

fn resource_group(
    owner: &Context,
    label: impl Into<Arc<str>>,
) -> Result<crate::ResourceGroup, crate::GenerationClosed> {
    let generation = owner
        .access
        .as_ref()
        .and_then(|access| access.generation().upgrade())
        .ok_or(crate::GenerationClosed)?;
    owner.fiber().ok_or(crate::GenerationClosed)?;
    crate::ResourceGroup::create(&generation, label)
}

#[warn(missing_docs)]
impl TraceContext {
    /// Initiating view. Read its current operation or explicitly act for the caller.
    pub fn caller(&self) -> &Context {
        &self.caller
    }
    /// Definition supplied when constructing this trace. This is metadata, not proof of the provider identity.
    pub fn definition(&self) -> &Context {
        &self.definition
    }
    /// Route service-created effects to the calling plugin's exact generation,
    /// the native purpose of a Service.tracker property pointing at `ctx`.
    pub fn new_resource_group(
        &self,
        label: impl Into<Arc<str>>,
    ) -> Result<crate::ResourceGroup, crate::GenerationClosed> {
        resource_group(&self.caller, label)
    }
    fn check(&self) -> Result<(), ServiceLookupError> {
        if self.caller.access.as_ref().is_some_and(|access| {
            access
                .generation()
                .upgrade()
                .is_none_or(|generation| generation.is_closed())
        }) {
            return Err(ServiceLookupError::InactiveContext);
        }
        Ok(())
    }
}

/// A tracked application object. Plain new() supplies metadata only;
/// ServiceRef::trace also guards provider resources during each invocation.
pub struct Traceable<T: ?Sized> {
    value: Arc<T>,
    context: TraceContext,
    publication: Option<super::Publication>,
    authority: Option<Weak<crate::effect::Generation>>,
}
impl<T: ?Sized> Clone for Traceable<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            context: self.context.clone(),
            publication: self.publication.clone(),
            authority: self.authority.clone(),
        }
    }
}
#[warn(missing_docs)]
impl<T: ?Sized> Traceable<T> {
    /// Track an ordinary value. The initial caller is its definition site. This creates no service lease.
    pub fn new(value: Arc<T>, definition: Context) -> Self {
        Self {
            value,
            context: TraceContext {
                caller: definition.clone(),
                definition,
            },
            publication: None,
            authority: None,
        }
    }
    pub(crate) fn service(
        value: Arc<T>,
        publication: super::Publication,
        caller: Context,
        definition: Context,
        authority: Option<Weak<crate::effect::Generation>>,
    ) -> Self {
        Self {
            value,
            context: TraceContext { caller, definition },
            publication: Some(publication),
            authority,
        }
    }
    fn check(&self) -> Result<(), ServiceLookupError> {
        self.context.check()?;
        if self.authority.as_ref().is_some_and(|authority| {
            authority
                .upgrade()
                .is_none_or(|generation| generation.is_closed())
        }) {
            return Err(ServiceLookupError::InactiveContext);
        }
        Ok(())
    }
    /// Borrow both views without claiming a provider lease.
    pub fn context(&self) -> &TraceContext {
        &self.context
    }
    /// Inspect the original data object without changing the tracking view.
    pub fn original(&self) -> &Arc<T> {
        &self.value
    }
    /// Check caller access and pin any backing publication for the synchronous call.
    pub fn call<R>(
        &self,
        callback: impl FnOnce(&T, &TraceContext) -> R,
    ) -> Result<R, ServiceLookupError> {
        self.check()?;
        let guard = self
            .publication
            .as_ref()
            .map(super::Publication::pin)
            .transpose()?;
        Ok(match guard {
            Some(guard) => guard.invoke(|| callback(&self.value, &self.context)),
            None => callback(&self.value, &self.context),
        })
    }
    /// Keep any backing publication pinned while awaiting the callback.
    pub async fn call_async<R, F: Future<Output = R>>(
        &self,
        callback: impl FnOnce(Arc<T>, TraceContext) -> F,
    ) -> Result<R, ServiceLookupError> {
        self.check()?;
        let guard = self
            .publication
            .as_ref()
            .map(super::Publication::pin)
            .transpose()?;
        Ok(match guard {
            Some(guard) => {
                guard
                    .invoke_async(async {
                        callback(self.value.clone(), self.context.clone()).await
                    })
                    .await
            }
            None => callback(self.value.clone(), self.context.clone()).await,
        })
    }
    /// Read a nested property or returned object and retain caller/definition.
    /// Getters/setters are ordinary typed callbacks passed to call/call_async.
    pub fn map<U: ?Sized>(
        &self,
        callback: impl FnOnce(&T, &TraceContext) -> Arc<U>,
    ) -> Result<Traceable<U>, ServiceLookupError> {
        Ok(Traceable {
            value: self.call(callback)?,
            context: self.context.clone(),
            publication: self.publication.clone(),
            authority: self.authority.clone(),
        })
    }
}

/// Rebind a tracked object to a caller without nesting wrappers or changing its
/// definition site. Rust names the property/call explicitly instead of Proxy.
pub fn get_traceable<T: ?Sized>(caller: &Context, value: &Traceable<T>) -> Traceable<T> {
    Traceable {
        value: value.value.clone(),
        publication: value.publication.clone(),
        authority: value.authority.clone(),
        context: TraceContext {
            caller: caller.clone(),
            definition: value.context.definition.clone(),
        },
    }
}
