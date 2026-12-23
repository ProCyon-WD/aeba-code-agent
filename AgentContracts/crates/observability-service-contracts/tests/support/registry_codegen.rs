//! 从 `contracts/registry/{metrics,attributes}.json` 生成 `src/registry/generated.rs`。
//!
//! 注册表是唯一来源。读取只接受约定的字段；登记不合法时返回错误并指明条目，不猜。
//! 同样的注册表总是得到同样的文本。

use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

const METRICS_FILE: &str = "metrics.json";
const ATTRIBUTES_FILE: &str = "attributes.json";
const METRIC_FIELDS: [&str; 7] = [
    "name",
    "kind",
    "number",
    "unit",
    "description",
    "dimensions",
    "source",
];
const ATTRIBUTE_FIELDS: [&str; 5] = ["name", "usage", "type", "values", "description"];
/// 每种仪表类型允许的数值类型。
const KIND_NUMBERS: [(&str, &[&str]); 3] = [
    ("counter", &["u64"]),
    ("observable_gauge", &["u64", "i64", "f64"]),
    ("observable_up_down_counter", &["i64"]),
];
const USAGES: [&str; 3] = ["dimension", "detail", "local_only"];
/// 维度取值越界时使用的保留值，属性不得登记它。
pub const OTHER_VALUE: &str = "other";

/// 一份注册表：指标文件的版本与全部指标，以及属性文件的版本与全部属性。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    /// `metrics.json` 的版本。
    pub version: String,
    /// 全部指标登记，顺序与文件一致。
    pub metrics: Vec<MetricSpec>,
    /// `attributes.json` 的版本。
    pub attributes_version: String,
    /// 全部属性登记，顺序与文件一致。
    pub attributes: Vec<AttributeSpec>,
}

/// 一条指标登记。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricSpec {
    /// 指标名。
    pub name: String,
    /// 仪表类型。
    pub kind: String,
    /// 数值类型。
    pub number: String,
    /// 单位。
    pub unit: String,
    /// 含义。
    pub description: String,
    /// 可用作维度的属性名。
    pub dimensions: Vec<String>,
    /// 要求观测这项指标的规格。
    pub source: String,
}

/// 一条属性登记。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSpec {
    /// 属性名。
    pub name: String,
    /// 用途：`dimension`、`detail` 或 `local_only`。
    pub usage: String,
    /// 登记的取值范围。
    pub values: Vec<String>,
    /// 含义。
    pub description: String,
}

/// 读取一个目录下的 `metrics.json` 与 `attributes.json`。
pub fn load(dir: &Path) -> Result<Registry, String> {
    let metrics = std::fs::read_to_string(dir.join(METRICS_FILE))
        .map_err(|error| format!("{METRICS_FILE}: {error}"))?;
    let attributes = std::fs::read_to_string(dir.join(ATTRIBUTES_FILE))
        .map_err(|error| format!("{ATTRIBUTES_FILE}: {error}"))?;
    load_files(&metrics, &attributes)
}

