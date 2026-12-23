// @generated 由 tests/support/registry_codegen.rs 从 contracts/registry 生成，勿手改。
// 改注册表后重新生成：OBSERVABILITY_REGISTRY_WRITE=1 cargo test -p observability-service-contracts --test registry

use super::{AttributeDefinition, AttributeUsage, InstrumentKind, MetricDefinition, NumberType};

/// 契约注册表的版本，格式为「主版本.次版本」。
pub const REGISTRY_VERSION: &str = "1.1";

/// 维度取值越界时使用的保留值。
pub const OTHER_DIMENSION_VALUE: &str = "other";

/// 内核层已登记的指标标识；登记项只增。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MetricId {
    /// 指标 `obs.subscriber.error`。
    ObsSubscriberError,
    /// 指标 `obs.schema.violation`。
    ObsSchemaViolation,
    /// 指标 `codeagent.process.memory.bytes`。
    CodeagentProcessMemoryBytes,
    /// 指标 `codeagent.process.sessions.active`。
    CodeagentProcessSessionsActive,
    /// 指标 `codeagent.process.memory.page_faults`。
    CodeagentProcessMemoryPageFaults,
    /// 指标 `codeagent.process.memory.lifecycle.bytes`。
    CodeagentProcessMemoryLifecycleBytes,
    /// 指标 `codeagent.process.sessions.lifecycle.active`。
    CodeagentProcessSessionsLifecycleActive,
    /// 指标 `codeagent.process.memory.lifecycle.page_faults`。
    CodeagentProcessMemoryLifecyclePageFaults,
    /// 指标 `codeagent.process.uptime.seconds`。
    CodeagentProcessUptimeSeconds,
}

impl MetricId {
    /// 全部指标标识，顺序与注册表一致。
    pub const ALL: &'static [Self] = &[
        Self::ObsSubscriberError,
        Self::ObsSchemaViolation,
        Self::CodeagentProcessMemoryBytes,
        Self::CodeagentProcessSessionsActive,
        Self::CodeagentProcessMemoryPageFaults,
        Self::CodeagentProcessMemoryLifecycleBytes,
        Self::CodeagentProcessSessionsLifecycleActive,
        Self::CodeagentProcessMemoryLifecyclePageFaults,
        Self::CodeagentProcessUptimeSeconds,
    ];

    /// 该标识对应的指标定义。
    pub const fn definition(self) -> &'static MetricDefinition {
        match self {
            Self::ObsSubscriberError => &METRICS[0],
            Self::ObsSchemaViolation => &METRICS[1],
            Self::CodeagentProcessMemoryBytes => &METRICS[2],
            Self::CodeagentProcessSessionsActive => &METRICS[3],
            Self::CodeagentProcessMemoryPageFaults => &METRICS[4],
            Self::CodeagentProcessMemoryLifecycleBytes => &METRICS[5],
            Self::CodeagentProcessSessionsLifecycleActive => &METRICS[6],
            Self::CodeagentProcessMemoryLifecyclePageFaults => &METRICS[7],
            Self::CodeagentProcessUptimeSeconds => &METRICS[8],
        }
    }

    /// 该标识对应的已登记名称。
    pub const fn name(self) -> &'static str {
        self.definition().name
    }
}

/// 内核层已登记的属性标识；登记项只增。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AttributeId {
    /// 属性 `memory_type`。
    MemoryType,
    /// 属性 `runtime`。
    Runtime,
    /// 属性 `role`。
    Role,
    /// 属性 `trigger`。
    Trigger,
}

impl AttributeId {
    /// 全部属性标识，顺序与注册表一致。
    pub const ALL: &'static [Self] = &[Self::MemoryType, Self::Runtime, Self::Role, Self::Trigger];

    /// 该标识对应的属性定义。
    pub const fn definition(self) -> &'static AttributeDefinition {
        match self {
            Self::MemoryType => &ATTRIBUTES[0],
            Self::Runtime => &ATTRIBUTES[1],
            Self::Role => &ATTRIBUTES[2],
            Self::Trigger => &ATTRIBUTES[3],
        }
    }

    /// 该标识对应的已登记名称。
    pub const fn name(self) -> &'static str {
        self.definition().name
    }
}

