//! 从 `contracts/boundary/*.schema.json` 生成 `src/generated.rs`。
//!
//! schema 是边界契约的唯一来源，这里只认 KT-2 第 6 条的写法：对象写 `additionalProperties`，
//! 上游 payload 标 `x-cordis-layer: upstream`，枚举写 `type: string` + `enum`（开放枚举另写
//! `x-cordis-unknown`），引用只用 `#/$defs/<名>`。遇到其他写法直接报错，不猜。

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

/// 一份契约：索引（`Boundary.schema.json`）与按名字去重后的全部类型。
pub struct Contract {
    pub index: Value,
    pub types: BTreeMap<String, Value>,
}

/// 读入一个目录下的 schema（不进子目录）。
pub fn load(dir: &Path) -> Contract {
    let mut files: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.to_string_lossy().ends_with(".schema.json"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    load_files(&files)
}

/// 从 `(文件名, 内容)` 读入一份契约。每个文件里的 `#/$defs/<名>` 先在本文件内解析，找不到就报错；
/// 之后才按名字合并，同名类型在不同文件里的定义必须一致。
pub fn load_files(files: &[(String, String)]) -> Contract {
    let mut index = None;
    let mut types = BTreeMap::new();
    for (file, text) in files {
        let name = file.trim_end_matches(".schema.json").to_owned();
        let mut document: Value =
            serde_json::from_str(text).unwrap_or_else(|error| panic!("{file}: {error}"));
        if name == "Boundary" {
            index = Some(document);
            continue;
        }
        let defs: Vec<String> = document
            .get("$defs")
            .and_then(Value::as_object)
            .map(|defs| defs.keys().cloned().collect())
            .unwrap_or_default();
        local_refs(file, &document, &defs);
        let object = document.as_object_mut().expect("schema 顶层是对象");
        if let Some(Value::Object(defs)) = object.remove("$defs") {
            for (def, schema) in defs {
                insert(&mut types, def, schema);
            }
        }
        for key in ["$schema", "$id", "title"] {
            object.remove(key);
        }
        insert(&mut types, name, document);
    }
    Contract {
        index: index.expect("缺少 Boundary.schema.json"),
        types,
    }
}

fn local_refs(file: &str, schema: &Value, defs: &[String]) {
    match schema {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
                let target = reference.strip_prefix("#/$defs/").unwrap_or(reference);
                assert!(
                    defs.iter().any(|def| def == target),
                    "{file}：引用 {reference} 在本文件的 $defs 里找不到"
                );
            }
            map.values().for_each(|value| local_refs(file, value, defs));
        }
        Value::Array(list) => list.iter().for_each(|value| local_refs(file, value, defs)),
        _ => {}
    }
}

fn insert(types: &mut BTreeMap<String, Value>, name: String, schema: Value) {
    if let Some(existing) = types.get(&name) {
        assert_eq!(existing, &schema, "类型 {name} 在不同文件里的定义不一致");
        return;
    }
    types.insert(name, schema);
}

