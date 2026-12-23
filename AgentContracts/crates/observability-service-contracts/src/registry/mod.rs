//! 契约注册表的指标子集：定义类型、生成物与查找函数。
//!
//! `contracts/registry/metrics.json` 与 `contracts/registry/attributes.json` 是唯一来源；
//! [`generated`] 由契约 crate 测试内的生成器生成并逐字节核对，不手改。

pub mod generated;
pub use generated::{AttributeId, MetricId, OTHER_DIMENSION_VALUE, REGISTRY_VERSION};

use std::fmt;

/// 指标条目的仪表类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstrumentKind {
    /// 同步计数器，只增不减。
    Counter,
    /// 异步仪表，每个导出周期读取一个当前值。
    ObservableGauge,
    /// 异步仪表，每个导出周期读取一个可增可减的累计值。
    ObservableUpDownCounter,
}

impl fmt::Display for InstrumentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Counter => "counter",
            Self::ObservableGauge => "observable_gauge",
            Self::ObservableUpDownCounter => "observable_up_down_counter",
        })
    }
}

/// 指标条目的数值类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberType {
    /// 无符号 64 位整数。
    U64,
    /// 有符号 64 位整数。
    I64,
    /// 64 位浮点数。
    F64,
}

impl fmt::Display for NumberType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::U64 => "u64",
            Self::I64 => "i64",
            Self::F64 => "f64",
        })
    }
}

/// 属性在导出数据中的用途；只有 [`AttributeUsage::Dimension`] 可被指标条目引用。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttributeUsage {
    /// 可以作为指标的维度。
    Dimension,
    /// 只进操作记录、span 与日志，在指标里只作 exemplar。
    Detail,
    /// 只留在本地，不导出。
    LocalOnly,
}

/// 一条已登记的属性。
#[derive(Debug, PartialEq, Eq)]
pub struct AttributeDefinition {
    /// 属性名。
    pub name: &'static str,
    /// 用途。
    pub usage: AttributeUsage,
    /// 登记的取值范围；取值不在其中时归入保留值 [`OTHER_DIMENSION_VALUE`]。
    pub values: &'static [&'static str],
    /// 含义。
    pub description: &'static str,
}

/// 一条已登记的指标。
#[derive(Debug, PartialEq, Eq)]
pub struct MetricDefinition {
    /// 指标名。
    pub name: &'static str,
    /// 仪表类型。
    pub kind: InstrumentKind,
    /// 数值类型。
    pub number: NumberType,
    /// 单位。
    pub unit: &'static str,
    /// 含义。
    pub description: &'static str,
    /// 可以用作维度的属性定义，顺序与注册表一致。
    pub dimensions: &'static [AttributeDefinition],
}

/// 由标识取得指标定义。
pub const fn metric(id: MetricId) -> &'static MetricDefinition {
    id.definition()
}

/// 由标识取得属性定义。
pub const fn attribute(id: AttributeId) -> &'static AttributeDefinition {
    id.definition()
}
