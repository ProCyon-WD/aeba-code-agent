//! Optional typed loading plans, grouping and explicit resolver handoff.

mod config_document;
mod config_tree;
mod tree_runtime;
pub use config_document::{ConfigDocument, ConfigInclude};
pub use tree_runtime::{ConfigTreePlugin, ConfiguredEntry, TreeLoader, TreeSnapshot};
mod groups;
mod live;
mod module_graph;
mod modules;
pub use config_tree::{ConfigNode, ConfigTree, ConfigTreeError};
pub use groups::{GroupSpec, IncludedPlan};
pub use live::{
    EntryMetadata, LiveEntryResult, LiveEntrySnapshot, LiveEntryUpdate, LiveGroupOutcome,
    LiveGroupSnapshot, LiveGroupSpec, LiveLoader, LiveLoaderError, LiveLocation, LiveNode,
    LivePrepareError, LiveStopOutcome, LiveUpdateOutcome, LoaderEntry,
};
pub use module_graph::{
    ImportedModule, ModuleCatalog, ModuleDefinition, ModuleId, ModuleLocation, ModuleProvider,
    ModuleRequest, ModuleSnapshot,
};
pub use modules::{ModuleError, ModuleExports, PluginModule, PreparedModule};

use crate::{
    Context, FiberHandle, InjectSpec, LifecycleError, Plugin, PluginRunContext, PreparedPlugin,
    Service, ServiceRealm, ServiceRealmError, panic_boundary,
};
use futures_util::future::BoxFuture;
use std::{
    collections::HashSet,
    error::Error,
    mem,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::runtime::Handle;

impl Context {
    /// Obtain the live loader published in this view's service realm.
    /// Plugin callers must declare `LiveLoader` in their InjectSpec. No loader
    /// is implicitly created, and expired plugin views cannot recover access.
    pub fn loader(&self) -> Result<Arc<LiveLoader>, crate::ServiceLookupError> {
        self.bound_service::<LiveLoader>()
    }
}

static NEXT_PLAN: AtomicU64 = AtomicU64::new(1);

/// 单项解析器可返回的类型擦除错误。
pub type ResolveError = Box<dyn Error + Send + Sync + 'static>;
type SpawnPrepared = dyn FnOnce(Context, Option<PluginRunContext>) -> BoxFuture<'static, Result<FiberHandle, LoadError>>
    + Send;
type PlaceService = dyn Fn(Context) -> Result<Context, ServiceRealmError> + Send + Sync;

/// 在所属加载计划内标识一个插件条目。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EntryId(u64, u64);

/// 指向计划内分组的句柄，不能跨计划使用。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EntryGroup(u64, usize);

/// Choose a service realm for an entry or a whole group.
#[derive(Clone)]
pub struct ServicePlacement {
    service_name: &'static str,
    apply: Arc<PlaceService>,
}

impl ServicePlacement {
    fn validate(placements: &[Self]) -> Result<(), &'static str> {
        let mut names = HashSet::new();
        for placement in placements {
            if !names.insert(placement.service_name) {
                return Err(placement.service_name);
            }
        }
        Ok(())
    }
    fn view(
        mut context: Context,
        scoped: bool,
        placements: &[Self],
    ) -> Result<Context, ServiceRealmError> {
        if scoped {
            context = context.with_child_event_scope();
        }
        for placement in placements {
            context = (placement.apply)(context)?;
        }
        Ok(context)
    }

    /// 为此服务创建独立的位置。
    pub fn isolated<S: Service>() -> Self {
        Self {
            service_name: S::NAME,
            apply: Arc::new(|context| context.with_realm::<S>(context.new_realm::<S>())),
        }
    }

    /// 让此服务复用给定的共享位置。
    pub fn shared<S: Service>(realm: ServiceRealm) -> Self {
        Self {
            service_name: S::NAME,
            apply: Arc::new(move |context| context.with_realm::<S>(realm)),
        }
    }
}

