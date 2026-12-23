//! Stable view identity and provenance without retaining runtime authority.
use crate::{Context, FiberId};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

static NEXT_VIEW: AtomicU64 = AtomicU64::new(1);

/// 同一运行时中标识一个上下文视图的编号。
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ContextViewId(u64);

/// 可供诊断读取的上下文视图及其派生关系。
#[derive(Clone, Debug)]
pub struct ContextView(Arc<View>);
#[derive(Debug)]
struct View {
    id: ContextViewId,
    parent: Option<ContextView>,
    owner: Option<FiberId>,
    base_url: Option<Arc<str>>,
    depth: usize,
}
impl ContextView {
    fn create(parent: Option<Self>, owner: Option<FiberId>, base_url: Option<Arc<str>>) -> Self {
        let id = NEXT_VIEW
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("context view identity exhausted");
        let depth = parent.as_ref().map_or(0, |p| {
            p.depth().checked_add(1).expect("context depth exhausted")
        });
        Self(Arc::new(View {
            id: ContextViewId(id),
            parent,
            owner,
            base_url,
            depth,
        }))
    }
    pub(crate) fn root() -> Self {
        Self::create(None, None, None)
    }
    /// 读取当前视图的编号。
    pub fn id(&self) -> ContextViewId {
        self.0.id
    }
    /// 读取派生来源，根视图没有父级。
    pub fn parent(&self) -> Option<Self> {
        self.0.parent.clone()
    }
    /// 读取所属的插件实例。
    pub fn owner(&self) -> Option<FiberId> {
        self.0.owner
    }
    /// 读取此视图用于解析相对位置的基准地址。
    pub fn base_url(&self) -> Option<&str> {
        self.0.base_url.as_deref()
    }
    /// 读取与根视图相隔的派生层数。
    pub fn depth(&self) -> usize {
        self.0.depth
    }
}
impl Context {
    /// Clone preserves identity; each derived view retains its exact parent.
    /// Metadata can outlive disposal, but cannot recover a live Context.
    pub fn view(&self) -> ContextView {
        self.view.clone()
    }
    pub(crate) fn refresh_view(&mut self) {
        self.view = ContextView::create(
            Some(self.view.clone()),
            self.fiber_id,
            self.base_url.clone(),
        );
    }
    pub(super) fn derived(&self, mut child: Self) -> Self {
        child.refresh_view();
        child
    }
}
