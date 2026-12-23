//! A parent-owned, mutable collection. The worker owns mutation state, never a lock across apply.
mod entry;
mod tree;
mod tree_api;
mod worker;
pub use entry::{EntryMetadata, LoaderEntry};
pub use tree::{
    LiveEntryResult, LiveGroupOutcome, LiveGroupSnapshot, LiveGroupSpec, LiveLocation, LiveNode,
};
use worker::Worker;

use crate::{
    DisposeReport, FiberHandle, FiberSnapshot, FiberState, GenerationClosed, LifecycleError,
    MountError, Plugin, PluginRunContext, PreparedPlugin, UpdateError, UpdateOutcome,
    panic_boundary,
    plugin::PluginPayload,
    wait_graph::{WaitEdge, WaitNode},
};
use futures_util::future::BoxFuture;
use std::{
    collections::BTreeMap,
    marker::PhantomData,
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tokio::sync::{mpsc, oneshot};

type Start =
    fn(PluginPayload, PluginRunContext) -> BoxFuture<'static, Result<FiberHandle, MountError>>;
type Change =
    Box<dyn FnOnce(FiberHandle) -> BoxFuture<'static, Result<UpdateOutcome, UpdateError>> + Send>;
type Reply<T> = oneshot::Sender<Result<T, LiveLoaderError>>;

/// 动态插件目录修改或生命周期控制失败。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LiveLoaderError {
    /// 加载器正在关闭。
    #[error("loader is closed")]
    Closing,
    /// 条目键不符合要求。
    #[error("entry name cannot be empty")]
    InvalidKey,
    /// 条目元数据不符合约束。
    #[error("entry metadata does not match the plugin identity")]
    InvalidEntryMetadata,
    /// 该键已被其他节点使用。
    #[error("entry {0} already exists")]
    Duplicate(Arc<str>),
    /// 找不到指定条目。
    #[error("entry {0} not found")]
    Missing(Arc<str>),
    /// 提交所依据的修订已经过期。
    #[error("entry revision conflict: expected {expected}, got {actual}")]
    Conflict {
        /// 调用方提交的预期修订。
        expected: u64,
        /// 加载器当前的修订。
        actual: u64,
    },
    /// 操作的目标来自另一加载器。
    #[error("candidate configuration belongs to a different loader")]
    WrongLoader,
    /// 目标插件的具体类型不符。
    #[error("entry plugin type does not match the request")]
    WrongPluginType,
    /// 找不到目标分组。
    #[error("group {0} not found")]
    MissingGroup(Arc<str>),
    /// 移动会造成分组循环包含。
    #[error("cannot move a group into itself or a descendant")]
    GroupCycle,
    /// 重复指定同一服务的位置。
    #[error("duplicate service placement in group: {0}")]
    DuplicatePlacement(&'static str),
    /// 服务位置配置不兼容。
    #[error(transparent)]
    Placement(#[from] crate::ServiceRealmError),
    /// 无法确认上次操作的结果，需先刷新。
    #[error("previous outcome unknown, refresh before retrying")]
    Uncertain,
    /// The request was rejected before entering the controller's command queue.
    #[error("load request rejected: {0}")]
    RequestRejected(#[source] LifecycleError),
    /// The request entered the queue; losing the reply does not cancel its effects.
    #[error("load request accepted, outcome unknown: {0}")]
    OutcomeUnknown(#[source] LifecycleError),
    /// 插件生命周期操作失败。
    #[error(transparent)]
    Lifecycle(#[from] LifecycleError),
    /// 挂载子插件失败。
    #[error(transparent)]
    Mount(#[from] MountError),
    /// 更新已有插件失败。
    #[error(transparent)]
    Update(#[from] UpdateError),
}

/// 动态条目的候选配置未能准备完成。
#[derive(Debug, thiserror::Error)]
pub enum LivePrepareError<E: std::error::Error + Send + Sync + 'static> {
    /// 读取或校验目标条目失败。
    #[error(transparent)]
    Control(#[from] LiveLoaderError),
    /// 插件拒绝候选配置。
    #[error(transparent)]
    Configuration(#[from] crate::UpdatePreparationError<E>),
}

/// Desired enable state and the current native lifecycle state are separate.
#[derive(Clone, Debug)]
pub struct LiveEntrySnapshot {
    /// 目录中定位条目的键。
    pub key: Arc<str>,
    /// The prepared plugin's name, retained even when the entry is disabled.
    pub plugin_name: Arc<str>,
    /// 本条目当前的修改版本。
    pub revision: u64,
    /// 条目在配置中是否启用。
    pub enabled: bool,
    /// The configured group key; None is this controller's root.
    pub parent: Option<Arc<str>>,
    /// An ancestor is disabled. The entry's own enabled setting is preserved.
    pub blocked_by_group: bool,
    /// 条目所关联的插件运行实例。
    pub fiber: Option<FiberSnapshot>,
    /// 状态是否需要重新与运行时核对。
    pub needs_refresh: bool,
}

/// 停止条目后可用于检查的状态和回收结果。
#[derive(Debug)]
pub struct LiveStopOutcome {
    /// 停止操作后的条目快照。
    pub entry: LiveEntrySnapshot,
    /// 停止时的清理结果。
    pub cleanup: Option<DisposeReport>,
}

/// 动态条目提交更新后的结果。
#[derive(Debug)]
pub struct LiveUpdateOutcome {
    /// 更新操作后的条目快照。
    pub entry: LiveEntrySnapshot,
    /// None means that a disabled entry's saved configuration changed.
    pub update: Option<UpdateOutcome>,
}

/// Prepared synchronously, so a non-Send raw configuration need not enter the worker.
pub struct LiveEntryUpdate<P: Plugin> {
    owner: Arc<()>,
    key: Arc<str>,
    revision: u64,
    payload: PluginPayload,
    change: Option<Change>,
    native_revision: Option<u64>,
    marker: PhantomData<fn() -> P>,
}

#[derive(Clone)]
struct Access {
    entry: LoaderEntry,
    key: Arc<str>,
    revision: u64,
    payload: PluginPayload,
    enabled: bool,
    parent: Option<Arc<str>>,
    blocked_by_group: bool,
    fiber: Option<FiberHandle>,
    needs_refresh: bool,
}
impl Access {
    fn snapshot(&self) -> LiveEntrySnapshot {
        LiveEntrySnapshot {
            key: self.key.clone(),
            plugin_name: self.payload.name().clone(),
            revision: self.revision,
            enabled: self.enabled,
            parent: self.parent.clone(),
            blocked_by_group: self.blocked_by_group,
            fiber: self.fiber.as_ref().map(FiberHandle::state),
            needs_refresh: self.needs_refresh,
        }
    }
}
#[derive(Default)]
struct Catalog {
    entries: BTreeMap<Arc<str>, Arc<Access>>,
    groups: BTreeMap<Arc<str>, LiveGroupSnapshot>,
    group_contexts: BTreeMap<Arc<str>, crate::Context>,
    roots: Vec<LiveNode>,
}
struct Shared {
    commands: mpsc::WeakUnboundedSender<Command>,
    owner: Arc<()>,
    catalog: RwLock<Catalog>,
    closing: AtomicBool,
    terminated: AtomicBool,
    revisions: Arc<AtomicU64>,
}
impl Shared {
    fn node(&self) -> WaitNode {
        WaitNode::Task(Arc::as_ptr(&self.owner) as usize)
    }
}

/// A live loading group owned by one PluginRunContext. Keys remain stable across enable/disable.
/// Cloning or dropping this control value does not transfer the parent's cleanup duty.
#[derive(Clone)]
pub struct LiveLoader {
    shared: Arc<Shared>,
    commands: mpsc::UnboundedSender<Command>,
    metadata: Option<Arc<EntryMetadata>>,
}

impl crate::Service for LiveLoader {
    const NAME: &'static str = "cordis.loader.live";
}

enum Command {
    Insert {
        metadata: Option<Arc<EntryMetadata>>,
        location: LiveLocation,
        key: Arc<str>,
        payload: PluginPayload,
        start: Start,
        enabled: bool,
        reply: Reply<LiveEntrySnapshot>,
    },
    Enable {
        key: Arc<str>,
        revision: u64,
        reply: Reply<LiveEntrySnapshot>,
    },
    Disable {
        key: Arc<str>,
        revision: u64,
        reply: Reply<LiveStopOutcome>,
    },
    Remove {
        key: Arc<str>,
        revision: u64,
        reply: Reply<Option<DisposeReport>>,
    },
    Restart {
        key: Arc<str>,
        revision: u64,
        reply: Reply<LiveEntrySnapshot>,
    },
    Refresh {
        key: Arc<str>,
        reply: Reply<LiveEntrySnapshot>,
    },
    Update {
        key: Arc<str>,
        revision: u64,
        payload: PluginPayload,
        change: Option<Change>,
        native_revision: Option<u64>,
        reply: Reply<LiveUpdateOutcome>,
    },
    Close {
        reply: Reply<Vec<Result<DisposeReport, LifecycleError>>>,
    },
    Settle {
        reply: Reply<Vec<LiveEntrySnapshot>>,
    },
    CreateGroup {
        key: Arc<str>,
        location: LiveLocation,
        spec: LiveGroupSpec,
        reply: Reply<LiveGroupSnapshot>,
    },
    Group {
        key: Arc<str>,
        revision: u64,
        action: GroupAction,
        reply: Reply<LiveGroupOutcome>,
    },
    MoveEntry {
        key: Arc<str>,
        revision: u64,
        location: LiveLocation,
        reply: Reply<LiveEntryResult>,
    },
}
enum GroupAction {
    Enable(bool),
    Configure(LiveGroupSpec),
    Move(LiveLocation),
    Remove,
}

fn deliver<T>(reply: Reply<T>, value: Result<T, LiveLoaderError>) {
    // A cancelled caller may leave the last error or plugin value in the reply.
    let _ = panic_boundary::run(|| drop(reply.send(value)));
}
fn reject(command: Command) {
    let _ = panic_boundary::run(|| match command {
        Command::Insert { reply, .. }
        | Command::Enable { reply, .. }
        | Command::Restart { reply, .. }
        | Command::Refresh { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::Disable { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::Remove { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::Update { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::Close { reply } => deliver(reply, Ok(Vec::new())),
        Command::Settle { reply } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::CreateGroup { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::Group { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
        Command::MoveEntry { reply, .. } => deliver(reply, Err(LiveLoaderError::Closing)),
    });
}

impl LiveLoader {
    /// 创建随所有者退出而停止的动态加载器。
    pub fn owned(parent: &PluginRunContext) -> Result<Self, GenerationClosed> {
        let (commands, receive) = mpsc::unbounded_channel();
        let shared = Arc::new(Shared {
            commands: commands.downgrade(),
            owner: Arc::new(()),
            catalog: RwLock::new(Catalog::default()),
            closing: AtomicBool::new(false),
            terminated: AtomicBool::new(false),
            revisions: Arc::new(AtomicU64::new(1)),
        });
        let loader = Self {
            shared: shared.clone(),
            commands,
            metadata: None,
        };
        let cleanup = loader.clone();
        parent.defer("live loader", move || async move {
            let reports = cleanup.close().await.map_err(std::io::Error::other)?;
            if reports
                .into_iter()
                .any(|r| r.is_err() || r.is_ok_and(|r| !r.cleanup_failures.is_empty()))
            {
                return Err(std::io::Error::other("live loader cleanup failed"));
            }
            Ok(())
        })?;
        let worker = Worker::new(parent.clone(), shared);
        parent
            .inner
            .executor
            .spawn(crate::execution::detached(worker.run(receive)));
        Ok(loader)
    }

    /// 按键查找当前条目快照。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn get(&self, key: &str) -> Option<LiveEntrySnapshot> {
        let access = self
            .shared
            .catalog
            .read()
            .unwrap()
            .entries
            .get(key)
            .cloned();
        access.map(|access| access.snapshot())
    }
    /// 读取已登记条目的快照集合。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn entries(&self) -> Vec<LiveEntrySnapshot> {
        let accesses: Vec<_> = self
            .shared
            .catalog
            .read()
            .unwrap()
            .entries
            .values()
            .cloned()
            .collect();
        accesses.iter().map(|access| access.snapshot()).collect()
    }

    /// Retain the actual instance for lifecycle control, including after its
    /// entry is disabled or removed. Disabled entries have no instance.
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn fiber(&self, key: &str) -> Option<FiberHandle> {
        self.shared
            .catalog
            .read()
            .unwrap()
            .entries
            .get(key)?
            .fiber
            .clone()
    }

    /// Read the saved prepared input, including for a disabled entry. An
    /// uncertain update must first be confirmed with refresh or settle.
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒，或保存的输入类型与插件声明不一致时会触发 panic。
    pub fn config<P: Plugin>(&self, key: &str) -> Result<Arc<P::Input>, LiveLoaderError> {
        let access = self
            .shared
            .catalog
            .read()
            .unwrap()
            .entries
            .get(key)
            .cloned()
            .ok_or_else(|| LiveLoaderError::Missing(key.into()))?;
        if access.needs_refresh {
            return Err(LiveLoaderError::Uncertain);
        }
        if !access.payload.is::<P>() {
            return Err(LiveLoaderError::WrongPluginType);
        }
        Ok(access
            .payload
            .input::<P::Input>()
            .expect("prepared input matches plugin type"))
    }

    /// Queue a barrier after earlier loader commands and confirm the current
    /// entries' lifecycle/configuration outcomes. Pending and Failed are valid
    /// settled states; callers must inspect the returned snapshots.
    pub async fn settle(&self) -> Result<Vec<LiveEntrySnapshot>, LiveLoaderError> {
        self.request(|reply| Command::Settle { reply }).await
    }

    async fn request<T>(
        &self,
        build: impl FnOnce(Reply<T>) -> Command,
    ) -> Result<T, LiveLoaderError> {
        let (reply, response) = oneshot::channel();
        let command = build(reply);
        let wait = match WaitEdge::enter(WaitNode::current(), self.shared.node()) {
            Ok(wait) => wait,
            Err(_) => {
                let _ = panic_boundary::run(|| drop(command));
                return Err(LiveLoaderError::RequestRejected(
                    LifecycleError::RecursiveWait,
                ));
            }
        };
        if self.shared.closing.load(Ordering::Acquire) && !matches!(command, Command::Close { .. })
        {
            reject(command);
            return Err(LiveLoaderError::Closing);
        }
        if let Err(error) = self.commands.send(command) {
            reject(error.0);
            return Err(LiveLoaderError::Closing);
        }
        wait.until(response)
            .await
            .map_err(|_| LiveLoaderError::OutcomeUnknown(LifecycleError::RecursiveWait))?
            .map_err(|_| LiveLoaderError::OutcomeUnknown(LifecycleError::DriverStopped))?
    }

    /// 在默认位置加入准备好的插件。
    pub async fn insert<P: Plugin>(
        &self,
        key: impl Into<Arc<str>>,
        prepared: PreparedPlugin<P>,
        enabled: bool,
    ) -> Result<LiveEntrySnapshot, LiveLoaderError> {
        self.insert_at(LiveLocation::root(), key, prepared, enabled)
            .await
    }

    /// 在指定分组和位置加入插件。
    pub async fn insert_at<P: Plugin>(
        &self,
        location: LiveLocation,
        key: impl Into<Arc<str>>,
        prepared: PreparedPlugin<P>,
        enabled: bool,
    ) -> Result<LiveEntrySnapshot, LiveLoaderError> {
        fn start<P: Plugin>(
            payload: PluginPayload,
            parent: PluginRunContext,
        ) -> BoxFuture<'static, Result<FiberHandle, MountError>> {
            Box::pin(async move {
                parent
                    .mount(PreparedPlugin::<P>::from_payload(payload))
                    .await
            })
        }
        self.request(|reply| Command::Insert {
            metadata: self.metadata.clone(),
            location,
            key: key.into(),
            payload: prepared.payload,
            start: start::<P>,
            enabled,
            reply,
        })
        .await
    }

    /// 启用条目并按所在分组状态决定是否启动。
    pub async fn enable(
        &self,
        key: &str,
        revision: u64,
    ) -> Result<LiveEntrySnapshot, LiveLoaderError> {
        self.request(|reply| Command::Enable {
            key: key.into(),
            revision,
            reply,
        })
        .await
    }
    /// 停用条目并等待当前实例停止。
    pub async fn disable(
        &self,
        key: &str,
        revision: u64,
    ) -> Result<LiveStopOutcome, LiveLoaderError> {
        self.request(|reply| Command::Disable {
            key: key.into(),
            revision,
            reply,
        })
        .await
    }
    /// 停止并从目录移除条目。
    pub async fn remove(
        &self,
        key: &str,
        revision: u64,
    ) -> Result<Option<DisposeReport>, LiveLoaderError> {
        self.request(|reply| Command::Remove {
            key: key.into(),
            revision,
            reply,
        })
        .await
    }
    /// 用已保存的定义重新启动条目。
    pub async fn restart(
        &self,
        key: &str,
        revision: u64,
    ) -> Result<LiveEntrySnapshot, LiveLoaderError> {
        self.request(|reply| Command::Restart {
            key: key.into(),
            revision,
            reply,
        })
        .await
    }
    /// 重新核对条目与实例的实际状态。
    pub async fn refresh(&self, key: &str) -> Result<LiveEntrySnapshot, LiveLoaderError> {
        self.request(|reply| Command::Refresh {
            key: key.into(),
            reply,
        })
        .await
    }

    /// 针对指定修订准备候选配置。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn prepare_update<P: Plugin>(
        &self,
        key: &str,
        revision: u64,
        config: P::Config,
    ) -> Result<LiveEntryUpdate<P>, LivePrepareError<P::PrepareError>> {
        if self.shared.closing.load(Ordering::Acquire) {
            return Err(LiveLoaderError::Closing.into());
        }
        let access = self
            .shared
            .catalog
            .read()
            .unwrap()
            .entries
            .get(key)
            .cloned()
            .ok_or_else(|| LiveLoaderError::Missing(key.into()))?;
        check_revision(access.revision, revision)?;
        if access.needs_refresh {
            return Err(LiveLoaderError::Uncertain.into());
        }
        let (payload, change, native_revision) = match &access.fiber {
            Some(fiber) => {
                let prepared = fiber.prepare_update::<P>(config)?;
                let payload = prepared.payload.clone();
                let native_revision = prepared.config_revision;
                let change: Change = Box::new(move |fiber| {
                    Box::pin(async move { fiber.update_prepared(prepared).await })
                });
                (payload, Some(change), Some(native_revision))
            }
            None => (access.payload.prepare_config::<P>(config)?, None, None),
        };
        Ok(LiveEntryUpdate {
            owner: self.shared.owner.clone(),
            key: access.key.clone(),
            revision,
            payload,
            change,
            native_revision,
            marker: PhantomData,
        })
    }

    /// Update raw configuration; explicit candidate review uses update_prepared.
    pub fn update<P: Plugin>(
        &self,
        key: &str,
        revision: u64,
        config: P::Config,
    ) -> impl std::future::Future<
        Output = Result<LiveUpdateOutcome, LivePrepareError<P::PrepareError>>,
    >
    + Send
    + 'static
    + use<P> {
        let prepared = self.prepare_update::<P>(key, revision, config);
        let loader = self.clone();
        async move { loader.update_prepared(prepared?).await.map_err(Into::into) }
    }

    /// 校验条目修订并提交已准备的配置。
    pub async fn update_prepared<P: Plugin>(
        &self,
        prepared: LiveEntryUpdate<P>,
    ) -> Result<LiveUpdateOutcome, LiveLoaderError> {
        if !Arc::ptr_eq(&prepared.owner, &self.shared.owner) {
            return Err(LiveLoaderError::WrongLoader);
        }
        self.request(|reply| Command::Update {
            key: prepared.key,
            revision: prepared.revision,
            payload: prepared.payload,
            change: prepared.change,
            native_revision: prepared.native_revision,
            reply,
        })
        .await
    }

    /// 停止接收变更并清理托管的插件。
    pub async fn close(
        &self,
    ) -> Result<Vec<Result<DisposeReport, LifecycleError>>, LiveLoaderError> {
        if self.shared.terminated.load(Ordering::Acquire) {
            return Ok(Vec::new());
        }
        self.request(|reply| Command::Close { reply }).await
    }
}

fn check_revision(actual: u64, expected: u64) -> Result<(), LiveLoaderError> {
    if actual != expected {
        Err(LiveLoaderError::Conflict { expected, actual })
    } else {
        Ok(())
    }
}

fn next_revision(revisions: &AtomicU64) -> u64 {
    revisions
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
            value.checked_add(1)
        })
        .expect("live entry revision exhausted")
}

#[cfg(test)]
#[path = "../../tests/unit/loader/live.rs"]
mod tests;
