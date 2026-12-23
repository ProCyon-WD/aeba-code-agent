//! 边界契约 C-B：内核与插件宿主进程（单元）之间的 JSON-RPC 2.0 消息。
//!
//! 通道是拉起时继承给单元的唯一句柄（Unix 为 fd 3），按 NDJSON 分帧，请求、回复与两个方向的通知都走这一条。
//! 契约的唯一来源是仓库的 `contracts/boundary/*.schema.json`；`generated.rs` 由 `tests/support/codegen.rs`
//! 从中生成，`tests/contract.rs` 逐字节核对。信封严格（多出的字段、显式 `null` 的可选字段、
//! 位置数组形式的对象都解码失败），上游 payload 原样透传，开放枚举读到不认识的值时取 schema 里写的
//! 回退值，并按字段路径记录 `enum.unknown_value`（见 [`unknown_enum_values`]）。整数按 JSON Schema 的
//! 取值语义读：`1.0`、`1e0` 与 `1` 是同一个整数，与 TS 一侧 `JSON.parse` 后的读法一致。
//! 读端先用 [`ParsedFrame::parse`] 解析一行，再用 [`ParsedFrame::validate`] 检查信封、字段组合与方向。
//! 方法的参数与结果仍由调用方按方法登记解码。

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

macro_rules! object_only {
    ($name:ident) => {
        crate::object_only!($name, |_| Ok(()));
    };
    ($name:ident, $check:expr) => {
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                $name::serialize(self, serializer)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                crate::object(deserializer, stringify!($name), $check, $name::deserialize)
            }
        }
    };
}
pub(crate) use object_only;

#[rustfmt::skip]
mod generated;

pub use generated::*;

thread_local! {
    /// 正在解码的对象层数，开放枚举只在最外层对象报告。
    static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct Nested;

impl Nested {
    fn enter() -> (Self, bool) {
        let outermost = DEPTH.with(|depth| {
            depth.set(depth.get() + 1);
            depth.get() == 1
        });
        (Self, outermost)
    }
}

impl Drop for Nested {
    fn drop(&mut self) {
        DEPTH.with(|depth| depth.set(depth.get() - 1));
    }
}

/// 对每层对象执行生成的字段检查，再交给 derive 解码。最外层成功后按路径报告开放枚举的未知值。
pub(crate) fn object<'de, D, T>(
    deserializer: D,
    type_name: &'static str,
    check: impl FnOnce(&mut Map<String, Value>) -> Result<(), serde_json::Error>,
    decode: impl FnOnce(Value) -> Result<T, serde_json::Error>,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
{
    let mut map = Map::<String, Value>::deserialize(deserializer)?;
    check(&mut map).map_err(D::Error::custom)?;
    let value = Value::Object(map);
    let (_guard, outermost) = Nested::enter();
    if !outermost {
        return decode(value).map_err(D::Error::custom);
    }
    let unknown = unknown_enum_values(type_name, &value);
    let decoded = decode(value).map_err(D::Error::custom)?;
    for found in unknown {
        tracing::warn!(
            target: "boundary_wire",
            event = "enum.unknown_value",
            r#type = type_name,
            path = %found.path,
            kind = found.kind,
            value = %found.value,
            fallback = found.fallback,
            "unknown enum value replaced by fallback"
        );
    }
    Ok(decoded)
}

/// 在两端可精确表示的范围内按取值识别整数，包含 `1.0` 和 `1e0`。
fn bounded_integer(number: &serde_json::Number, min: i64, max: i64) -> Option<i64> {
    if number.is_f64() {
        let value = number.as_f64()?;
        (value.fract() == 0.0 && value >= min as f64 && value <= max as f64).then_some(value as i64)
    } else {
        number.as_i64().filter(|value| (min..=max).contains(value))
    }
}

pub(crate) fn check_integer(
    value: &mut Value,
    path: &str,
    min: i64,
    max: i64,
) -> Result<(), serde_json::Error> {
    if let Value::Number(number) = value {
        let integer = bounded_integer(number, min, max).ok_or_else(|| {
            serde_json::Error::custom(format!("{path} 须为 {min}..={max} 的整数"))
        })?;
        *number = integer.into();
    }
    Ok(())
}

pub(crate) fn check_string(
    value: &Value,
    is_valid: impl FnOnce(&str) -> bool,
    message: &str,
) -> Result<(), serde_json::Error> {
    match value.as_str() {
        Some(text) if !is_valid(text) => Err(serde_json::Error::custom(message)),
        _ => Ok(()),
    }
}

/// 开放枚举的一个未知值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownValue {
    /// 字段路径，如 `plugins[1].outcome`。
    pub path: String,
    /// 枚举类型名。
    pub kind: &'static str,
    /// 读到的原值。
    pub value: String,
    /// 取用的回退值。
    pub fallback: &'static str,
}