/// 生成 `src/generated.rs` 的全文。
pub fn generate(contract: &Contract) -> String {
    keywords(
        "Boundary",
        &contract.index,
        &[
            "$schema",
            "$id",
            "$ref",
            "x-cordis-protocol-version",
            "x-cordis-frame-limit-bytes",
            "x-cordis-methods",
            "x-cordis-events",
            "x-cordis-sdk-methods",
            "x-cordis-capability-reasons",
            "x-cordis-error-codes",
        ],
    );
    assert_eq!(contract.index["$ref"], "JsonRpcFrame.schema.json");
    let mut out = String::new();
    out.push_str(
        "// @generated 由 tests/support/codegen.rs 从 contracts/boundary 生成，勿手改。\n\
         // 改 schema 后重新生成：BOUNDARY_WRITE=1 cargo test -p boundary-wire --test contract\n\n\
         use crate::{Direction, EventSpec, MessageKind, MethodSpec};\n\
         use serde::{Deserialize, Serialize};\n\n",
    );
    constants(&mut out, &contract.index);
    let (id_type, id_min, id_max) = integer(
        "JsonRpcFrame.id",
        &contract.types["JsonRpcFrame"]["properties"]["id"],
    );
    assert_eq!(id_type, "u64", "JsonRpcFrame.id 必须是 uint64");
    writeln!(out, "pub(crate) const MIN_FRAME_ID: u64 = {id_min};").unwrap();
    writeln!(
        out,
        "/// 帧 `id` 的上限（I-JSON 整数范围，两侧都能精确表示）。"
    )
    .unwrap();
    writeln!(out, "pub const MAX_FRAME_ID: u64 = {id_max};\n").unwrap();
    open_enum_tables(&mut out, contract);
    for (name, schema) in &contract.types {
        if schema.get("enum").is_some() {
            enumeration(&mut out, name, schema);
        } else {
            structure(&mut out, name, schema);
        }
    }
    out
}

