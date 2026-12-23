//! Named, prelinked Rust plugin modules. Hosts resolve executable code; the
//! kernel resolves names and export selection without evaluating JavaScript.
use super::{LiveEntrySnapshot, LiveLoader, LiveLocation, LiveUpdateOutcome};
use crate::{Plugin, PreparedPlugin};
use futures_util::future::BoxFuture;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

/// 模块定位、导入和插件准备失败的原因。
#[derive(Debug, thiserror::Error)]
pub enum ModuleError {
    /// 模块名称不合法。
    #[error("invalid or duplicate module name: {0}")]
    InvalidName(String),
    /// 目录中找不到目标模块。
    #[error("module not found: {0}")]
    NotFound(String),
    /// 模块未提供所需的默认导出。
    #[error("module has no default plugin export")]
    MissingDefault,
    /// 提供方未能导入模块。
    #[error("module import: {0}")]
    Import(Arc<str>),
    /// 模块的配置输入不符合要求。
    #[error("module configuration: {0}")]
    Configuration(String),
    /// 动态加载器拒绝模块操作。
    #[error(transparent)]
    Control(#[from] super::LiveLoaderError),
}

type Install = Box<
    dyn FnOnce(
            LiveLoader,
            LiveLocation,
            String,
            bool,
        ) -> BoxFuture<'static, Result<LiveEntrySnapshot, ModuleError>>
        + Send,
>;
type Prepare = dyn Fn(Value) -> Result<PreparedModule, ModuleError> + Send + Sync;
type Update = dyn Fn(LiveLoader, String, u64, Value) -> BoxFuture<'static, Result<LiveUpdateOutcome, ModuleError>>
    + Send
    + Sync;

/// Prepared before touching the live tree; a failed prepare preserves old input.
pub struct PreparedModule(Install);
impl PreparedModule {
    /// 包装已准备好安装的模块。
    pub fn new<F>(install: F) -> Self
    where
        F: FnOnce(
                LiveLoader,
                LiveLocation,
                String,
                bool,
            ) -> BoxFuture<'static, Result<LiveEntrySnapshot, ModuleError>>
            + Send
            + 'static,
    {
        Self(Box::new(install))
    }
    /// 将准备结果安装到加载器。
    pub async fn install(
        self,
        loader: &LiveLoader,
        location: LiveLocation,
        id: String,
        enabled: bool,
    ) -> Result<LiveEntrySnapshot, ModuleError> {
        (self.0)(loader.clone(), location, id, enabled).await
    }
}

/// 可将模块配置转换为插件安装和更新请求的适配器。
#[derive(Clone)]
pub struct PluginModule {
    prepare: Arc<Prepare>,
    update: Arc<Update>,
}
impl PluginModule {
    /// JSON-resolvable module whose effective input can be inspected without
    /// knowing P. Other modules keep the unrestricted typed Plugin contract.
    pub fn new_inspectable<P, F>(factory: F) -> Self
    where
        P: Plugin,
        P::Config: DeserializeOwned,
        P::Input: serde::Serialize,
        F: Fn() -> P + Send + Sync + 'static,
    {
        Self::inspectable(factory, None)
    }
    /// Attach an author-supplied schema to each installed module instance.
    pub fn new_inspectable_with_metadata<P, F>(factory: F, metadata: crate::ConfigValue) -> Self
    where
        P: Plugin,
        P::Config: DeserializeOwned,
        P::Input: serde::Serialize,
        F: Fn() -> P + Send + Sync + 'static,
    {
        Self::inspectable(factory, Some(metadata))
    }
    fn inspectable<P, F>(factory: F, metadata: Option<crate::ConfigValue>) -> Self
    where
        P: Plugin,
        P::Config: DeserializeOwned,
        P::Input: serde::Serialize,
        F: Fn() -> P + Send + Sync + 'static,
    {
        Self {
            prepare: Arc::new(move |config| {
                let config = serde_json::from_value(config)
                    .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                let prepared = PreparedPlugin::prepare(factory(), config)
                    .map_err(|e| ModuleError::Configuration(e.to_string()))?
                    .with_config_protocol(
                        |plugin: &P, raw| {
                            let json = raw.get::<Value>().ok_or_else(|| {
                                crate::ConfigError::Message("JSON configuration required".into())
                            })?;
                            let config = serde_json::from_value((*json).clone())
                                .map_err(|e| crate::ConfigError::Message(e.to_string()))?;
                            plugin
                                .prepare(config)
                                .map_err(|e| crate::ConfigError::Message(e.to_string()))
                        },
                        |input| {
                            let json = serde_json::to_value(input.as_ref())
                                .map_err(|e| crate::ConfigError::Message(e.to_string()))?;
                            Ok(crate::ConfigValue::from_shared(input).with_projection(json))
                        },
                    );
                let prepared = match &metadata {
                    Some(metadata) => prepared.with_config_metadata(metadata.clone()),
                    None => prepared,
                };
                Ok(PreparedModule(Box::new(
                    move |live, location, id, enabled| {
                        Box::pin(async move {
                            Ok(live.insert_at(location, id, prepared, enabled).await?)
                        })
                    },
                )))
            }),
            update: Arc::new(move |live, id, revision, config| {
                Box::pin(async move {
                    let config = serde_json::from_value(config)
                        .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                    let prepared = live
                        .prepare_update::<P>(&id, revision, config)
                        .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                    Ok(live.update_prepared(prepared).await?)
                })
            }),
        }
    }
    /// Adapt an executable-module host without adding another plugin trait.
    pub fn from_factory<F>(factory: F) -> Self
    where
        F: Fn(Value) -> Result<PreparedModule, ModuleError> + Send + Sync + 'static,
    {
        Self {
            prepare: Arc::new(factory),
            update: Arc::new(|_, _, _, _| {
                Box::pin(async {
                    Err(ModuleError::Configuration(
                        "this module requires replacement; use TreeLoader reconciliation".into(),
                    ))
                })
            }),
        }
    }
    /// 把具体插件包装为模块入口。
    pub fn new<P, F>(factory: F) -> Self
    where
        P: Plugin,
        P::Config: DeserializeOwned,
        F: Fn() -> P + Send + Sync + 'static,
    {
        Self {
            prepare: Arc::new(move |config| {
                let config = serde_json::from_value(config)
                    .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                let prepared = PreparedPlugin::prepare(factory(), config)
                    .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                Ok(PreparedModule(Box::new(
                    move |live, location, id, enabled| {
                        Box::pin(async move {
                            Ok(live.insert_at(location, id, prepared, enabled).await?)
                        })
                    },
                )))
            }),
            update: Arc::new(move |live, id, revision, config| {
                Box::pin(async move {
                    let config = serde_json::from_value(config)
                        .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                    let prepared = live
                        .prepare_update::<P>(&id, revision, config)
                        .map_err(|e| ModuleError::Configuration(e.to_string()))?;
                    Ok(live.update_prepared(prepared).await?)
                })
            }),
        }
    }
    /// 将模块配置转换为可安装的插件。
    pub fn prepare(&self, config: Value) -> Result<PreparedModule, ModuleError> {
        crate::panic_boundary::run(|| (self.prepare)(config))
            .map_err(|_| ModuleError::Configuration("module factory panicked".into()))?
    }
    /// 为现有条目应用模块配置变更。
    pub async fn update(
        &self,
        live: &LiveLoader,
        id: &str,
        revision: u64,
        config: Value,
    ) -> Result<LiveUpdateOutcome, ModuleError> {
        (self.update)(live.clone(), id.into(), revision, config).await
    }
}

/// Explicit native export object; no guessing ESM/CommonJS object shapes.
#[derive(Clone, Default)]
pub struct ModuleExports {
    /// 读取模块的默认成员。
    pub default: Option<PluginModule>,
    /// 按名称读取导出成员。
    pub named: BTreeMap<String, PluginModule>,
}
impl ModuleExports {
    /// 按模块导出约定展开包装。
    pub fn unwrap_exports(&self) -> Result<PluginModule, ModuleError> {
        self.default.clone().ok_or(ModuleError::MissingDefault)
    }
}