/// 按 schema 列出一个类型的 JSON 值里开放枚举的未知值；解码时据此按路径记录 `enum.unknown_value`。
pub fn unknown_enum_values(type_name: &str, value: &serde_json::Value) -> Vec<UnknownValue> {
    let mut found = Vec::new();
    walk(type_name, value, String::new(), &mut found);
    found
}

fn walk(type_name: &str, value: &serde_json::Value, path: String, found: &mut Vec<UnknownValue>) {
    if let Some((kind, known, fallback)) = OPEN_ENUMS.iter().find(|(name, ..)| *name == type_name) {
        if let Some(raw) = value.as_str().filter(|raw| !known.contains(raw)) {
            found.push(UnknownValue {
                path,
                kind,
                value: raw.to_owned(),
                fallback,
            });
        }
        return;
    }
    for (_, key, target, array) in ENUM_FIELDS.iter().filter(|(owner, ..)| *owner == type_name) {
        let Some(field) = value.get(key) else {
            continue;
        };
        let here = if path.is_empty() {
            (*key).to_owned()
        } else {
            format!("{path}.{key}")
        };
        match (array, field.as_array()) {
            (true, Some(items)) => {
                for (index, item) in items.iter().enumerate() {
                    walk(target, item, format!("{here}[{index}]"), found);
                }
            }
            (false, _) => walk(target, field, here, found),
            (true, None) => {}
        }
    }
}

/// 可选字段出现即有值：显式 `null` 对不可空的类型是错误，对不限类型的字段是值 `null`。
pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// 开放枚举单独解码时读到不认识的值；在对象里解码时由最外层对象按路径报告，这里不重复记录。
pub(crate) fn unknown_value(kind: &'static str, value: &str, fallback: &'static str) {
    if DEPTH.with(std::cell::Cell::get) > 0 {
        return;
    }
    tracing::warn!(
        target: "boundary_wire",
        event = "enum.unknown_value",
        kind,
        value,
        fallback,
        "unknown enum value replaced by fallback"
    );
}

/// 消息方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// 内核发往单元。
    KernelToUnit,
    /// 单元发往内核。
    UnitToKernel,
    /// 两个方向都可发。
    Both,
}

/// 消息种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// 带 `id`、等回复。
    Request,
    /// 不带 `id`、不回复。
    Notification,
}

/// 一个方法的登记项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodSpec {
    /// 方法名。
    pub name: &'static str,
    /// 方向。
    pub direction: Direction,
    /// 种类。
    pub kind: MessageKind,
    /// 对端必须实现；为 false 的方法调用前先查对端握手时声明的方法。
    pub required: bool,
    /// 参数类型名（`contracts/boundary/<名>.schema.json`）；没有参数时为空。
    pub params: Option<&'static str>,
    /// 结果类型名；回复为空对象或通知时为空。
    pub result: Option<&'static str>,
}

/// 一个事件的登记项：`hook/invoke` 的 `event` 或 `event/notify` 的 `type`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventSpec {
    /// 事件名。
    pub name: &'static str,
    /// 承载它的方法。
    pub method: &'static str,
}

/// 按方法名查登记；不认识的方法返回空，调用方不执行并写能力报告。
pub fn method(name: &str) -> Option<&'static MethodSpec> {
    METHODS.iter().find(|spec| spec.name == name)
}