/// 构建加载计划前的插件键、输入和位置选项。
pub struct EntrySpec<C> {
    plugin_key: String,
    config: C,
    disabled: bool,
    dependencies: Option<InjectSpec>,
    placements: Vec<ServicePlacement>,
}

impl<C> EntrySpec<C> {
    /// 用插件键和配置建立默认启用的条目。
    pub fn new(plugin_key: impl Into<String>, config: C) -> Self {
        Self {
            plugin_key: plugin_key.into(),
            config,
            disabled: false,
            dependencies: None,
            placements: Vec::new(),
        }
    }

    /// 设置是否跳过该条目。
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Check required/optional service types. Configuration belongs to the
    /// resolved plugin and is not compared through user-defined equality.
    pub fn dependencies(mut self, dependencies: InjectSpec) -> Self {
        self.dependencies = Some(dependencies);
        self
    }

    /// 为本条目指定服务位置。
    pub fn place(mut self, placement: ServicePlacement) -> Self {
        self.placements.push(placement);
        self
    }
}

/// 解析器收到的单项加载请求。
pub struct LoadEntry<C> {
    id: EntryId,
    group: EntryGroup,
    spec: EntrySpec<C>,
}

impl<C> LoadEntry<C> {
    /// 读取计划内的条目标识。
    pub fn id(&self) -> EntryId {
        self.id
    }
    /// 读取所属的分组。
    pub fn group(&self) -> EntryGroup {
        self.group
    }
    /// 读取用于选择插件的键。
    pub fn plugin_key(&self) -> &str {
        &self.spec.plugin_key
    }
    /// 读取经分组转换后的配置。
    pub fn config(&self) -> &C {
        &self.spec.config
    }
    /// 读取计划对插件依赖的声明。
    pub fn declared_dependencies(&self) -> Option<&InjectSpec> {
        self.spec.dependencies.as_ref()
    }
}

/// 构建计划时发现的无效声明。
#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    /// 指定的组来自另一个计划。
    #[error("load group belongs to a different plan")]
    ForeignGroup,
    /// 条目缺少插件键。
    #[error("plugin key cannot be empty")]
    MissingPluginKey,
    /// 同一服务重复指定了位置。
    #[error("duplicate placement for service {0}")]
    DuplicatePlacement(&'static str),
    /// 依赖声明未通过校验。
    #[error("invalid service dependencies")]
    InvalidDependencies,
}

enum Node<C> {
    Group(EntryGroup),
    Entry(LoadEntry<C>),
}

/// Build one ordered plan. Group and entry identifiers belong to this builder.
pub struct LoadPlanBuilder<C> {
    identity: u64,
    next_entry: u64,
    groups: Vec<groups::BuilderGroup<C>>,
}