/// 从两个文件的文本读取一份注册表。
pub fn load_files(metrics_json: &str, attributes_json: &str) -> Result<Registry, String> {
    let metrics: Value =
        serde_json::from_str(metrics_json).map_err(|error| format!("{METRICS_FILE}: {error}"))?;
    let attributes: Value = serde_json::from_str(attributes_json)
        .map_err(|error| format!("{ATTRIBUTES_FILE}: {error}"))?;
    let version = read_version(&metrics, METRICS_FILE)?;
    let attributes_version = read_version(&attributes, ATTRIBUTES_FILE)?;
    let metrics = entries(&metrics, "metrics", METRICS_FILE)?
        .iter()
        .map(|entry| {
            let fields = fields(entry, &METRIC_FIELDS, METRICS_FILE)?;
            Ok(MetricSpec {
                name: text(&fields, "name", METRICS_FILE)?.to_owned(),
                kind: text(&fields, "kind", METRICS_FILE)?.to_owned(),
                number: text(&fields, "number", METRICS_FILE)?.to_owned(),
                unit: unit(&fields)?,
                description: text(&fields, "description", METRICS_FILE)?.to_owned(),
                dimensions: texts(&fields, "dimensions", METRICS_FILE)?,
                source: text(&fields, "source", METRICS_FILE)?.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let attributes = entries(&attributes, "attributes", ATTRIBUTES_FILE)?
        .iter()
        .map(|entry| {
            let fields = fields(entry, &ATTRIBUTE_FIELDS, ATTRIBUTES_FILE)?;
            match text(&fields, "type", ATTRIBUTES_FILE)? {
                "enum" => {}
                other => {
                    return Err(format!(
                        "{ATTRIBUTES_FILE}: attribute {} has unsupported type {other}",
                        text(&fields, "name", ATTRIBUTES_FILE)?
                    ));
                }
            }
            Ok(AttributeSpec {
                name: text(&fields, "name", ATTRIBUTES_FILE)?.to_owned(),
                usage: text(&fields, "usage", ATTRIBUTES_FILE)?.to_owned(),
                values: texts(&fields, "values", ATTRIBUTES_FILE)?,
                description: text(&fields, "description", ATTRIBUTES_FILE)?.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Registry {
        version,
        metrics,
        attributes_version,
        attributes,
    })
}

/// 校验注册表；每条错误都指明出问题的条目。
pub fn validate(registry: &Registry) -> Result<(), String> {
    if registry.version != registry.attributes_version {
        return Err(format!(
            "{METRICS_FILE} version {} differs from {ATTRIBUTES_FILE} version {}",
            registry.version, registry.attributes_version
        ));
    }
    let mut names = BTreeSet::new();
    for metric in &registry.metrics {
        if !names.insert(metric.name.as_str()) {
            return Err(format!(
                "{METRICS_FILE}: duplicate metric name {}",
                metric.name
            ));
        }
        if !is_metric_name(&metric.name) {
            return Err(format!(
                "{METRICS_FILE}: metric name {} does not match the naming rule",
                metric.name
            ));
        }
        if !KIND_NUMBERS.iter().any(|(kind, numbers)| {
            *kind == metric.kind && numbers.contains(&metric.number.as_str())
        }) {
            return Err(format!(
                "{METRICS_FILE}: metric {} combines kind {} with number {}",
                metric.name, metric.kind, metric.number
            ));
        }
        for dimension in &metric.dimensions {
            match registry.attributes.iter().find(|a| &a.name == dimension) {
                None => {
                    return Err(format!(
                        "{METRICS_FILE}: metric {} references unknown attribute {dimension}",
                        metric.name
                    ));
                }
                Some(attribute) if attribute.usage != "dimension" => {
                    return Err(format!(
                        "{METRICS_FILE}: metric {} uses attribute {dimension} as a dimension, but it is registered as {}",
                        metric.name, attribute.usage
                    ));
                }
                Some(_) => {}
            }
        }
    }
    let mut names = BTreeSet::new();
    for attribute in &registry.attributes {
        if !names.insert(attribute.name.as_str()) {
            return Err(format!(
                "{ATTRIBUTES_FILE}: duplicate attribute name {}",
                attribute.name
            ));
        }
        if !USAGES.contains(&attribute.usage.as_str()) {
            return Err(format!(
                "{ATTRIBUTES_FILE}: attribute {} has unknown usage {}",
                attribute.name, attribute.usage
            ));
        }
        if attribute.values.is_empty() {
            return Err(format!(
                "{ATTRIBUTES_FILE}: attribute {} has no enum value",
                attribute.name
            ));
        }
        let mut values = BTreeSet::new();
        for value in &attribute.values {
            if value == OTHER_VALUE {
                return Err(format!(
                    "{ATTRIBUTES_FILE}: attribute {} declares the reserved value {OTHER_VALUE}",
                    attribute.name
                ));
            }
            if !values.insert(value.as_str()) {
                return Err(format!(
                    "{ATTRIBUTES_FILE}: attribute {} repeats enum value {value}",
                    attribute.name
                ));
            }
        }
    }
    Ok(())
}

/// 校验并渲染 `src/registry/generated.rs` 的全文。
///
/// 渲染结果经 rustfmt 整理后再输出，使生成物同时满足逐字节核对与 `cargo fmt --check`：
/// 条目增多后，固定形式的列表会超出 rustfmt 的行宽而被改写。
pub fn generate(registry: &Registry) -> Result<String, String> {
    validate(registry)?;
    rustfmt(&render(registry))
}

fn rustfmt(source: &str) -> Result<String, String> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("rustfmt could not be started: {error}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(source.as_bytes())
            .map_err(|error| format!("rustfmt input failed: {error}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("rustfmt did not finish: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "rustfmt rejected the generated registry: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout)
        .map_err(|error| format!("rustfmt output is not UTF-8: {error}"))
}

/// 比对登记的生成物与期望文本。git 的换行转换会把工作区文件变成 CRLF，
/// 比较前把两侧行尾统一为 LF。
pub fn check_generated(actual: &str, expected: &str) -> Result<(), String> {
    if normalize(actual) == normalize(expected) {
        Ok(())
    } else {
        Err(
            "src/registry/generated.rs differs from contracts/registry; regenerate it with OBSERVABILITY_REGISTRY_WRITE=1"
                .to_owned(),
        )
    }
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn read_version(root: &Value, file: &str) -> Result<String, String> {
    let version = root
        .get("version")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{file}: version must be a string"))?;
    let mut parts = version.split('.');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(major), Some(minor), None)
            if !major.is_empty()
                && !minor.is_empty()
                && major
                    .bytes()
                    .chain(minor.bytes())
                    .all(|b| b.is_ascii_digit()) =>
        {
            Ok(version.to_owned())
        }
        _ => Err(format!(
            "{file}: version must be <major>.<minor>, got {version}"
        )),
    }
}

fn entries<'a>(root: &'a Value, key: &str, file: &str) -> Result<&'a [Value], String> {
    let map = root
        .as_object()
        .ok_or_else(|| format!("{file}: top level must be an object"))?;
    for field in map.keys() {
        if field != "version" && field != key {
            return Err(format!("{file}: unknown field {field}"));
        }
    }
    root.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("{file}: {key} must be an array"))
}

fn fields<'a>(
    entry: &'a Value,
    names: &[&'static str],
    file: &str,
) -> Result<BTreeMap<&'static str, &'a Value>, String> {
    let map = entry
        .as_object()
        .ok_or_else(|| format!("{file}: entries must be objects"))?;
    for name in map.keys() {
        if !names.contains(&name.as_str()) {
            return Err(format!("{file}: unknown field {name}"));
        }
    }
    let mut fields = BTreeMap::new();
    for name in names {
        let value = map
            .get(*name)
            .ok_or_else(|| format!("{file}: missing field {name}"))?;
        fields.insert(*name, value);
    }
    Ok(fields)
}

fn text<'a>(
    fields: &BTreeMap<&'static str, &'a Value>,
    name: &str,
    file: &str,
) -> Result<&'a str, String> {
    let text = fields
        .get(name)
        .and_then(|value| value.as_str())
        .ok_or_else(|| format!("{file}: {name} must be a string"))?;
    if text.is_empty() {
        return Err(format!("{file}: {name} must not be empty"));
    }
    Ok(text)
}

fn unit(fields: &BTreeMap<&'static str, &Value>) -> Result<String, String> {
    let unit = fields
        .get("unit")
        .and_then(|value| value.as_str())
        .ok_or_else(|| format!("{METRICS_FILE}: unit must be a string"))?;
    Ok(unit.to_owned())
}

fn texts(
    fields: &BTreeMap<&'static str, &Value>,
    name: &str,
    file: &str,
) -> Result<Vec<String>, String> {
    let list = fields
        .get(name)
        .and_then(|value| value.as_array())
        .ok_or_else(|| format!("{file}: {name} must be an array"))?;
    list.iter()
        .map(|value| {
            value
                .as_str()
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("{file}: {name} entries must be non-empty strings"))
        })
        .collect()
}

fn is_metric_name(name: &str) -> bool {
    name.split('.').all(|segment| {
        let mut bytes = segment.bytes();
        matches!(bytes.next(), Some(first) if first.is_ascii_lowercase())
            && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })
}

/// 标识的变体名：条目名按点与下划线拆段后转为大驼峰。
pub fn variant_name(name: &str) -> String {
    let mut variant = String::new();
    for segment in name.split(['.', '_']) {
        let mut chars = segment.chars();
        if let Some(first) = chars.next() {
            variant.extend(first.to_uppercase());
            variant.push_str(chars.as_str());
        }
    }
    variant
}

fn kind(kind: &str) -> &'static str {
    match kind {
        "counter" => "Counter",
        "observable_gauge" => "ObservableGauge",
        _ => "ObservableUpDownCounter",
    }
}

fn number(number: &str) -> &'static str {
    match number {
        "u64" => "U64",
        "i64" => "I64",
        _ => "F64",
    }
}

