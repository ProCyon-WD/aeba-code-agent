//! 转录流式读取的声明：分块方式、读取参数与条目流类型。
//!
//! 契约只声明形状与语义，不提供任何实现：通用实现与各后端的逐段读取都在 Core 侧。
//!
//! 流式读取按**落盘顺序**（追加顺序，即修订升序）读取原始条目，不做链视图重放：`op` 与压缩边界
//! 对消息视图的效果由 `read_events` 负责。大转录的流式读取因此不必把整份文件读进内存，后端按固定
//! 大小的读缓冲与调用方给定的 `chunk` 逐批产出。

use std::pin::Pin;

use futures_core::Stream;

use super::{EntryRecord, EntryType, KvFilter, ReadDirection, ReadRange, TranscriptError};

/// 流式读取的分块方式。
///
/// 流中每一项是一批原始条目（落盘顺序），按下列方式封顶：
/// - [`ReadChunk::Single`]：一项恰好一个条目；
/// - [`ReadChunk::Batch`]：一项最多 `entries` 个条目（末尾可能不足）；
/// - [`ReadChunk::Bytes`]：一项按落盘行累计最多 `bytes` 字节（至少一个条目，单条超过上限时单独成项）；
/// - [`ReadChunk::Full`]：不封顶，一次读完（`Bytes(0)` 等价于不设字节上限）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadChunk {
    /// 每个流项恰好一个条目。
    #[default]
    Single,
    /// 每个流项最多 `entries` 个条目；`0` 按 1 处理。
    Batch(u32),
    /// 每个流项最多 `bytes` 字节的落盘行；`0` 表示不设字节上限（等价于 [`ReadChunk::Full`]）。
    Bytes(u32),
    /// 不分块：把全部条目放在一项里一次交出（供需要完整列表的调用方复用流式读取路径）。
    Full,
}

/// 流式读取参数：按落盘顺序读取原始条目，不做链视图重放。
///
/// 与 [`super::ReadParams`] 的区别：只有逐条可判定的过滤（`select` / `key_values` / 修订区间 /
/// 跳过快照）、条数上限与方向；链视图开关（`keep_dead_branches`、`post_compact_only` 等）需要一个
/// 完整的重放视图，不属于流式读取，因此不在此结构里。
#[derive(Debug, Clone, Default)]
pub struct ReadStreamParams {
    /// 条目类型过滤；`None` 表示不过滤。
    pub select: Option<Vec<EntryType>>,
    /// 字段多键联合匹配；`None` 表示不过滤。
    pub key_values: Option<KvFilter>,
    /// 修订区间（含上下界）；`range.limit` 被忽略，条数上限用 [`Self::limit`]。
    pub range: ReadRange,
    /// 本次流出的条目总数上限，从 `direction` 指定的那一端截取；`None` 表示不限。
    pub limit: Option<u32>,
    /// 读取方向与流出顺序。
    pub direction: ReadDirection,
    /// 为 `true` 时丢弃 `EntryType::FileHistorySnapshot` 条目。
    pub skip_file_history_snapshots: bool,
}

/// 流式读取返回的条目流。
///
/// 每项是一批原始条目（落盘顺序，反向时为逆序）；读取失败以 `Err` 项给出，并在其后结束。
pub type BoxEntryStream<'a> =
    Pin<Box<dyn Stream<Item = Result<Vec<EntryRecord>, TranscriptError>> + Send + 'a>>;