/// 按事件名与承载方法查登记；不认识的事件返回空，调用方不投递并写能力报告。
pub fn event(method: &str, name: &str) -> Option<&'static EventSpec> {
    EVENTS
        .iter()
        .find(|spec| spec.method == method && spec.name == name)
}

/// 一帧按字段组合判出的形状。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame<'a> {
    /// 有 `method` 与 `id`。
    Request {
        /// 配对编号。
        id: u64,
        /// 方法名。
        method: &'a str,
    },
    /// 有 `method`、没有 `id`。
    Notification {
        /// 方法名。
        method: &'a str,
    },
    /// 有 `id`、没有 `method`，`result` 与 `error` 恰好一个。
    Reply {
        /// 配对编号。
        id: u64,
    },
    /// `id` 为 `null`、没有 `method`、只带 `error`：对端无法确定配对编号时的错误回复，读端记录后丢弃。
    UnpairedError,
}

/// 帧检查不通过的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameViolation {
    /// 版本、字段组合或 `id` 范围不合法，记为 `INVALID_REQUEST`。
    Invalid(&'static str),
    /// 方法不在登记里；请求回 `METHOD_NOT_FOUND`，通知丢弃。
    UnknownMethod,
    /// 方法登记的方向或种类与这一帧不符；请求回 `INVALID_REQUEST`，通知丢弃。
    Misrouted,
}

/// 解码失败时可安全识别的帧类别。仅用于决定如何处理失败帧。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    /// 有 `method` 与 `id` 字段，无回复字段。
    Request,
    /// 有 `method`，无 `id` 与回复字段。
    Notification,
    /// 有 `result` 或 `error`，无 `method` 字段。
    Reply,
    /// 无法确定类别，例如信封含重复字段，或者同时带 `method` 和 `result`。
    Unknown,
}

/// 超限帧最多检查的前缀字节数。读端只需保留这些字节，其余丢弃到换行。
pub const MAX_FRAME_HEADER_BYTES: usize = 4096;

/// 按普通帧的路由规则检查超限行的有界前缀，返回帧类别和安全整数 id。
/// 按约定，发送方先写 `jsonrpc` 和 `id`，再写 `method` 或回复字段。
/// 检查顶层字段，不从嵌套值提取 id，不猜测截断的 id，也不能验证未保留的帧尾。
pub fn parse_frame_header(prefix: &[u8]) -> (FrameKind, Option<u64>) {
    frame_header_fields(&prefix[..prefix.len().min(MAX_FRAME_HEADER_BYTES)])
        .map_or((FrameKind::Unknown, None), |fields| routing_hint(&fields))
}

fn frame_header_fields(mut prefix: &[u8]) -> Option<Map<String, Value>> {
    fn trim_start(input: &[u8]) -> &[u8] {
        let start = input
            .iter()
            .position(|byte| !matches!(byte, b' ' | b'\t' | b'\r' | b'\n'));
        start.map_or(&[], |start| &input[start..])
    }

    fn take_value<T: serde::de::DeserializeOwned>(
        prefix: &mut &[u8],
    ) -> Result<Option<T>, serde_json::Error> {
        let mut values = serde_json::Deserializer::from_slice(prefix).into_iter();
        let value = values.next().transpose()?;
        *prefix = &prefix[values.byte_offset()..];
        Ok(value)
    }

    if let Err(error) = std::str::from_utf8(prefix) {
        if error.error_len().is_some() {
            return None;
        }
        prefix = &prefix[..error.valid_up_to()];
    }
    prefix = trim_start(prefix).strip_prefix(b"{")?;
    let mut fields = Map::new();
    if let Some(tail) = trim_start(prefix).strip_prefix(b"}") {
        return trim_start(tail).is_empty().then_some(fields);
    }
    loop {
        let key = match take_value::<String>(&mut prefix) {
            Ok(Some(key)) => key,
            Ok(None) => return Some(fields),
            Err(error) if error.is_eof() => return Some(fields),
            Err(_) => return None,
        };
        if fields.contains_key(&key) {
            return None;
        }
        let Some(value_prefix) = trim_start(prefix).strip_prefix(b":") else {
            return trim_start(prefix).is_empty().then_some(fields);
        };
        prefix = value_prefix;
        let value = match take_value::<Value>(&mut prefix) {
            Ok(Some(value)) if key != "id" || !prefix.is_empty() => value,
            Err(error) if !error.is_eof() => return None,
            _ => {
                fields.insert(key, Value::Null);
                return Some(fields);
            }
        };
        fields.insert(key, value);
        match trim_start(prefix) {
            [b',', tail @ ..] => prefix = tail,
            [b'}', tail @ ..] if trim_start(tail).is_empty() => return Some(fields),
            [] => return Some(fields),
            _ => return None,
        }
    }
}