impl<C> Default for LoadPlanBuilder<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// Construct a plan with unique identifiers.
impl<C> LoadPlanBuilder<C> {
    /// Start an empty plan with one root group.
    ///
    /// # Panics
    /// Panics if the process has exhausted its plan identifiers.
    pub fn new() -> Self {
        Self {
            identity: NEXT_PLAN
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                    value.checked_add(1)
                })
                .expect("load plan identity exhausted"),
            next_entry: 0,
            groups: vec![groups::BuilderGroup::root()],
        }
    }

    /// 获取本计划的根分组。
    pub fn root(&self) -> EntryGroup {
        EntryGroup(self.identity, 0)
    }

    /// 在指定父级下加入分组。
    pub fn add_group(&mut self, parent: EntryGroup) -> Result<EntryGroup, PlanError> {
        self.add_group_with(parent, GroupSpec::new())
    }

    /// Append a validated entry to the specified group.
    ///
    /// # Panics
    /// Panics if the plan has exhausted its entry identifiers.
    pub fn add_entry(
        &mut self,
        group: EntryGroup,
        spec: EntrySpec<C>,
    ) -> Result<EntryId, PlanError> {
        self.validate_group(group)?;
        if spec.plugin_key.trim().is_empty() {
            return Err(PlanError::MissingPluginKey);
        }
        let mut placements = HashSet::new();
        for placement in &spec.placements {
            if !placements.insert(placement.service_name) {
                return Err(PlanError::DuplicatePlacement(placement.service_name));
            }
        }
        if spec
            .dependencies
            .as_ref()
            .is_some_and(|dependency| !dependency.valid())
        {
            return Err(PlanError::InvalidDependencies);
        }
        let id = EntryId(self.identity, self.next_entry);
        self.next_entry = self
            .next_entry
            .checked_add(1)
            .expect("load entry identity exhausted");
        self.groups[group.1]
            .nodes
            .push(Node::Entry(LoadEntry { id, group, spec }));
        Ok(id)
    }

    /// 结束编辑并生成可执行计划。
    pub fn build(mut self) -> LoadPlan<C> {
        // 按树中各节点的插入顺序遍历，组内节点排在下一同级节点之前。
        let mut pending = vec![mem::take(&mut self.groups[0].nodes).into_iter()];
        let mut entries = Vec::new();
        while let Some(nodes) = pending.last_mut() {
            match nodes.next() {
                Some(Node::Entry(entry)) => entries.push(entry),
                Some(Node::Group(group)) => {
                    pending.push(mem::take(&mut self.groups[group.1].nodes).into_iter())
                }
                None => {
                    pending.pop();
                }
            }
        }
        LoadPlan {
            entries,
            identity: self.identity,
            groups: self
                .groups
                .into_iter()
                .map(groups::PlanGroup::from)
                .collect(),
        }
    }

    fn validate_group(&self, group: EntryGroup) -> Result<(), PlanError> {
        if group.0 == self.identity && group.1 < self.groups.len() {
            Ok(())
        } else {
            Err(PlanError::ForeignGroup)
        }
    }
}

/// An ordered plan that resolves and mounts enabled entries individually.
pub struct LoadPlan<C> {
    entries: Vec<LoadEntry<C>>,
    identity: u64,
    groups: Vec<groups::PlanGroup<C>>,
}

impl<C> LoadPlan<C> {
    /// Inspect the plan entries without invoking a resolver.
    pub fn entries(&self) -> &[LoadEntry<C>] {
        &self.entries
    }

    /// Mount enabled entries in order. Each resolver runs synchronously on
    /// the polling thread. Prefetch data before execution. Keep network waits,
    /// large file reads and expensive work out of the resolver. Bound blocking
    /// work before submitting it to a blocking pool.
    ///
    /// One failure does not stop later entries. Cancelling before handoff
    /// requests shutdown in reverse order. The host owns successful handles
    /// after return. Mounted does not imply an active plugin.
    pub async fn execute(
        &self,
        context: &Context,
        executor: Handle,
        resolve: impl FnMut(&LoadEntry<C>) -> Result<PreparedLoad, ResolveError>,
    ) -> Vec<EntryOutcome> {
        self.execute_with(context, None, executor, resolve).await
    }

    /// Mount each enabled entry as a child of this exact parent generation.
    /// Returned handles do not transfer cleanup responsibility to the caller.
    /// The resolver runs synchronously on the polling thread, just as in
    /// [Self::execute]. Prefetch first and bound any blocking work outside
    /// this call. Disabled entries skip resolution. Aborting the plan requests
    /// cleanup in reverse order for children already mounted.
    pub async fn execute_owned(
        &self,
        parent: &PluginRunContext,
        resolve: impl FnMut(&LoadEntry<C>) -> Result<PreparedLoad, ResolveError>,
    ) -> Vec<EntryOutcome> {
        self.execute_with(parent, Some(parent), parent.inner.executor.clone(), resolve)
            .await
    }