fn usage(usage: &str) -> &'static str {
    match usage {
        "dimension" => "Dimension",
        "detail" => "Detail",
        _ => "LocalOnly",
    }
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_default()
}

fn render(registry: &Registry) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// @generated 由 tests/support/registry_codegen.rs 从 contracts/registry 生成，勿手改。"
    );
    let _ = writeln!(
        out,
        "// 改注册表后重新生成：OBSERVABILITY_REGISTRY_WRITE=1 cargo test -p observability-service-contracts --test registry"
    );
    let _ = writeln!(out);
    let imports = if registry.attributes.is_empty() {
        "AttributeDefinition, InstrumentKind, MetricDefinition, NumberType"
    } else {
        "AttributeDefinition, AttributeUsage, InstrumentKind, MetricDefinition, NumberType"
    };
    let _ = writeln!(out, "use super::{{{imports}}};");
    let _ = writeln!(out);
    let _ = writeln!(out, "/// 契约注册表的版本，格式为「主版本.次版本」。");
    let _ = writeln!(
        out,
        "pub const REGISTRY_VERSION: &str = {};",
        quoted(&registry.version)
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "/// 维度取值越界时使用的保留值。");
    let _ = writeln!(
        out,
        "pub const OTHER_DIMENSION_VALUE: &str = {};",
        quoted(OTHER_VALUE)
    );
    let _ = writeln!(out);
    render_metric_id(&mut out, registry);
    render_attribute_id(&mut out, registry);
    let _ = writeln!(out, "/// 内核层已登记的全部属性定义，顺序与注册表一致。");
    if registry.attributes.is_empty() {
        let _ = writeln!(out, "pub static ATTRIBUTES: &[AttributeDefinition] = &[];");
    }
    if !registry.attributes.is_empty() {
        let _ = writeln!(out, "pub static ATTRIBUTES: &[AttributeDefinition] = &[");
        for attribute in &registry.attributes {
            let _ = writeln!(out, "    AttributeDefinition {{");
            let _ = writeln!(out, "        name: {},", quoted(&attribute.name));
            let _ = writeln!(
                out,
                "        usage: AttributeUsage::{},",
                usage(&attribute.usage)
            );
            let _ = writeln!(out, "        values: &[");
            for value in &attribute.values {
                let _ = writeln!(out, "            {},", quoted(value));
            }
            let _ = writeln!(out, "        ],");
            let _ = writeln!(
                out,
                "        description: {},",
                quoted(&attribute.description)
            );
            let _ = writeln!(out, "    }},");
        }
        let _ = writeln!(out, "];");
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "/// 内核层已登记的全部指标定义，顺序与注册表一致。");
    let _ = writeln!(out, "pub static METRICS: &[MetricDefinition] = &[");
    for metric in &registry.metrics {
        let _ = writeln!(out, "    MetricDefinition {{");
        let _ = writeln!(out, "        name: {},", quoted(&metric.name));
        let _ = writeln!(out, "        kind: InstrumentKind::{},", kind(&metric.kind));
        let _ = writeln!(
            out,
            "        number: NumberType::{},",
            number(&metric.number)
        );
        let _ = writeln!(out, "        unit: {},", quoted(&metric.unit));
        let _ = writeln!(out, "        description: {},", quoted(&metric.description));
        if metric.dimensions.is_empty() {
            let _ = writeln!(out, "        dimensions: &[],");
        } else {
            let _ = writeln!(out, "        dimensions: &[");
            for name in &metric.dimensions {
                let attribute = registry
                    .attributes
                    .iter()
                    .find(|attribute| &attribute.name == name)
                    .unwrap_or_else(|| panic!("validated dimension"));
                let _ = writeln!(out, "            AttributeDefinition {{");
                let _ = writeln!(out, "                name: {},", quoted(&attribute.name));
                let _ = writeln!(
                    out,
                    "                usage: AttributeUsage::{},",
                    usage(&attribute.usage)
                );
                let _ = writeln!(out, "                values: &[");
                for value in &attribute.values {
                    let _ = writeln!(out, "                    {},", quoted(value));
                }
                let _ = writeln!(out, "                ],");
                let _ = writeln!(
                    out,
                    "                description: {},",
                    quoted(&attribute.description)
                );
                let _ = writeln!(out, "            }},");
            }
            let _ = writeln!(out, "        ],");
        }
        let _ = writeln!(out, "    }},");
    }
    let _ = writeln!(out, "];");
    out
}