fn constants(out: &mut String, index: &Value) {
    let version = index["x-cordis-protocol-version"]
        .as_str()
        .expect("协议版本");
    let limit = index["x-cordis-frame-limit-bytes"]
        .as_u64()
        .expect("单帧上限");
    writeln!(
        out,
        "/// 当前边界协议版本；握手时内核给出可接受的版本集合，单元选定其中一个。"
    )
    .unwrap();
    writeln!(out, "pub const PROTOCOL_VERSION: &str = {version:?};\n").unwrap();
    writeln!(
        out,
        "/// 两侧读端按字节计的单帧上限；超限的帧丢到下一个换行继续。"
    )
    .unwrap();
    writeln!(out, "pub const MAX_FRAME_BYTES: usize = {limit};\n").unwrap();

    let methods = index["x-cordis-methods"]
        .as_array()
        .expect("x-cordis-methods");
    for method in methods {
        let name = method["name"].as_str().unwrap();
        writeln!(out, "/// 方法 `{name}`。").unwrap();
        writeln!(out, "pub const {}: &str = {name:?};\n", constant_name(name)).unwrap();
    }
    writeln!(out, "/// 方法登记（`x-cordis-methods`）。").unwrap();
    writeln!(
        out,
        "pub const METHODS: [MethodSpec; {}] = [",
        methods.len()
    )
    .unwrap();
    for method in methods {
        let direction = match method["direction"].as_str().unwrap() {
            "kernel-to-unit" => "KernelToUnit",
            "unit-to-kernel" => "UnitToKernel",
            "both" => "Both",
            other => panic!("未知方向 {other}"),
        };
        let kind = match method["kind"].as_str().unwrap() {
            "request" => "Request",
            "notification" => "Notification",
            other => panic!("未知消息种类 {other}"),
        };
        writeln!(
            out,
            "    MethodSpec {{ name: {}, direction: Direction::{direction}, kind: MessageKind::{kind}, required: {}, params: {}, result: {} }},",
            constant_name(method["name"].as_str().unwrap()),
            method["required"].as_bool().expect("方法登记写 required"),
            optional_str(&method["params"]),
            optional_str(&method["result"]),
        )
        .unwrap();
    }
    writeln!(out, "];\n").unwrap();

    let events = index["x-cordis-events"]
        .as_array()
        .expect("x-cordis-events");
    writeln!(out, "/// 事件登记（`x-cordis-events`）。").unwrap();
    writeln!(out, "pub const EVENTS: [EventSpec; {}] = [", events.len()).unwrap();
    for event in events {
        let method = event["method"].as_str().unwrap();
        assert!(
            methods.iter().any(|m| m["name"] == method),
            "事件 {} 的承载方法 {method} 不在 x-cordis-methods 里",
            event["name"]
        );
        writeln!(
            out,
            "    EventSpec {{ name: {:?}, method: {} }},",
            event["name"].as_str().unwrap(),
            constant_name(method)
        )
        .unwrap();
    }
    writeln!(out, "];\n").unwrap();

    if let Some(entries) = index.get("x-cordis-sdk-methods") {
        let entries = entries.as_array().expect("x-cordis-sdk-methods");
        let mut names = BTreeSet::new();
        for entry in entries {
            let method = entry["name"].as_str().expect("SDK 方法名");
            assert!(names.insert(method), "重复 SDK 方法 {method}");
        }
        writeln!(out, "/// SDK 反向调用方法登记（`x-cordis-sdk-methods`）。").unwrap();
        writeln!(out, "pub const SDK_METHODS: [&str; {}] = [", entries.len()).unwrap();
        for entry in entries {
            writeln!(
                out,
                "    {:?},",
                entry["name"].as_str().expect("SDK 方法名")
            )
            .unwrap();
        }
        writeln!(out, "];\n").unwrap();
    }

    if let Some(entries) = index.get("x-cordis-capability-reasons") {
        let mut names = BTreeSet::new();
        for entry in entries.as_array().expect("x-cordis-capability-reasons") {
            let reason = entry["name"].as_str().expect("能力报告原因码");
            let constant = constant_name(reason);
            assert!(
                names.insert(constant.clone()),
                "重复能力报告原因码 {reason}"
            );
            doc(out, "", entry);
            writeln!(
                out,
                "pub const CAPABILITY_REASON_{constant}: &str = {reason:?};\n"
            )
            .unwrap();
        }
    }

    let codes = index["x-cordis-error-codes"]
        .as_array()
        .expect("x-cordis-error-codes");
    let mut numbers = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut reasons = BTreeSet::new();
    for code in codes {
        let name = constant_name(code["name"].as_str().unwrap());
        let number = i32::try_from(code["code"].as_i64().unwrap()).unwrap();
        assert!(numbers.insert(number), "重复错误码 {number}");
        assert!(names.insert(name.clone()), "重复错误常量 {name}");
        writeln!(out, "/// {}。", code["meaning"].as_str().unwrap()).unwrap();
        writeln!(out, "pub const {name}: i32 = {number};\n").unwrap();
        if let Some(list) = code.get("reasons") {
            for reason in list.as_array().expect("reasons 写字符串数组") {
                let reason = reason.as_str().expect("原因码是字符串");
                assert!(
                    reason.split('.').all(|part| !part.is_empty()
                        && part
                            .bytes()
                            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')),
                    "无效原因码 {reason}"
                );
                let constant = format!("REASON_{}", constant_name(reason));
                assert!(reasons.insert(reason), "重复原因码 {reason}");
                assert!(names.insert(constant.clone()), "重复错误常量 {constant}");
                writeln!(
                    out,
                    "/// `{name}` 的原因码。\npub const {constant}: &str = {reason:?};\n"
                )
                .unwrap();
            }
        }
    }
}

/// 开放枚举与通向它们的字段，供解码后按路径报告未知值（KT-2 第 8 条的 `enum.unknown_value`）。
fn open_enum_tables(out: &mut String, contract: &Contract) {
    let open: Vec<(&String, &Value)> = contract
        .types
        .iter()
        .filter(|(_, schema)| schema.get("x-cordis-unknown").is_some())
        .collect();
    writeln!(out, "/// 开放枚举：类型名、已知值、回退值。").unwrap();
    writeln!(
        out,
        "pub(crate) const OPEN_ENUMS: [(&str, &[&str], &str); {}] = [",
        open.len()
    )
    .unwrap();
    for (name, schema) in &open {
        let values: Vec<String> = schema["enum"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| format!("{:?}", value.as_str().unwrap()))
            .collect();
        writeln!(
            out,
            "    ({name:?}, &[{}], {:?}),",
            values.join(", "),
            schema["x-cordis-unknown"].as_str().unwrap()
        )
        .unwrap();
    }
    writeln!(out, "];\n").unwrap();
    // 字段的目标类型：`$ref` 或数组元素的 `$ref`。
    let mut fields: Vec<(String, String, String, bool)> = Vec::new();
    for (owner, schema) in &contract.types {
        let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
            continue;
        };
        for (key, property) in properties {
            let (target, array) = match (property.get("$ref"), property.get("items")) {
                (Some(reference), _) => (reference, false),
                (None, Some(items)) => match items.get("$ref") {
                    Some(reference) => (reference, true),
                    None => continue,
                },
                _ => continue,
            };
            let target = target.as_str().unwrap().trim_start_matches("#/$defs/");
            fields.push((owner.clone(), key.clone(), target.to_owned(), array));
        }
    }
    // 只留能走到开放枚举的字段。
    let mut reach: BTreeSet<String> = open.iter().map(|(name, _)| (*name).clone()).collect();
    loop {
        let before = reach.len();
        for (owner, _, target, _) in &fields {
            if reach.contains(target) {
                reach.insert(owner.clone());
            }
        }
        if reach.len() == before {
            break;
        }
    }
    fields.retain(|(_, _, target, _)| reach.contains(target));
    writeln!(
        out,
        "/// 通向开放枚举的字段：所属类型、字段名、字段类型、是否数组。"
    )
    .unwrap();
    writeln!(
        out,
        "pub(crate) const ENUM_FIELDS: [(&str, &str, &str, bool); {}] = [",
        fields.len()
    )
    .unwrap();
    for (owner, key, target, array) in &fields {
        writeln!(out, "    ({owner:?}, {key:?}, {target:?}, {array}),").unwrap();
    }
    writeln!(out, "];\n").unwrap();
}