/// JSON 解析失败。一行无法解析时回 `protocol.parse`，`id` 写 `null`。
#[derive(Debug)]
pub struct FrameParseError(pub serde_json::Error);

impl FrameParseError {
    /// 生成无法配对的 `-32700` 回复。
    pub fn error_reply(&self) -> JsonRpcFrame {
        JsonRpcFrame::error_reply(
            None,
            PARSE_ERROR,
            "帧无法解析为 JSON",
            REASON_PROTOCOL_PARSE,
        )
    }
}

/// JSON 已解析，但信封、字段组合、方法或方向校验失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameDecodeError {
    /// 失败帧的类别。
    pub kind: FrameKind,
    /// 能安全读取的配对编号。只有类别确定且 `id` 在合法范围内才提供。
    pub id: Option<u64>,
    /// 错误数值码。
    pub code: i32,
    /// `error.data.code` 的原因码。
    pub reason: &'static str,
    /// 诊断说明。
    pub message: String,
}

impl FrameDecodeError {
    /// 请求按校验错误回复，带上可配对的 `id`，无法配对时写 `null`。
    /// 无法确定类别的帧回复 `-32600`（`protocol.invalid_request`），`id` 写 `null`。
    /// 回复帧由调用方按有效 `id` 结束匹配的在途请求，无匹配时记录并丢弃。
    /// 通知帧由调用方记录并丢弃。
    pub fn request_error_reply(&self) -> Option<JsonRpcFrame> {
        match self.kind {
            FrameKind::Request => Some(JsonRpcFrame::error_reply(
                self.id,
                self.code,
                &self.message,
                self.reason,
            )),
            FrameKind::Unknown => Some(JsonRpcFrame::error_reply(
                None,
                INVALID_REQUEST,
                &self.message,
                REASON_PROTOCOL_INVALID_REQUEST,
            )),
            FrameKind::Reply | FrameKind::Notification => None,
        }
    }
}

/// 完成 JSON 解析、尚未通过信封校验的一帧。
#[derive(Debug)]
pub struct ParsedFrame {
    value: Value,
    duplicate_field: bool,
}

impl ParsedFrame {
    /// 解析一行 NDJSON，不检查 JSON-RPC 信封。行长度应由调用方在分帧时检查。
    pub fn parse(line: &[u8]) -> Result<Self, FrameParseError> {
        if line
            .iter()
            .copied()
            .find(|byte| !byte.is_ascii_whitespace())
            == Some(b'{')
        {
            use serde::de::{MapAccess, Visitor};

            struct Envelope;

            impl<'de> Visitor<'de> for Envelope {
                type Value = ParsedFrame;

                fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    formatter.write_str("JSON 对象")
                }

                fn visit_map<A: MapAccess<'de>>(
                    self,
                    mut fields: A,
                ) -> Result<ParsedFrame, A::Error> {
                    let mut map = Map::new();
                    let mut duplicate_field = false;
                    while let Some((key, value)) = fields.next_entry()? {
                        duplicate_field |= map.insert(key, value).is_some();
                    }
                    Ok(ParsedFrame {
                        value: Value::Object(map),
                        duplicate_field,
                    })
                }
            }