fn render_metric_id(out: &mut String, registry: &Registry) {
    let _ = writeln!(out, "/// 内核层已登记的指标标识；登记项只增。");
    let _ = writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]");
    let _ = writeln!(out, "#[non_exhaustive]");
    let _ = writeln!(out, "pub enum MetricId {{");
    for metric in &registry.metrics {
        let _ = writeln!(out, "    /// 指标 `{}`。", metric.name);
        let _ = writeln!(out, "    {},", variant_name(&metric.name));
    }
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    let _ = writeln!(out, "impl MetricId {{");
    let _ = writeln!(out, "    /// 全部指标标识，顺序与注册表一致。");
    let _ = write!(out, "    pub const ALL: &'static [Self] = &[");
    for (index, metric) in registry.metrics.iter().enumerate() {
        if index > 0 {
            let _ = write!(out, ", ");
        }
        let _ = write!(out, "Self::{}", variant_name(&metric.name));
    }
    let _ = writeln!(out, "];");
    let _ = writeln!(out);
    let _ = writeln!(out, "    /// 该标识对应的指标定义。");
    let _ = writeln!(
        out,
        "    pub const fn definition(self) -> &'static MetricDefinition {{"
    );
    let _ = writeln!(out, "        match self {{");
    for (index, metric) in registry.metrics.iter().enumerate() {
        let _ = writeln!(
            out,
            "            Self::{} => &METRICS[{index}],",
            variant_name(&metric.name)
        );
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    /// 该标识对应的已登记名称。");
    let _ = writeln!(out, "    pub const fn name(self) -> &'static str {{");
    let _ = writeln!(out, "        self.definition().name");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "}}");
}