fn optional_str(value: &Value) -> String {
    match value.as_str() {
        Some(text) => format!("Some({text:?})"),
        None => "None".to_owned(),
    }
}

fn enumeration(out: &mut String, name: &str, schema: &Value) {
    keywords(name, schema, &["type", "enum", "x-cordis-unknown"]);
    assert_eq!(
        schema["type"], "string",
        "{name}：枚举只用 type: string + enum"
    );
    let values: Vec<&str> = schema["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert!(!values.is_empty(), "{name}：enum 不能为空");
    let fallback = schema
        .get("x-cordis-unknown")
        .map(|value| value.as_str().unwrap());
    if let Some(fallback) = fallback {
        assert!(
            values.contains(&fallback),
            "{name}：回退值 {fallback} 不在 enum 里"
        );
    }
    doc(out, "", schema);
    if let Some(fallback) = fallback {
        writeln!(out, "///\n/// 开放枚举：读到不认识的值时取 `{fallback}`。").unwrap();
    }
    let derives = if fallback.is_some() {
        "Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize"
    } else {
        "Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize"
    };
    writeln!(out, "#[derive({derives})]").unwrap();
    writeln!(out, "pub enum {name} {{").unwrap();
    for value in &values {
        writeln!(out, "    /// `{value}`").unwrap();
        writeln!(out, "    #[serde(rename = {value:?})]").unwrap();
        writeln!(out, "    {},", variant_name(value)).unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    let Some(fallback) = fallback else {
        return;
    };
    // 开放枚举：不认识的值取回退值。在对象里解码时由最外层的对象按字段路径报告原值，单独解码时由 `crate::unknown_value` 报告。
    writeln!(out, "impl<'de> Deserialize<'de> for {name} {{").unwrap();
    writeln!(
        out,
        "    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{"
    )
    .unwrap();
    writeln!(out, "        let raw = String::deserialize(deserializer)?;").unwrap();
    writeln!(out, "        Ok(match raw.as_str() {{").unwrap();
    for value in &values {
        writeln!(
            out,
            "            {value:?} => Self::{},",
            variant_name(value)
        )
        .unwrap();
    }
    writeln!(out, "            _ => {{").unwrap();
    writeln!(
        out,
        "                crate::unknown_value({name:?}, &raw, {fallback:?});"
    )
    .unwrap();
    writeln!(out, "                Self::{}", variant_name(fallback)).unwrap();
    writeln!(out, "            }}").unwrap();
    writeln!(out, "        }})").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}\n").unwrap();
}

fn structure(out: &mut String, name: &str, schema: &Value) {
    keywords(
        name,
        schema,
        &["type", "properties", "required", "additionalProperties"],
    );
    assert_eq!(
        schema["type"], "object",
        "{name}：类型只能是对象或字符串枚举"
    );
    let closed = match schema.get("additionalProperties") {
        Some(Value::Bool(false)) => true,
        Some(Value::Object(map)) if map.is_empty() => false,
        other => panic!("{name}：对象必须写 additionalProperties（false 或 {{}}），实际 {other:?}"),
    };
    assert!(
        closed || name == "JsonRpcErrorData",
        "{name}：具名开放对象只用于错误附加数据"
    );
    let empty = Map::new();
    let properties = schema
        .get("properties")
        .map(|value| value.as_object().expect("properties 是对象"))
        .unwrap_or(&empty);
    let required: Vec<&str> = schema
        .get("required")
        .map(|value| value.as_array().expect("required 是数组"))
        .map(|list| list.iter().map(|value| value.as_str().unwrap()).collect())
        .unwrap_or_default();
    assert!(
        required.iter().all(|key| properties.contains_key(*key)),
        "{name}：required 包含未定义的字段"
    );
    let mut keys: Vec<&String> = properties.keys().collect();
    keys.sort();
    doc(out, "", schema);
    writeln!(
        out,
        "#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]"
    )
    .unwrap();
    // `remote = "Self"` 让 derive 生成固有函数，`object_only!` 再套上只认 JSON 对象的入口（serde 默认也接受位置数组）。
    let deny_unknown_fields = if closed { ", deny_unknown_fields" } else { "" };
    writeln!(out, "#[serde(remote = \"Self\"{deny_unknown_fields})]").unwrap();
    writeln!(out, "pub struct {name} {{").unwrap();
    let mut checks = String::new();
    for key in keys {
        let property = &properties[key.as_str()];
        let ty = field_type(name, key, property);
        let mut check = String::new();
        field_checks(&mut check, &format!("{name}.{key}"), property, "        ");
        if !check.is_empty() {
            writeln!(checks, "    if let Some(field) = map.get_mut({key:?}) {{").unwrap();
            checks.push_str(&check);
            writeln!(checks, "    }}").unwrap();
        }
        doc(out, "    ", property);
        if required.contains(&key.as_str()) {
            writeln!(out, "    #[serde(rename = {key:?})]").unwrap();
            writeln!(out, "    pub {}: {ty},", field_name(key)).unwrap();
        } else {
            writeln!(
                out,
                "    #[serde(rename = {key:?}, default, deserialize_with = \"crate::present\", skip_serializing_if = \"Option::is_none\")]"
            )
            .unwrap();
            writeln!(out, "    pub {}: Option<{ty}>,", field_name(key)).unwrap();
        }
    }
    if !closed {
        assert!(
            !properties.contains_key("extra"),
            "{name}：extra 是 Rust 的附加字段映射"
        );
        writeln!(out, "    /// 错误详情中的附加字段。\n    #[serde(flatten)]\n    pub extra: serde_json::Map<String, serde_json::Value>,").unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    if checks.is_empty() {
        writeln!(out, "crate::object_only!({name});\n").unwrap();
    } else {
        writeln!(
            out,
            "crate::object_only!({name}, |map| {{\n{checks}    Ok(())\n}});\n"
        )
        .unwrap();
    }
}

fn keywords(path: &str, schema: &Value, allowed: &[&str]) {
    let map = schema
        .as_object()
        .unwrap_or_else(|| panic!("{path}：schema 必须是对象"));
    for key in map.keys() {
        assert!(
            allowed.contains(&key.as_str())
                || ["description", "title", "examples"].contains(&key.as_str()),
            "{path}：不支持关键字 {key}"
        );
    }
}

fn field_type(owner: &str, key: &str, schema: &Value) -> String {
    let path = format!("{owner}.{key}");
    if schema.get("x-cordis-layer").and_then(Value::as_str) == Some("upstream") {
        if schema.get("type").is_some() {
            keywords(
                &path,
                schema,
                &["type", "x-cordis-layer", "additionalProperties"],
            );
            assert_eq!(
                schema["type"], "object",
                "{owner}.{key}：上游 payload 只能是对象或不限类型"
            );
            assert_eq!(
                schema.get("additionalProperties"),
                Some(&Value::Object(Map::new())),
                "{owner}.{key}：上游 payload 写 additionalProperties: {{}}"
            );
            return "serde_json::Map<String, serde_json::Value>".to_owned();
        }
        keywords(&path, schema, &["x-cordis-layer"]);
        return "serde_json::Value".to_owned();
    }
    if let Some(reference) = schema.get("$ref") {
        keywords(&path, schema, &["$ref"]);
        let reference = reference.as_str().unwrap();
        return reference
            .strip_prefix("#/$defs/")
            .unwrap_or_else(|| panic!("{owner}.{key}：引用只用 #/$defs/<名>，实际 {reference}"))
            .to_owned();
    }
    if let Some(types) = schema.get("type").and_then(Value::as_array) {
        // 可空：`type: [<类型>, "null"]`。可选且可空的字段生成 `Option<Option<_>>`，缺失与 `null` 分得开。
        let names: Vec<&str> = types.iter().map(|t| t.as_str().unwrap()).collect();
        let [inner] = names
            .iter()
            .copied()
            .filter(|t| *t != "null")
            .collect::<Vec<_>>()[..]
        else {
            panic!("{owner}.{key}：类型数组只写一种类型加 null");
        };
        assert!(
            names.contains(&"null") && names.len() == 2,
            "{owner}.{key}：类型数组只写一种类型加 null"
        );
        let mut single = schema.clone();
        single["type"] = Value::String(inner.to_owned());
        return format!("Option<{}>", field_type(owner, key, &single));
    }
    match schema.get("type").and_then(Value::as_str) {
        // 不限类型：信封的 params、result 与 error.data，形状由方法登记或错误码另行约定。
        None if schema.get("type").is_none() => {
            keywords(&path, schema, &[]);
            "serde_json::Value".to_owned()
        }
        Some("string") => {
            keywords(
                &path,
                schema,
                &["type", "minLength", "maxLength", "pattern"],
            );
            "String".to_owned()
        }
        Some("boolean") => {
            keywords(&path, schema, &["type"]);
            "bool".to_owned()
        }
        Some("integer") => {
            keywords(&path, schema, &["type", "format", "minimum", "maximum"]);
            integer(&path, schema).0.to_owned()
        }
        Some("array") => {
            keywords(&path, schema, &["type", "items"]);
            format!(
                "Vec<{}>",
                field_type(owner, &format!("{key}[]"), &schema["items"])
            )
        }
        Some("object") => panic!("{owner}.{key}：内嵌对象写成 $defs 里的具名类型"),
        Some(other) => panic!("{owner}.{key}：不认识的类型 {other}"),
        None => panic!("{path}：type 必须是字符串或可空类型列表"),
    }
}

fn integer(path: &str, schema: &Value) -> (&'static str, i64, i64) {
    const SAFE: i64 = 9_007_199_254_740_991;
    let (ty, lower, upper) = match schema.get("format") {
        Some(format) if format == "uint64" => ("u64", 0, SAFE),
        Some(format) if format == "int32" => ("i32", i32::MIN.into(), i32::MAX.into()),
        None => ("i64", -SAFE, SAFE),
        Some(format) => panic!("{path}：不支持整数格式 {format}"),
    };
    let min = schema["minimum"]
        .as_i64()
        .unwrap_or_else(|| panic!("{path}：必须写整数 minimum"));
    let max = schema["maximum"]
        .as_i64()
        .unwrap_or_else(|| panic!("{path}：必须写整数 maximum"));
    assert!(
        lower <= min && min <= max && max <= upper,
        "{path}：整数范围超出 {lower}..={upper} 或上下界倒置"
    );
    (ty, min, max)
}

fn field_checks(out: &mut String, path: &str, schema: &Value, indent: &str) {
    let ty = schema["type"].as_str().or_else(|| {
        schema["type"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .find(|ty| *ty != "null")
    });
    match ty {
        Some("integer") => {
            let (_, min, max) = integer(path, schema);
            writeln!(
                out,
                "{indent}crate::check_integer(field, {path:?}, {min}, {max})?;"
            )
            .unwrap();
        }
        Some("string") => {
            for (keyword, comparison) in [("minLength", ">="), ("maxLength", "<=")] {
                if let Some(bound) = schema.get(keyword) {
                    let bound = bound
                        .as_u64()
                        .unwrap_or_else(|| panic!("{path}：{keyword} 必须是非负整数"));
                    let error = format!("{path} 不满足 {keyword}: {bound}");
                    if keyword == "minLength" && bound == 0 {
                        continue;
                    }
                    writeln!(out, "{indent}crate::check_string(field, |text| text.chars().count() as u64 {comparison} {bound}, {error:?})?;").unwrap();
                }
            }
            if let Some(pattern) = schema.get("pattern") {
                assert_eq!(pattern, r"^2\.0$", "{path}：不支持 pattern {pattern}");
                let error = format!("{path} 不满足 pattern: {pattern}");
                writeln!(
                    out,
                    "{indent}crate::check_string(field, |text| text == \"2.0\", {error:?})?;"
                )
                .unwrap();
            }
        }
        Some("array") => {
            let mut check = String::new();
            field_checks(
                &mut check,
                &format!("{path}[]"),
                &schema["items"],
                &format!("{indent}    "),
            );
            if !check.is_empty() {
                writeln!(out, "{indent}for field in field.as_array_mut().into_iter().flatten() {{\n{check}{indent}}}").unwrap();
            }
        }
        _ => {}
    }
}

fn doc(out: &mut String, indent: &str, schema: &Value) {
    if let Some(text) = schema.get("description").and_then(Value::as_str) {
        for line in text.lines() {
            writeln!(out, "{indent}/// {line}").unwrap();
        }
    }
}

/// `sessionID` → `session_id`，`budgetMs` → `budget_ms`；关键字加 `r#`。
fn field_name(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    let mut name = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let previous = i.checked_sub(1).map(|j| chars[j]);
            let next = chars.get(i + 1);
            let boundary = previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit())
                || (previous.is_some_and(|p| p.is_ascii_uppercase())
                    && next.is_some_and(|n| n.is_ascii_lowercase()));
            if boundary {
                name.push('_');
            }
            name.push(c.to_ascii_lowercase());
        } else {
            name.push(c);
        }
    }
    match name.as_str() {
        "type" | "match" | "ref" | "mod" | "use" | "fn" | "impl" | "move" | "self" | "super" => {
            format!("r#{name}")
        }
        _ => name,
    }
}

/// `not_run` → `NotRun`。
fn variant_name(value: &str) -> String {
    value
        .split(['_', '-', '.', '/'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            let first = chars.next().unwrap().to_ascii_uppercase();
            std::iter::once(first).chain(chars).collect::<String>()
        })
        .collect()
}

/// `unit/initialize` → `UNIT_INITIALIZE`，`PluginFailed` → `PLUGIN_FAILED`。
fn constant_name(value: &str) -> String {
    let snake = if value.starts_with('$') {
        value.replace('$', "DOLLAR")
    } else if value.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        field_name(&(value[..1].to_ascii_lowercase() + &value[1..]))
    } else {
        value.to_owned()
    };
    snake.replace(['/', '.', '-'], "_").to_ascii_uppercase()
}