            let mut parser = serde_json::Deserializer::from_slice(line);
            let frame = parser.deserialize_map(Envelope).map_err(FrameParseError)?;
            parser.end().map_err(FrameParseError)?;
            Ok(frame)
        } else {
            let value = serde_json::from_slice(line).map_err(FrameParseError)?;
            Ok(Self {
                value,
                duplicate_field: false,
            })
        }
    }

    /// 验证信封和入站方向。失败时用 [`FrameDecodeError`] 分派失败处理。
    /// 先检查帧类别和版本取值。信封缺少必填字段或多出字段时返回 `-32602`，
    /// 字段类型、取值或组合不合法时返回 `-32600`。
    pub fn validate(self, travelled: Direction) -> Result<JsonRpcFrame, FrameDecodeError> {
        let (kind, id) = self.routing_hint();
        let error = |code, reason, message| FrameDecodeError {
            kind,
            id,
            code,
            reason,
            message,
        };
        let invalid = |message: &str| {
            error(
                INVALID_REQUEST,
                REASON_PROTOCOL_INVALID_REQUEST,
                message.to_owned(),
            )
        };
        if self.duplicate_field {
            return Err(invalid("信封含重复字段"));
        }
        let Some(map) = self.value.as_object() else {
            return Err(invalid("帧必须为 JSON-RPC 2.0 对象"));
        };
        if kind == FrameKind::Unknown {
            return Err(invalid("无法从信封字段组合确定帧类别"));
        }
        if map
            .get("jsonrpc")
            .is_some_and(|version| version.as_str() != Some("2.0"))
        {
            return Err(invalid("jsonrpc 不是 2.0"));
        }
        if let Some(message) = invalid_envelope_fields(map) {
            return Err(error(
                INVALID_PARAMS,
                REASON_PROTOCOL_INVALID_PARAMS,
                message,
            ));
        }
        let frame: JsonRpcFrame = serde_json::from_value(self.value).map_err(|source| {
            error(
                INVALID_REQUEST,
                REASON_PROTOCOL_INVALID_REQUEST,
                source.to_string(),
            )
        })?;
        frame
            .inbound(travelled)
            .map_err(|violation| match violation {
                FrameViolation::Invalid(message) => invalid(message),
                FrameViolation::Misrouted => invalid("帧的方向或种类与方法登记不符"),
                FrameViolation::UnknownMethod => error(
                    METHOD_NOT_FOUND,
                    REASON_PROTOCOL_METHOD_NOT_FOUND,
                    "方法未登记".to_owned(),
                ),
            })?;
        Ok(frame)
    }

    fn routing_hint(&self) -> (FrameKind, Option<u64>) {
        let Some(map) = self.value.as_object().filter(|_| !self.duplicate_field) else {
            return (FrameKind::Unknown, None);
        };
        routing_hint(map)
    }
}

fn routing_hint(map: &Map<String, Value>) -> (FrameKind, Option<u64>) {
    let has_reply = map.contains_key("result") || map.contains_key("error");
    let kind = match (
        map.contains_key("method"),
        has_reply,
        map.contains_key("id"),
    ) {
        (true, false, true) => FrameKind::Request,
        (true, false, false) => FrameKind::Notification,
        (false, true, _) => FrameKind::Reply,
        _ => return (FrameKind::Unknown, None),
    };
    let id = map
        .get("id")
        .and_then(Value::as_number)
        .and_then(|number| bounded_integer(number, MIN_FRAME_ID as i64, MAX_FRAME_ID as i64))
        .map(|id| id as u64);
    (kind, id)
}

fn invalid_envelope_fields(map: &Map<String, Value>) -> Option<String> {
    if !map.contains_key("jsonrpc") {
        return Some("信封缺少 jsonrpc 字段".to_owned());
    }
    if let Some(field) = map.keys().find(|field| {
        !matches!(
            field.as_str(),
            "jsonrpc" | "id" | "method" | "params" | "result" | "error"
        )
    }) {
        return Some(format!("信封含多余字段 {field}"));
    }
    let error = map.get("error").and_then(Value::as_object)?;
    for field in ["code", "data", "message"] {
        if !error.contains_key(field) {
            return Some(format!("error 缺少 {field} 字段"));
        }
    }
    if let Some(field) = error
        .keys()
        .find(|field| !matches!(field.as_str(), "code" | "message" | "data"))
    {
        return Some(format!("error 含多余字段 {field}"));
    }
    let data = error.get("data").and_then(Value::as_object)?;
    (!data.contains_key("code")).then(|| "error.data 缺少 code 字段".to_owned())
}

