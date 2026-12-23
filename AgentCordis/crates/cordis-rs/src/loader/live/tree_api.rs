use super::*;

impl LiveLoader {
    /// 读取分组派生的运行视图。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn group_context(&self, key: &str) -> Option<crate::Context> {
        self.shared
            .catalog
            .read()
            .unwrap()
            .group_contexts
            .get(key)
            .cloned()
    }
    /// 按键读取分组快照。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn get_group(&self, key: &str) -> Option<LiveGroupSnapshot> {
        self.shared.catalog.read().unwrap().groups.get(key).cloned()
    }
    /// 读取已登记的分组快照。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn groups(&self) -> Vec<LiveGroupSnapshot> {
        self.shared
            .catalog
            .read()
            .unwrap()
            .groups
            .values()
            .cloned()
            .collect()
    }
    /// 按目录顺序列出根级子节点。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn root_children(&self) -> Vec<LiveNode> {
        self.shared.catalog.read().unwrap().roots.clone()
    }
    /// 在目标位置建立分组。
    pub async fn insert_group(
        &self,
        location: LiveLocation,
        key: impl Into<Arc<str>>,
        spec: LiveGroupSpec,
    ) -> Result<LiveGroupSnapshot, LiveLoaderError> {
        self.request(|reply| Command::CreateGroup {
            key: key.into(),
            location,
            spec,
            reply,
        })
        .await
    }
    async fn group_change(
        &self,
        key: &str,
        revision: u64,
        action: GroupAction,
    ) -> Result<LiveGroupOutcome, LiveLoaderError> {
        self.request(|reply| Command::Group {
            key: key.into(),
            revision,
            action,
            reply,
        })
        .await
    }
    /// 切换分组及后代的有效启用状态。
    pub async fn set_group_enabled(
        &self,
        key: &str,
        revision: u64,
        enabled: bool,
    ) -> Result<LiveGroupOutcome, LiveLoaderError> {
        self.group_change(key, revision, GroupAction::Enable(enabled))
            .await
    }
    /// 重配分组并更新受影响的后代。
    pub async fn configure_group(
        &self,
        key: &str,
        revision: u64,
        spec: LiveGroupSpec,
    ) -> Result<LiveGroupOutcome, LiveLoaderError> {
        self.group_change(key, revision, GroupAction::Configure(spec))
            .await
    }
    /// 校验无环后移动整组。
    pub async fn move_group(
        &self,
        key: &str,
        revision: u64,
        location: LiveLocation,
    ) -> Result<LiveGroupOutcome, LiveLoaderError> {
        self.group_change(key, revision, GroupAction::Move(location))
            .await
    }
    /// 移除分组并清理其后代。
    pub async fn remove_group(
        &self,
        key: &str,
        revision: u64,
    ) -> Result<LiveGroupOutcome, LiveLoaderError> {
        self.group_change(key, revision, GroupAction::Remove).await
    }
    /// 移动条目，同组重排不会重启插件。
    pub async fn move_entry(
        &self,
        key: &str,
        revision: u64,
        location: LiveLocation,
    ) -> Result<LiveEntryResult, LiveLoaderError> {
        self.request(|reply| Command::MoveEntry {
            key: key.into(),
            revision,
            location,
            reply,
        })
        .await
    }
}