    async fn execute_with(
        &self,
        context: &Context,
        parent: Option<&PluginRunContext>,
        executor: Handle,
        mut resolve: impl FnMut(&LoadEntry<C>) -> Result<PreparedLoad, ResolveError>,
    ) -> Vec<EntryOutcome> {
        let mut handoff = Handoff {
            executor,
            outcomes: Vec::with_capacity(self.entries.len()),
        };
        let views = self.group_views(context);
        for entry in &self.entries {
            let outcome = if entry.spec.disabled
                || matches!(views[entry.group.1], groups::GroupView::Disabled)
            {
                LoadOutcome::Disabled
            } else if parent.is_some_and(PluginRunContext::is_closing) {
                LoadOutcome::Failed(LoadError::Mount(crate::MountError::Closed(
                    crate::GenerationClosed,
                )))
            } else {
                match self
                    .mount_group_entry(entry, &views, parent, &mut resolve)
                    .await
                {
                    Ok(None) => LoadOutcome::Disabled,
                    Ok(Some(fiber)) => LoadOutcome::Mounted(fiber),
                    Err(error) => LoadOutcome::Failed(error),
                }
            };
            handoff.outcomes.push(EntryOutcome {
                id: entry.id,
                outcome,
            });
        }
        mem::take(&mut handoff.outcomes)
    }

    async fn mount(
        entry: &LoadEntry<C>,
        context: &Context,
        parent: Option<&PluginRunContext>,
        resolve: &mut impl FnMut(&LoadEntry<C>) -> Result<PreparedLoad, ResolveError>,
    ) -> Result<FiberHandle, LoadError> {
        let context = ServicePlacement::view(context.clone(), false, &entry.spec.placements)?;
        let prepared = panic_boundary::run(|| resolve(entry))
            .map_err(|_| LoadError::ResolverPanicked)?
            .map_err(LoadError::Resolve)?;
        if let Some(declaration) = entry.declared_dependencies()
            && !declaration.same_declarations(&prepared.dependencies)
        {
            // 拒绝的候选可能持有插件输入，析构异常不能中止后续加载项。
            let _ = panic_boundary::run(|| drop(prepared));
            return Err(LoadError::DependencyMismatch);
        }
        (prepared.spawn)(context, parent.cloned()).await
    }
}

/// 解析完成、等待挂载的插件。
pub struct PreparedLoad {
    dependencies: InjectSpec,
    spawn: Box<SpawnPrepared>,
}

impl PreparedLoad {
    /// 将已准备好的插件包装成加载结果。
    pub fn new<P: Plugin>(prepared: PreparedPlugin<P>) -> Self {
        Self {
            dependencies: prepared.dependencies().clone(),
            spawn: Box::new(move |context, parent| {
                Box::pin(async move {
                    match parent {
                        Some(parent) => parent
                            .with_context(context)
                            .mount(prepared)
                            .await
                            .map_err(LoadError::Mount),
                        None => context.spawn(prepared).await.map_err(LoadError::Spawn),
                    }
                })
            }),
        }
    }
}