impl JsonRpcFrame {
    /// 按字段组合判形状（JSON-RPC 2.0 第 4、5 节）。
    pub fn shape(&self) -> Result<Frame<'_>, FrameViolation> {
        if self.jsonrpc != "2.0" {
            return Err(FrameViolation::Invalid("jsonrpc 不是 2.0"));
        }
        if self
            .id
            .flatten()
            .is_some_and(|id| !(MIN_FRAME_ID..=MAX_FRAME_ID).contains(&id))
        {
            return Err(FrameViolation::Invalid("id 超出范围"));
        }
        match (&self.method, self.id) {
            (Some(method), id) => {
                if self.result.is_some() || self.error.is_some() {
                    return Err(FrameViolation::Invalid("请求或通知带了 result 或 error"));
                }
                match id {
                    Some(Some(id)) => Ok(Frame::Request { id, method }),
                    None => Ok(Frame::Notification { method }),
                    Some(None) => Err(FrameViolation::Invalid("请求的 id 不能为 null")),
                }
            }
            (None, id) => {
                if self.params.is_some() {
                    return Err(FrameViolation::Invalid("回复带了 params"));
                }
                match (id, self.result.is_some(), self.error.is_some()) {
                    (Some(Some(id)), true, false) | (Some(Some(id)), false, true) => {
                        Ok(Frame::Reply { id })
                    }
                    (Some(None), false, true) => Ok(Frame::UnpairedError),
                    _ => Err(FrameViolation::Invalid(
                        "回复的 id 为整数且 result 与 error 恰好一个；无法配对的错误回复 id 为 null",
                    )),
                }
            }
        }
    }

    /// 一个错误回复；`id` 为空时写 `null`（帧不是 JSON 或超限帧头里取不到 `id`）。
    pub fn error_reply(id: Option<u64>, code: i32, message: &str, reason: &str) -> Self {
        Self {
            jsonrpc: "2.0".to_owned(),
            id: Some(id),
            method: None,
            params: None,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.to_owned(),
                data: JsonRpcErrorData {
                    code: reason.to_owned(),
                    limit_bytes: None,
                    read_bytes: None,
                    extra: Map::new(),
                },
            }),
        }
    }

    /// 构造超限帧错误。识别出的请求使用回包，识别出的回复使用本地错误结束在途请求。
    pub fn frame_too_large_reply(id: Option<u64>, limit_bytes: u64, read_bytes: u64) -> Self {
        let mut reply = Self::error_reply(
            id,
            INVALID_REQUEST,
            "超出单帧上限",
            REASON_PROTOCOL_FRAME_TOO_LARGE,
        );
        let data = &mut reply.error.as_mut().expect("错误回复").data;
        data.limit_bytes = Some(limit_bytes);
        data.read_bytes = Some(read_bytes);
        reply
    }

    /// 读端检查：形状合法，请求与通知的方法已登记，且登记的方向含 `travelled`、种类与形状一致。
    pub fn inbound(&self, travelled: Direction) -> Result<Frame<'_>, FrameViolation> {
        let frame = self.shape()?;
        let (name, kind) = match frame {
            Frame::Request { method, .. } => (method, MessageKind::Request),
            Frame::Notification { method } => (method, MessageKind::Notification),
            Frame::Reply { .. } | Frame::UnpairedError => return Ok(frame),
        };
        let spec = method(name).ok_or(FrameViolation::UnknownMethod)?;
        let direction = spec.direction == travelled || spec.direction == Direction::Both;
        if !direction || spec.kind != kind {
            return Err(FrameViolation::Misrouted);
        }
        Ok(frame)
    }
}
