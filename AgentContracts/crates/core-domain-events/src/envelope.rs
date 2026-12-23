//! 进程内事件的统一外层：标识、类型、可见性、时间、来源、业务载荷和元信息各占固定字段。
//!
//! `EventEnvelope::now` 统一生成按时间有序的标识和当前 UTC 时间；`EventEnvelope::new`
//! 保留给需要传入固定元数据的重放、迁移和测试场景。
//!
//! 各插件通过 Cordis 发布的通知事件都用 `EventEnvelope<P>` 包装 `P`（业务载荷）；waterfall
//! （监听器返回值参与运行的拦截调用）不使用这个外层。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// 事件外层当前的结构版本。
pub const ENVELOPE_VERSION: &str = "v1";

/// 事件属于哪一层：只在进程内使用，还是会转换成对外事件。
///
/// 取值由事件定义决定，同一个事件类型的所有事件相同，发布方不能在发布时改变它。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventVisibility {
    /// 对内事件：只在进程内使用，不出进程，不转换成对外事件。
    #[default]
    Internal,
    /// 对外事件：除了进程内的订阅方，还由映射层转换成对外事件。
    Public,
}

impl EventVisibility {
    /// 序列化后使用的取值。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Public => "public",
        }
    }
}

/// 事件外层的元信息：放标签等非业务数据，不和业务字段混在一起。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMeta {
    /// 字符串键值对标签；没有标签时不输出。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<BTreeMap<String, String>>,
}

impl EventMeta {
    /// 是否没有任何元信息。
    pub fn is_empty(&self) -> bool {
        self.tags.as_ref().is_none_or(|tags| tags.is_empty())
    }
}

/// 进程内事件的统一外层。业务数据只出现在 `properties` 里，外层字段名固定，不随事件变化。
///
/// 约束：
/// - `uuid` 是事件的唯一标识，按时间有序，由发布方在发布时生成，同一个外层不重复使用；
///   它使用 UUID 的字符串格式，唯一性来自毫秒时间戳、进程号和进程内计数器，不依赖随机数。
/// - `timestamp` 是事件产生的时间，RFC 3339 格式的 UTC 时间，精确到毫秒，由发布方在发布时填写。
/// - `source` 是发布事件的插件，由发布方填写。
/// - `visibility` 说明事件属于哪一层，由事件定义决定；没有填写时按对内事件处理，见 [`EventVisibility`]。
/// - `session_id` 和 `workspace` 说明事件属于哪个会话或哪个目录，两者至少填一个；用不到的那个不输出。
/// - `version` 是外层结构和载荷的版本，目前为 v1；反序列化缺少该字段时按 v1 处理。
/// - `meta` 只放标签、耗时等非业务数据；没有内容时不输出。
///
/// waterfall（监听器返回值参与运行的拦截调用）不使用这个外层。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope<P> {
    /// 事件的唯一标识，按时间有序。
    pub uuid: String,
    /// 事件类型。
    #[serde(rename = "type")]
    pub r#type: String,
    /// 事件属于哪一层：对内还是对外。
    #[serde(default)]
    pub visibility: EventVisibility,
    /// 事件产生的时间，RFC 3339 格式的 UTC 时间，精确到毫秒。
    pub timestamp: String,
    /// 发布事件的插件。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// 事件所属的会话；没有填写时不输出。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// 事件所属的目录；没有填写时不输出。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    /// 业务载荷。
    pub properties: P,
    /// 元信息。
    #[serde(default, skip_serializing_if = "EventMeta::is_empty")]
    pub meta: EventMeta,
    /// 外层结构和载荷的版本。
    #[serde(default = "default_version")]
    pub version: String,
}

impl<P> EventEnvelope<P> {
    /// 用给定的标识、类型和时间构造外层，适用于重放、迁移和测试固定元数据的场景。
    pub fn new(
        uuid: impl Into<String>,
        r#type: impl Into<String>,
        timestamp: impl Into<String>,
        properties: P,
    ) -> Self {
        Self {
            uuid: uuid.into(),
            r#type: r#type.into(),
            visibility: EventVisibility::Internal,
            timestamp: timestamp.into(),
            source: None,
            session_id: None,
            workspace: None,
            properties,
            meta: EventMeta::default(),
            version: ENVELOPE_VERSION.to_owned(),
        }
    }

    /// 为一个业务载荷生成新的外层，标识和时间取当前时刻。
    pub fn now(r#type: impl Into<String>, properties: P) -> Self {
        Self::new(now_event_id(), r#type, now_rfc3339(), properties)
    }

    /// 填写事件属于哪一层。取值由事件定义决定，同一个事件类型每次发布都填写相同的值。
    pub fn with_visibility(mut self, visibility: EventVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// 填写发布事件的插件。
    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// 填写事件所属的会话。
    pub fn with_session_id(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    /// 填写事件所属的目录。
    pub fn with_workspace(mut self, workspace: impl Into<String>) -> Self {
        self.workspace = Some(workspace.into());
        self
    }

    /// 附加标签。
    pub fn with_tags(mut self, tags: BTreeMap<String, String>) -> Self {
        self.meta.tags = Some(tags);
        self
    }
}

/// 进程内递增的事件序号；同一毫秒内先后生成的标识靠它区分。
static EVENT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// 生成一个按时间有序的事件标识，写成 UUID 的 36 位字符串格式。
///
/// 布局与 UUIDv7 一致：前 48 位是 Unix 纪元起的毫秒数，随后是版本号 7、12 位进程号、
/// 变体标记 10，其余 62 位是进程内递增的序号。标识不使用随机数，因此只能保证同一台机器上
/// 不重复；同一进程里先后生成的标识按生成顺序递增。
pub fn now_event_id() -> String {
    let ms = unix_ms_now();
    let pid = u64::from(std::process::id() & 0x0FFF);
    let sequence = EVENT_SEQUENCE.fetch_add(1, Ordering::Relaxed) & ((1u64 << 62) - 1);
    let high = (u64::try_from(ms).unwrap_or(u64::MAX) << 16) | (0x7 << 12) | pid;
    let low = (0b10u64 << 62) | sequence;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        high >> 32,
        (high >> 16) & 0xFFFF,
        high & 0xFFFF,
        low >> 48,
        low & 0xFFFF_FFFF_FFFF
    )
}

/// 生成当前时间，格式为精确到毫秒的 RFC 3339 UTC 字符串。
pub fn now_rfc3339() -> String {
    format_rfc3339_ms(unix_ms_now())
}

/// 把 Unix 纪元起的毫秒数格式化为 RFC 3339 的 UTC 时间，精确到毫秒。
pub fn format_rfc3339_ms(unix_ms: u128) -> String {
    const DAY_MS: u128 = 86_400_000;
    let days = unix_ms / DAY_MS;
    let day_ms = unix_ms % DAY_MS;
    // 公历日期的换算：以 400 年为一个纪元，起点取 0000-03-01，使闰日落在纪元的末尾。
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u128::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        day_ms / 3_600_000,
        day_ms / 60_000 % 60,
        day_ms / 1_000 % 60,
        day_ms % 1_000
    )
}

/// 读取当前 Unix 时间，单位为毫秒。
fn unix_ms_now() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|passed| passed.as_millis())
        .unwrap_or(0)
}

fn default_version() -> String {
    ENVELOPE_VERSION.to_owned()
}