/// One plan entry failed. Later entries still run.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// 分组使用了不兼容的服务位置。
    #[error("failed to configure service placement for the group")]
    GroupPlacement {
        /// 配置位置失败的分组。
        group: EntryGroup,
        /// 服务范围检查返回的原始错误。
        #[source]
        source: Arc<ServiceRealmError>,
    },
    /// 分组配置转换返回错误。
    #[error("group configuration conversion failed")]
    GroupConfig {
        /// 转换失败的分组。
        group: EntryGroup,
        /// 配置转换器返回的原始错误。
        #[source]
        source: ResolveError,
    },
    /// 分组配置转换发生 panic。
    #[error("group configuration conversion panicked")]
    GroupConfigPanicked {
        /// 转换时发生 panic 的分组。
        group: EntryGroup,
    },
    /// 条目解析器返回错误。
    #[error("entry resolution failed")]
    Resolve(#[source] ResolveError),
    /// 条目解析器发生 panic。
    #[error("entry resolver panicked")]
    ResolverPanicked,
    /// 条目使用了不兼容的服务位置。
    #[error("failed to configure service placement for the entry")]
    Placement(#[from] ServiceRealmError),
    /// 实际插件的依赖与计划声明不一致。
    #[error("declared dependencies do not match the prepared plugin")]
    DependencyMismatch,
    /// 运行时未能创建插件。
    #[error("runtime failed to spawn the entry")]
    Spawn(#[source] LifecycleError),
    /// 父插件未能挂载本条目。
    #[error("parent failed to mount the entry")]
    Mount(#[source] crate::MountError),
}

impl LoadError {
    /// Stable classification. Spawn and mount forward the underlying lifecycle key; inspect the variant for the plan stage.
    pub fn code(&self) -> &'static str {
        match self {
            Self::GroupPlacement { .. } | Self::Placement(_) => "cordis.load.placement",
            Self::GroupConfig { .. } | Self::GroupConfigPanicked { .. } => {
                "cordis.load.group_config"
            }
            Self::Resolve(_) | Self::ResolverPanicked => "cordis.load.resolve",
            Self::DependencyMismatch => "cordis.dependency.mismatch",
            Self::Spawn(error) | Self::Mount(crate::MountError::Lifecycle(error)) => error.code(),
            Self::Mount(crate::MountError::Closed(_)) => "cordis.closing",
        }
    }
}

/// 一个条目及其独立的执行结果。
#[derive(Debug)]
pub struct EntryOutcome {
    /// 对应计划中的条目标识。
    pub id: EntryId,
    /// 执行、失败或跳过的结果。
    pub outcome: LoadOutcome,
}

/// 计划执行过程中一个条目的最终去向。
#[derive(Debug)]
pub enum LoadOutcome {
    /// 条目或祖先组已禁用，未调用解析器。
    Disabled,
    /// 已交付控制句柄，调用方可读取 Active、Pending 或 Failed 稳定状态。
    Mounted(FiberHandle),
    /// 此条目失败，不阻止后续条目执行。
    Failed(LoadError),
}

struct Handoff {
    executor: Handle,
    outcomes: Vec<EntryOutcome>,
}

impl Drop for Handoff {
    fn drop(&mut self) {
        let rollback = Rollback(mem::take(&mut self.outcomes));
        if rollback
            .0
            .iter()
            .any(|entry| matches!(&entry.outcome, LoadOutcome::Mounted(_)))
        {
            rollback.request_all();
            self.executor.spawn(rollback.dispose());
        }
    }
}

struct Rollback(Vec<EntryOutcome>);

impl Rollback {
    fn request_all(&self) {
        for entry in self.0.iter().rev() {
            if let LoadOutcome::Mounted(handle) = &entry.outcome {
                handle.request_dispose();
            }
        }
    }
    async fn dispose(mut self) {
        self.request_all();
        // 逐项借用，执行器即使取消回滚任务，当前项仍由 Drop 隔离析构。
        while let Some(entry) = self.0.last() {
            if let LoadOutcome::Mounted(handle) = &entry.outcome {
                let result = handle.dispose().await;
                let _ = panic_boundary::run(|| drop(result));
            }
            self.drop_last();
        }
    }

    fn drop_last(&mut self) {
        let entry = self.0.pop();
        // 未交付结果可持有插件错误，单项析构异常不影响剩余项。
        let _ = panic_boundary::run(|| drop(entry));
    }
}

impl Drop for Rollback {
    fn drop(&mut self) {
        // Also covers an executor that drops this future without polling it.
        self.request_all();
        while !self.0.is_empty() {
            self.drop_last();
        }
    }
}

// Internal managed-module compatibility data; not a second plugin interface.
include!(concat!(env!("OUT_DIR"), "/native_build.rs"));
#[doc(hidden)]
#[inline(never)]
pub fn __runtime_identity() -> usize {
    static ANCHOR: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
    &ANCHOR as *const _ as usize
}
