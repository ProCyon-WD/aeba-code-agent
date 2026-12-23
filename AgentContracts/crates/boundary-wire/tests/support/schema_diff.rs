//! schema diff 门禁（B-01）：把两版契约的每处变化按模块设计 2.3.1 的表定级，取最高级；
//! 新版自报的协议版本升幅低于这一级时不通过。表里没有列出的变化一律按主版本处理。

use crate::support::codegen::Contract;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    None,
    Minor,
    Major,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub level: Level,
    pub path: String,
    pub what: String,
}

/// 两版契约之间的全部变化。
pub fn diff(old: &Contract, new: &Contract) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut push = |level, path: String, what: &str| {
        changes.push(Change {
            level,
            path,
            what: what.to_owned(),
        })
    };
    let names: BTreeSet<&String> = old.types.keys().chain(new.types.keys()).collect();
    for name in names {
        match (old.types.get(name), new.types.get(name)) {
            (Some(_), None) => push(Level::Major, name.clone(), "删除类型"),
            (None, Some(_)) => push(Level::Minor, name.clone(), "新增类型"),
            (Some(a), Some(b)) => definition(name, a, b, &mut push),
            (None, None) => unreachable!(),
        }
    }
    registry(
        &old.index,
        &new.index,
        "x-cordis-methods",
        "name",
        "删除方法",
        "新增方法",
        "方法的方向、种类、必需性或签名变化",
        |_, _| Level::Major,
        // 对端必须实现的新方法，旧对端没有，按主版本；可选的新方法调用前先查握手声明，按次版本。
        |entry| {
            if entry["required"] == Value::Bool(true) {
                Level::Major
            } else {
                Level::Minor
            }
        },
        &mut push,
    );
    registry(
        &old.index,
        &new.index,
        "x-cordis-events",
        "name",
        "删除事件",
        "新增事件",
        "事件的承载方法变化",
        |_, _| Level::Major,
        |_| Level::Minor,
        &mut push,
    );
    registry(
        &old.index,
        &new.index,
        "x-cordis-error-codes",
        "code",
        "删除错误码",
        "新增错误码",
        "错误码的名字或原因码变化",
        |old, new| {
            let before = reasons(old);
            let after = reasons(new);
            if old["name"] != new["name"] || !before.is_subset(&after) {
                Level::Major
            } else if before != after {
                Level::Minor
            } else {
                Level::None
            }
        },
        |_| Level::Minor,
        &mut push,
    );
    registry(
        &old.index,
        &new.index,
        "x-cordis-capability-reasons",
        "name",
        "删除能力报告原因码",
        "新增能力报告原因码",
        "能力报告原因码变化",
        |_, _| Level::None,
        |_| Level::Minor,
        &mut push,
    );
    for key in ["x-cordis-frame-limit-bytes", "$ref"] {
        if old.index.get(key) != new.index.get(key) {
            push(Level::Major, format!("Boundary.{key}"), "索引变化");
        }
    }
    changes
}

