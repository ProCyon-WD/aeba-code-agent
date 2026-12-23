//! 样本类型：周期样本、边界点样本与单项读取错误。计数单位均为字节。

use std::time::SystemTime;

/// 一次周期采集得到的样本；取不到的数据项为空，有缺席时 `incomplete` 为真。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemorySample {
    /// 样本序号，从 1 起按采集顺序递增。
    pub seq: u64,
    /// 采集时刻。
    pub taken_at: SystemTime,
    /// Core 自身进程的内存计数。
    pub self_memory: Option<SelfMemory>,
    /// 宿主机内存水位；宿主机内存采集关闭时为空。
    pub host: Option<HostMemory>,
    /// 当前活跃会话数；来源不可用时为空。
    pub active_sessions: Option<u64>,
    /// 样本本应包含的数据项中是否有缺席。
    pub incomplete: bool,
}

/// 插件激活或退役时采集的边界点样本。
#[derive(Clone, Debug, PartialEq)]
pub struct LifecycleSample {
    /// 采集边界点的触发点。
    pub trigger: LifecycleTrigger,
    /// 采集时刻。
    pub taken_at: SystemTime,
    /// 从进程启动到采集时刻经过的秒数；进程启动时刻不可用时为空。
    pub uptime_seconds: Option<f64>,
    /// Core 自身进程的内存计数。
    pub self_memory: Option<SelfMemory>,
    /// 当前活跃会话数；来源不可用时为空。
    pub active_sessions: Option<u64>,
}

/// 边界点的触发点。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum LifecycleTrigger {
    /// 插件激活。
    Startup,
    /// 插件退役。
    Shutdown,
}

/// Core 自身进程的内存计数与缺页次数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfMemory {
    /// 驻留内存。
    pub resident: u64,
    /// 虚拟内存。
    pub virtual_size: u64,
    /// 进程启动以来的峰值驻留内存；平台不提供时为空。
    pub resident_peak: Option<u64>,
    /// 数据段大小；只供诊断参照。
    pub data: Option<u64>,
    /// 次要缺页次数；平台不区分时为空。
    pub faults_minor: Option<u64>,
    /// 重要缺页次数；平台不区分时为空。
    pub faults_major: Option<u64>,
    /// 缺页次数的汇总值；平台不提供时为空。
    pub faults_total: Option<u64>,
}

/// 宿主机内存与交换空间水位。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostMemory {
    /// 物理内存总量。
    pub total: u64,
    /// 物理内存可用量。
    pub available: u64,
    /// 交换空间总量；平台不提供时为空。
    pub swap_total: Option<u64>,
    /// 交换空间可用量；平台不提供时为空。
    pub swap_free: Option<u64>,
}

/// 时间段查询的范围：包含 `start` 时刻的样本，不包含 `end` 时刻的样本。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SampleRange {
    /// 范围起点（包含）。
    pub start: SystemTime,
    /// 范围终点（不包含）。
    pub end: SystemTime,
}

/// 单个数据项读取失败。文本是固定句子，不含路径或取值。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ReadError {
    /// 系统接口或文件读取失败，或平台不提供该数据项。
    #[error("memory counter is unavailable")]
    Unavailable,
    /// 读到的值无法解析或超出合理范围。
    #[error("memory counter value is invalid")]
    InvalidValue,
}
