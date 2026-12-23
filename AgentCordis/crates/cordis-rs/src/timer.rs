//! Disposable timer operations in the caller's apply generation.
use crate::{GenerationClosed, PluginRunContext, TaskError, TaskHandle};
use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::{Notify, watch},
    time::{Instant, MissedTickBehavior},
};

/// 绑定到插件运行代次、随其停止的定时任务入口。
#[derive(Clone)]
pub struct Timer {
    context: PluginRunContext,
}

/// 定时任务无法创建或继续的原因。
#[derive(Debug, thiserror::Error)]
pub enum TimerError {
    /// 所属代次已关闭。
    #[error(transparent)]
    Closed(#[from] GenerationClosed),
    /// 底层定时任务执行失败。
    #[error(transparent)]
    Task(#[from] TaskError),
    /// 周期不能为零。
    #[error("interval duration must be positive")]
    InvalidInterval,
    /// 截止时间超出计时器可表示范围。
    #[error("timer deadline cannot be represented")]
    InvalidDuration,
}

impl PluginRunContext {
    /// 取得由本代管理的定时器。
    pub fn timer(&self) -> Timer {
        Timer {
            context: self.clone(),
        }
    }
}

impl Timer {
    /// 按调用时刻计算截止时间并执行一次回调。
    pub fn timeout<F, Fut>(
        &self,
        delay: Duration,
        callback: F,
    ) -> Result<TaskHandle<()>, TimerError>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let deadline = Instant::now()
            .checked_add(delay)
            .ok_or(TimerError::InvalidDuration)?;
        Ok(self.context.spawn_task(async move {
            tokio::time::sleep_until(deadline).await;
            callback().await;
        })?)
    }

    /// 从首次轮询开始等待指定时长。
    pub async fn sleep(&self, delay: Duration) -> Result<(), TimerError> {
        let task = self.timeout(delay, || async {})?;
        task.join().await?;
        task.dispose()
            .await
            .map_err(|_| TaskError::ExecutorStopped)?;
        Ok(())
    }

    /// 按非零间隔反复执行回调。
    pub fn interval<F, Fut>(
        &self,
        delay: Duration,
        mut callback: F,
    ) -> Result<TaskHandle<()>, TimerError>
    where
        F: FnMut() -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        if delay.is_zero() {
            return Err(TimerError::InvalidInterval);
        }
        let first = Instant::now()
            .checked_add(delay)
            .ok_or(TimerError::InvalidDuration)?;
        Ok(self.context.spawn_task(async move {
            let mut interval = tokio::time::interval_at(first, delay);
            interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                callback().await;
            }
        })?)
    }

    /// 将周期触发转换为可逐次读取的流。
    pub fn interval_stream(&self, delay: Duration) -> Result<Interval, TimerError> {
        let (sender, ticks) = watch::channel(0_u64);
        let task = self.interval(delay, move || {
            sender.send_modify(|tick| *tick = tick.wrapping_add(1));
            std::future::ready(())
        })?;
        Ok(Interval { ticks, task })
    }

    /// 合并短时间内的连续调用，在安静期后执行。
    pub fn debounce<T, F, Fut>(
        &self,
        delay: Duration,
        callback: F,
    ) -> Result<Scheduled<T>, TimerError>
    where
        T: Clone + Send + Sync + 'static,
        F: Fn(T) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.schedule(delay, callback, false, false)
    }

    /// 限制连续调用频率并按选项处理末次调用。
    pub fn throttle<T, F, Fut>(
        &self,
        delay: Duration,
        no_trailing: bool,
        callback: F,
    ) -> Result<Scheduled<T>, TimerError>
    where
        T: Clone + Send + Sync + 'static,
        F: Fn(T) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.schedule(delay, callback, true, no_trailing)
    }

    fn schedule<T, F, Fut>(
        &self,
        delay: Duration,
        callback: F,
        throttle: bool,
        no_trailing: bool,
    ) -> Result<Scheduled<T>, TimerError>
    where
        T: Clone + Send + Sync + 'static,
        F: Fn(T) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        Instant::now()
            .checked_add(delay)
            .ok_or(TimerError::InvalidDuration)?;
        let state = Arc::new(ScheduleState::<T> {
            pending: Mutex::new(Pending {
                leading: VecDeque::new(),
                trailing: None,
                deadline: None,
                next_leading: None,
                closed: false,
            }),
            changed: Notify::new(),
        });
        let worker = state.clone();
        let guard = ScheduleGuard(worker.clone());
        let task = self.context.spawn_task(async move {
            let _guard = guard;
            loop {
                let changed = worker.changed.notified();
                tokio::pin!(changed);
                changed.as_mut().enable();
                let (args, deadline) = {
                    let mut pending = worker.pending.lock().expect("timer state");
                    let args = pending.leading.pop_front().or_else(|| {
                        if pending
                            .deadline
                            .is_some_and(|deadline| deadline <= Instant::now())
                        {
                            pending.deadline = None;
                            if throttle {
                                pending.next_leading = Instant::now().checked_add(delay);
                            }
                            pending.trailing.take()
                        } else {
                            None
                        }
                    });
                    (args, pending.deadline)
                };
                if let Some(args) = args {
                    callback((*args).clone()).await;
                    continue;
                }
                if let Some(deadline) = deadline {
                    tokio::select! {
                        _ = &mut changed => {},
                        _ = tokio::time::sleep_until(deadline) => {},
                    }
                } else {
                    changed.await;
                }
            }
        })?;
        Ok(Scheduled {
            state,
            task,
            delay,
            throttle,
            no_trailing,
            cancellation: self.context.cancellation(),
        })
    }
}