fn reasons(entry: &Value) -> BTreeSet<&str> {
    entry["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|reason| reason.as_str().expect("原因码是字符串"))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn registry(
    old: &Value,
    new: &Value,
    table: &str,
    key: &str,
    removed: &str,
    added: &str,
    changed: &str,
    changed_level: impl Fn(&Value, &Value) -> Level,
    added_level: impl Fn(&Value) -> Level,
    push: &mut impl FnMut(Level, String, &str),
) {
    let entries = |index: &Value| -> Vec<Value> {
        index
            .get(table)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let (old, new) = (entries(old), entries(new));
    let find = |list: &[Value], id: &Value| list.iter().find(|entry| &entry[key] == id).cloned();
    for entry in &old {
        let path = format!("{table}[{}]", entry[key]);
        match find(&new, &entry[key]) {
            None => push(Level::Major, path, removed),
            Some(other) if &other != entry => {
                let level = changed_level(entry, &other);
                if level > Level::None {
                    push(level, path, changed);
                }
            }
            Some(_) => {}
        }
    }
    for entry in &new {
        if find(&old, &entry[key]).is_none() {
            push(
                added_level(entry),
                format!("{table}[{}]", entry[key]),
                added,
            );
        }
    }
}

fn definition(name: &str, old: &Value, new: &Value, push: &mut impl FnMut(Level, String, &str)) {
    if old.get("enum").is_some() || new.get("enum").is_some() {
        enumeration(name, old, new, push);
    } else {
        object(name, old, new, push);
    }
}

fn enumeration(path: &str, old: &Value, new: &Value, push: &mut impl FnMut(Level, String, &str)) {
    let values = |schema: &Value| -> BTreeSet<String> {
        schema
            .get("enum")
            .and_then(Value::as_array)
            .map(|list| list.iter().map(|v| v.to_string()).collect())
            .unwrap_or_default()
    };
    let (before, after) = (values(old), values(new));
    let (old_fallback, new_fallback) = (old.get("x-cordis-unknown"), new.get("x-cordis-unknown"));
    for value in before.difference(&after) {
        push(Level::Major, format!("{path}={value}"), "删除枚举值");
    }
    // 旧读端有回退值才能接住新值；同一次变化里新加的回退值旧读端看不到。
    for value in after.difference(&before) {
        let level = if old_fallback.is_some() && new_fallback.is_some() {
            Level::Minor
        } else {
            Level::Major
        };
        push(level, format!("{path}={value}"), "新增枚举值");
    }
    match (old_fallback, new_fallback) {
        (Some(a), Some(b)) if a != b => push(Level::Major, path.to_owned(), "改变回退值"),
        (Some(_), None) => push(Level::Major, path.to_owned(), "删除回退值"),
        (None, Some(_)) => push(Level::Minor, path.to_owned(), "枚举改为开放"),
        _ => {}
    }
    rest(path, old, new, &["enum", "x-cordis-unknown"], push);
}

fn object(path: &str, old: &Value, new: &Value, push: &mut impl FnMut(Level, String, &str)) {
    let empty = Map::new();
    let properties = |schema: &Value| schema.get("properties").and_then(Value::as_object).cloned();
    let (before, after) = (
        properties(old).unwrap_or_else(|| empty.clone()),
        properties(new).unwrap_or_else(|| empty.clone()),
    );
    let required = |schema: &Value| -> BTreeSet<String> {
        schema
            .get("required")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    };
    let (old_required, new_required) = (required(old), required(new));
    for key in before.keys() {
        let field = format!("{path}.{key}");
        match after.get(key) {
            None => push(Level::Major, field, "删除字段"),
            Some(property) => {
                if old_required.contains(key) != new_required.contains(key) {
                    push(Level::Major, field.clone(), "字段必选性变化");
                }
                property_change(&field, &before[key], property, push);
            }
        }
    }
    for key in after.keys().filter(|key| !before.contains_key(*key)) {
        let level = if new_required.contains(key) {
            Level::Major
        } else {
            Level::Minor
        };
        push(level, format!("{path}.{key}"), "新增字段");
    }
    match (
        old.get("additionalProperties"),
        new.get("additionalProperties"),
    ) {
        (a, b) if a == b => {}
        (Some(Value::Bool(false)), _) => push(Level::Minor, path.to_owned(), "对象由封闭改为开放"),
        (_, Some(Value::Bool(false))) => push(Level::Major, path.to_owned(), "对象由开放改为封闭"),
        _ => push(Level::Major, path.to_owned(), "additionalProperties 变化"),
    }
    rest(
        path,
        old,
        new,
        &["properties", "required", "additionalProperties"],
        push,
    );
}

fn property_change(
    path: &str,
    old: &Value,
    new: &Value,
    push: &mut impl FnMut(Level, String, &str),
) {
    match (
        old.get("additionalProperties"),
        new.get("additionalProperties"),
    ) {
        (a, b) if a == b => {}
        (Some(Value::Bool(false)), _) => push(Level::Minor, path.to_owned(), "对象由封闭改为开放"),
        (_, Some(Value::Bool(false))) => push(Level::Major, path.to_owned(), "对象由开放改为封闭"),
        _ => push(Level::Major, path.to_owned(), "additionalProperties 变化"),
    }
    match (old.get("items"), new.get("items")) {
        (Some(a), Some(b)) => property_change(&format!("{path}[]"), a, b, push),
        (None, None) => {}
        _ => push(Level::Major, path.to_owned(), "类型变化"),
    }
    rest(path, old, new, &["additionalProperties", "items"], push);
}

/// 除说明类与已单独处理的键以外，任何键变化都算主版本（类型、`$ref`、`const`、`pattern`、格式、可空等）。
fn rest(
    path: &str,
    old: &Value,
    new: &Value,
    handled: &[&str],
    push: &mut impl FnMut(Level, String, &str),
) {
    const NOTES: [&str; 3] = ["description", "title", "examples"];
    let keys: BTreeSet<&String> = old
        .as_object()
        .into_iter()
        .chain(new.as_object())
        .flat_map(|map| map.keys())
        .collect();
    for key in keys {
        if handled.contains(&key.as_str()) || NOTES.contains(&key.as_str()) {
            continue;
        }
        if old.get(key) != new.get(key) {
            push(Level::Major, format!("{path}:{key}"), "类型或约束变化");
        }
    }
}

/// 新版自报的版本（`主.次`）相对旧版的升幅。
pub fn bump(old: &str, new: &str) -> Result<Level, String> {
    let parse = |version: &str| -> Result<(u64, u64), String> {
        let (major, minor) = version
            .split_once('.')
            .ok_or_else(|| format!("版本 {version} 不是 主.次"))?;
        Ok((
            major
                .parse()
                .map_err(|_| format!("版本 {version} 不是 主.次"))?,
            minor
                .parse()
                .map_err(|_| format!("版本 {version} 不是 主.次"))?,
        ))
    };
    let (a, b) = (parse(old)?, parse(new)?);
    if b < a {
        return Err(format!("版本从 {old} 回退到 {new}"));
    }
    Ok(if b.0 > a.0 {
        Level::Major
    } else if b.1 > a.1 {
        Level::Minor
    } else {
        Level::None
    })
}

/// 门禁：变化的最高级不超过自报版本的升幅。
pub fn gate(old: &Contract, new: &Contract) -> Result<(), String> {
    let changes = diff(old, new);
    let required = changes
        .iter()
        .map(|change| change.level)
        .max()
        .unwrap_or(Level::None);
    let version = |contract: &Contract| {
        contract.index["x-cordis-protocol-version"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let declared = bump(&version(old), &version(new))?;
    if declared < required {
        let detail: Vec<String> = changes
            .iter()
            .filter(|change| change.level > declared)
            .map(|change| format!("{:?} {} {}", change.level, change.path, change.what))
            .collect();
        return Err(format!(
            "协议版本 {} → {} 的升幅是 {declared:?}，变化需要 {required:?}：\n{}",
            version(old),
            version(new),
            detail.join("\n")
        ));
    }
    Ok(())
}