/// 内核层已登记的全部属性定义，顺序与注册表一致。
pub static ATTRIBUTES: &[AttributeDefinition] = &[
    AttributeDefinition {
        name: "memory_type",
        usage: AttributeUsage::Dimension,
        values: &["rss", "peak_rss", "virtual"],
        description: "Which process memory counter a data point reports.",
    },
    AttributeDefinition {
        name: "runtime",
        usage: AttributeUsage::Dimension,
        values: &["rust"],
        description: "Runtime engine of the process that produced the data.",
    },
    AttributeDefinition {
        name: "role",
        usage: AttributeUsage::Dimension,
        values: &["server", "headless"],
        description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
    },
    AttributeDefinition {
        name: "trigger",
        usage: AttributeUsage::Dimension,
        values: &["startup", "shutdown"],
        description: "Plugin boundary at which a lifecycle data point was taken.",
    },
];

/// 内核层已登记的全部指标定义，顺序与注册表一致。
pub static METRICS: &[MetricDefinition] = &[
    MetricDefinition {
        name: "obs.subscriber.error",
        kind: InstrumentKind::Counter,
        number: NumberType::U64,
        unit: "{error}",
        description: "Registered current-value callbacks that failed in one collection cycle.",
        dimensions: &[],
    },
    MetricDefinition {
        name: "obs.schema.violation",
        kind: InstrumentKind::Counter,
        number: NumberType::U64,
        unit: "{violation}",
        description: "Data points rejected or folded for breaking registered dimension rules.",
        dimensions: &[],
    },
    MetricDefinition {
        name: "codeagent.process.memory.bytes",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "By",
        description: "Memory of the Core process, split by memory type into resident, peak resident and virtual.",
        dimensions: &[
            AttributeDefinition {
                name: "memory_type",
                usage: AttributeUsage::Dimension,
                values: &["rss", "peak_rss", "virtual"],
                description: "Which process memory counter a data point reports.",
            },
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.sessions.active",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "{session}",
        description: "Number of sessions that are active in the Core process at sampling time.",
        dimensions: &[
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.memory.page_faults",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "{fault}",
        description: "Page faults of the Core process since process start, as one aggregated count.",
        dimensions: &[
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.memory.lifecycle.bytes",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "By",
        description: "Memory of the Core process at a plugin lifecycle boundary, split by memory type.",
        dimensions: &[
            AttributeDefinition {
                name: "memory_type",
                usage: AttributeUsage::Dimension,
                values: &["rss", "peak_rss", "virtual"],
                description: "Which process memory counter a data point reports.",
            },
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
            AttributeDefinition {
                name: "trigger",
                usage: AttributeUsage::Dimension,
                values: &["startup", "shutdown"],
                description: "Plugin boundary at which a lifecycle data point was taken.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.sessions.lifecycle.active",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "{session}",
        description: "Number of active sessions at a plugin lifecycle boundary.",
        dimensions: &[
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
            AttributeDefinition {
                name: "trigger",
                usage: AttributeUsage::Dimension,
                values: &["startup", "shutdown"],
                description: "Plugin boundary at which a lifecycle data point was taken.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.memory.lifecycle.page_faults",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::U64,
        unit: "{fault}",
        description: "Aggregated page faults of the Core process at a plugin lifecycle boundary.",
        dimensions: &[
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
            AttributeDefinition {
                name: "trigger",
                usage: AttributeUsage::Dimension,
                values: &["startup", "shutdown"],
                description: "Plugin boundary at which a lifecycle data point was taken.",
            },
        ],
    },
    MetricDefinition {
        name: "codeagent.process.uptime.seconds",
        kind: InstrumentKind::ObservableGauge,
        number: NumberType::F64,
        unit: "s",
        description: "Seconds elapsed from process start to the plugin lifecycle boundary.",
        dimensions: &[
            AttributeDefinition {
                name: "runtime",
                usage: AttributeUsage::Dimension,
                values: &["rust"],
                description: "Runtime engine of the process that produced the data.",
            },
            AttributeDefinition {
                name: "role",
                usage: AttributeUsage::Dimension,
                values: &["server", "headless"],
                description: "How the Core process was launched: a resident backend or a one-shot non-interactive CLI run.",
            },
            AttributeDefinition {
                name: "trigger",
                usage: AttributeUsage::Dimension,
                values: &["startup", "shutdown"],
                description: "Plugin boundary at which a lifecycle data point was taken.",
            },
        ],
    },
];