/// 逐次读取周期触发的句柄。
pub struct Interval {
    ticks: watch::Receiver<u64>,
    task: TaskHandle<()>,
}

impl Interval {
    /// Wait for the next tick; elapsed ticks are deliberately not queued.
    pub async fn tick(&mut self) -> Result<(), TaskError> {
        self.ticks.borrow_and_update();
        self.ticks.changed().await.map_err(|_| TaskError::Cancelled)
    }
    /// 停止生成新的周期信号并回收任务。
    pub async fn dispose(&self) -> Result<(), crate::CleanupFailure> {
        self.task.dispose().await
    }
}

/// 用于提交或取消防抖、节流调用的句柄。
pub struct Scheduled<T> {
    state: Arc<ScheduleState<T>>,
    task: TaskHandle<()>,
    delay: Duration,
    throttle: bool,
    no_trailing: bool,
    cancellation: crate::GenerationCancellation,
}

struct Pending<T> {
    leading: VecDeque<Arc<T>>,
    trailing: Option<Arc<T>>,
    deadline: Option<Instant>,
    next_leading: Option<Instant>,
    closed: bool,
}

struct ScheduleState<T> {
    pending: Mutex<Pending<T>>,
    changed: Notify,
}

struct ScheduleGuard<T>(Arc<ScheduleState<T>>);
impl<T> Drop for ScheduleGuard<T> {
    fn drop(&mut self) {
        let discarded = {
            let mut pending = self.0.pending.lock().expect("timer state");
            pending.closed = true;
            (
                std::mem::take(&mut pending.leading),
                pending.trailing.take(),
            )
        };
        drop(discarded);
    }
}

impl<T> Scheduled<T> {
    /// 按当前调度窗口记录参数并安排回调。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn call(&self, args: T) -> bool {
        if self.task.is_finished() || self.cancellation.is_sealed() {
            return false;
        }
        let now = Instant::now();
        let Some(next_deadline) = now.checked_add(self.delay) else {
            return false;
        };
        let args = Arc::new(args);
        let discarded = {
            let mut pending = self.state.pending.lock().expect("timer state");
            if pending.closed {
                return false;
            }
            if self.throttle && pending.next_leading.is_none_or(|deadline| deadline <= now) {
                // A slow callback must not erase the previous window's
                // already-due trailing call when a new window starts.
                if let Some(trailing) = pending.trailing.take() {
                    pending.leading.push_back(trailing);
                }
                pending.leading.push_back(args);
                pending.next_leading = Some(next_deadline);
                pending.deadline = None;
                None
            } else if self.throttle && self.no_trailing {
                Some(args)
            } else {
                pending.deadline = Some(if self.throttle {
                    pending.next_leading.expect("leading call")
                } else {
                    next_deadline
                });
                pending.trailing.replace(args)
            }
        };
        // Argument destructors may run arbitrary user code; never run them under the state lock.
        drop(discarded);
        self.state.changed.notify_one();
        true
    }
    /// 取消尚待执行的调度并等待清理。
    pub async fn dispose(&self) -> Result<(), crate::CleanupFailure> {
        self.task.dispose().await
    }
}