fn render_attribute_id(out: &mut String, registry: &Registry) {
    let _ = writeln!(out);
    let _ = writeln!(out, "/// 内核层已登记的属性标识；登记项只增。");
    let _ = writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]");
    let _ = writeln!(out, "#[non_exhaustive]");
    if registry.attributes.is_empty() {
        let _ = writeln!(out, "pub enum AttributeId {{}}");
    } else {
        let _ = writeln!(out, "pub enum AttributeId {{");
        for attribute in &registry.attributes {
            let _ = writeln!(out, "    /// 属性 `{}`。", attribute.name);
            let _ = writeln!(out, "    {},", variant_name(&attribute.name));
        }
        let _ = writeln!(out, "}}");
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "impl AttributeId {{");
    let _ = writeln!(out, "    /// 全部属性标识，顺序与注册表一致。");
    let _ = write!(out, "    pub const ALL: &'static [Self] = &[");
    for (index, attribute) in registry.attributes.iter().enumerate() {
        if index > 0 {
            let _ = write!(out, ", ");
        }
        let _ = write!(out, "Self::{}", variant_name(&attribute.name));
    }
    let _ = writeln!(out, "];");
    let _ = writeln!(out);
    let _ = writeln!(out, "    /// 该标识对应的属性定义。");
    let _ = writeln!(
        out,
        "    pub const fn definition(self) -> &'static AttributeDefinition {{"
    );
    if registry.attributes.is_empty() {
        let _ = writeln!(out, "        match self {{}}");
    } else {
        let _ = writeln!(out, "        match self {{");
        for (index, attribute) in registry.attributes.iter().enumerate() {
            let _ = writeln!(
                out,
                "            Self::{} => &ATTRIBUTES[{index}],",
                variant_name(&attribute.name)
            );
        }
        let _ = writeln!(out, "        }}");
    }
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    /// 该标识对应的已登记名称。");
    let _ = writeln!(out, "    pub const fn name(self) -> &'static str {{");
    let _ = writeln!(out, "        self.definition().name");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
}
