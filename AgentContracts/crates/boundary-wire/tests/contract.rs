//! 契约的三道检查：生成物与 schema 逐字节一致；schema 只用 KT-2 第 6 条的写法；
//! 对比目标提交的当前 schema 检查版本升幅，对比该提交的发布快照检查不可变性。
//! 改 schema 后带 `BOUNDARY_WRITE=1` 运行本测试重写 `src/generated.rs`，再复核差异。

mod support;

use serde_json::Value;
use support::{codegen, repo_path, schema_diff};

#[test]
fn generated_code_matches_schema() {
    let contract = codegen::load(&repo_path("contracts/boundary"));
    let expected = codegen::generate(&contract);
    let target = repo_path("crates/boundary-wire/src/generated.rs");
    if std::env::var_os("BOUNDARY_WRITE").is_some() {
        std::fs::write(&target, &expected).unwrap();
    }
    let actual = std::fs::read_to_string(&target).unwrap();
    assert!(
        actual == expected,
        "src/generated.rs 与 contracts/boundary 不一致；带 BOUNDARY_WRITE=1 重新生成"
    );
}

#[test]
fn generator_emits_string_length_checks_from_schema() {
    let mut contract = codegen::load(&repo_path("contracts/boundary"));
    contract.types.get_mut("ToolContext").unwrap()["properties"]["callId"]["minLength"] =
        Value::from(3);
    let generated = codegen::generate(&contract);
    assert!(generated.contains("ToolContext.callId 不满足 minLength: 3"));
    assert!(generated.contains("text.chars().count() as u64 >= 3"));
}

#[test]
#[should_panic(expected = "ToolContext.callId：不支持关键字 format")]
fn generator_rejects_unimplemented_validation_keywords() {
    let mut contract = codegen::load(&repo_path("contracts/boundary"));
    contract.types.get_mut("ToolContext").unwrap()["properties"]["callId"]["format"] =
        Value::from("uuid");
    codegen::generate(&contract);
}

#[test]
#[should_panic(expected = "ToolExecuteRequest.budgetMs：必须写整数 maximum")]
fn generator_requires_explicit_integer_bounds() {
    let mut contract = codegen::load(&repo_path("contracts/boundary"));
    contract.types.get_mut("ToolExecuteRequest").unwrap()["properties"]["budgetMs"]
        .as_object_mut()
        .unwrap()
        .remove("maximum");
    codegen::generate(&contract);
}

#[test]
fn schema_uses_only_the_agreed_constructs() {
    fn walk(path: &str, node: &Value, found: &mut Vec<String>) {
        match node {
            Value::Object(map) => {
                for banned in ["oneOf", "anyOf", "allOf", "not", "const"] {
                    if map.contains_key(banned) {
                        found.push(format!("{path} 用了 {banned}"));
                    }
                }
                if map.get("additionalProperties") == Some(&Value::Bool(true)) {
                    found.push(format!("{path} 写了 additionalProperties: true"));
                }
                if map.get("type") == Some(&Value::String("object".into()))
                    && !map.contains_key("additionalProperties")
                {
                    found.push(format!("{path} 的对象没写 additionalProperties"));
                }
                // 类型列表只用来表示可空：一种类型加 `null`。
                if let Some(Value::Array(types)) = map.get("type") {
                    let nullable =
                        types.len() == 2 && types.contains(&Value::String("null".into()));
                    if !nullable {
                        found.push(format!(
                            "{path} 的 type 列表只能是一种类型加 null：{types:?}"
                        ));
                    }
                }
                for (key, value) in map {
                    walk(&format!("{path}/{key}"), value, found);
                }
            }
            Value::Array(list) => {
                for (i, value) in list.iter().enumerate() {
                    walk(&format!("{path}/{i}"), value, found);
                }
            }
            _ => {}
        }
    }
    let dir = repo_path("contracts/boundary");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let document: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            walk(
                &path.file_name().unwrap().to_string_lossy(),
                &document,
                &mut found,
            );
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// 发布快照的版本号（`主.次`）排序键。
fn version_key(name: &str) -> (u64, u64) {
    let (major, minor) = name.split_once('.').expect("快照目录名是 主.次");
    (major.parse().unwrap(), minor.parse().unwrap())
}

type SchemaFiles = Vec<(String, String)>;
type Snapshot = (String, SchemaFiles);

struct TargetContract {
    current: SchemaFiles,
    snapshots: Vec<Snapshot>,
}

fn git(args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_path("contracts").parent().unwrap())
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).unwrap())
}

/// 一个目录下的 schema 文件（文件名, 内容），按文件名排序。
fn local_files(dir: &std::path::Path) -> SchemaFiles {
    let mut files: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.to_string_lossy().ends_with(".schema.json"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// 固定目标提交 SHA，再读取该提交的当前 schema 与发布快照。
fn target_contract() -> Result<TargetContract, String> {
    let base = std::env::var("BOUNDARY_BASE_REF").unwrap_or_else(|_| "origin/master".into());
    let commit = git(&[
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("{base}^{{commit}}"),
    ])
    .ok_or_else(|| {
        format!("取不到目标分支 {base}：先 fetch 合入目标，或用 BOUNDARY_BASE_REF 指定；浅克隆要带上目标分支")
    })?;
    let commit = commit.trim();
    let root = "contracts/boundary/";
    let listing = git(&["ls-tree", "-r", "--name-only", commit, root])
        .ok_or_else(|| format!("读不了 {commit} 上的 {root}"))?;
    let read = |path| {
        git(&["show", &format!("{commit}:{path}")]).ok_or_else(|| format!("读不了 {commit}:{path}"))
    };
    let mut current = Vec::new();
    let mut snapshots = std::collections::BTreeMap::<String, SchemaFiles>::new();
    for path in listing.lines() {
        if !path.ends_with(".schema.json") {
            continue;
        }
        let rest = path.strip_prefix(root).unwrap();
        if !rest.contains('/') {
            current.push((rest.to_owned(), read(path)?));
        } else if let Some((version, file)) = rest
            .strip_prefix("released/")
            .and_then(|rest| rest.split_once('/'))
            && !file.contains('/')
        {
            snapshots
                .entry(version.to_owned())
                .or_default()
                .push((file.to_owned(), read(path)?));
        }
    }
    for files in snapshots.values_mut() {
        files.sort();
    }
    current.sort();
    Ok(TargetContract {
        current,
        snapshots: snapshots.into_iter().collect(),
    })
}

fn check_snapshots(
    base: &[Snapshot],
    local: &[Snapshot],
    current_version: &str,
    current_files: &[(String, String)],
) -> Result<(), String> {
    if local.is_empty() {
        return Err("至少有一份发布快照".to_owned());
    }
    for (version, files) in base {
        match local.iter().find(|(v, _)| v == version) {
            Some((_, mine)) if mine == files => {}
            _ => {
                return Err(format!(
                    "发布快照 {version} 在目标分支上已存在，不能修改或删除"
                ));
            }
        }
    }
    for (version, files) in local
        .iter()
        .filter(|(v, _)| !base.iter().any(|(b, _)| b == v))
    {
        if version != current_version {
            return Err(format!(
                "新增的发布快照只能是当前版本 {current_version}，实际 {version}"
            ));
        }
        if files != current_files {
            return Err(format!("新增的发布快照 {version} 与当前 schema 不一致"));
        }
    }
    Ok(())
}

fn check_target(
    target: Result<TargetContract, String>,
    local: &[Snapshot],
    current_files: &[(String, String)],
) -> Result<(), String> {
    let target = target?;
    let new = codegen::load_files(current_files);
    let current_version = new.index["x-cordis-protocol-version"].as_str().unwrap();
    check_snapshots(&target.snapshots, local, current_version, current_files)?;
    if !target.current.is_empty() {
        schema_diff::gate(&codegen::load_files(&target.current), &new)
    } else if target.snapshots.is_empty() {
        Ok(())
    } else {
        Err("目标提交已有发布快照，但缺少当前 schema".to_owned())
    }
}

#[test]
fn changes_since_target_fit_the_declared_version() {
    let current_files = local_files(&repo_path("contracts/boundary"));
    let released = repo_path("contracts/boundary/released");
    let mut local: Vec<Snapshot> = std::fs::read_dir(&released)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .map(|path| {
            let version = path.file_name().unwrap().to_string_lossy().into_owned();
            (version, local_files(&path))
        })
        .collect();
    local.sort_by_key(|(version, _)| version_key(version));
    for (version, files) in &local {
        assert_eq!(
            codegen::load_files(files).index["x-cordis-protocol-version"],
            *version,
            "快照目录名与快照里的协议版本不一致"
        );
    }
    check_target(target_contract(), &local, &current_files)
        .unwrap_or_else(|message| panic!("{message}"));
}

#[test]
fn the_gate_needs_the_target_branch_and_keeps_released_snapshots() {
    let snapshot = |version: &str, text: &str| -> Snapshot {
        (version.into(), vec![("A.schema.json".into(), text.into())])
    };
    let current = vec![("A.schema.json".to_owned(), "v2".to_owned())];
    let local = [snapshot("0.1", "v1"), snapshot("0.2", "v2")];
    assert!(check_target(Err("目标分支不存在".into()), &local, &current).is_err());
    assert!(check_snapshots(&[], &local[1..], "0.2", &current).is_ok());
    // 目标分支已有的快照被改写或删除：不通过。
    let rewritten = [snapshot("0.1", "v1-edited"), snapshot("0.2", "v2")];
    let base = [snapshot("0.1", "v1")];
    assert!(check_snapshots(&base, &rewritten, "0.2", &current).is_err());
    assert!(check_snapshots(&base, &local[1..], "0.2", &current).is_err());
    // 新增快照不是当前版本，或与当前 schema 不一致：不通过。
    assert!(check_snapshots(&[], &local, "0.2", &current).is_err());
    assert!(check_snapshots(&[], &[snapshot("0.2", "other")], "0.2", &current).is_err());
    assert!(check_snapshots(&base, &local, "0.2", &current).is_ok());
}

#[test]
fn successive_merges_cannot_reuse_a_version_without_a_snapshot() {
    let schema = |version, limit| {
        vec![(
            "Boundary.schema.json".to_owned(),
            serde_json::json!({
                "x-cordis-protocol-version": version,
                "x-cordis-frame-limit-bytes": limit,
            })
            .to_string(),
        )]
    };
    let released = schema("0.2", 1024);
    let first = schema("1.0", 2048);
    let snapshots = vec![("0.2".to_owned(), released.clone())];
    let target = |current| {
        Ok(TargetContract {
            current,
            snapshots: snapshots.clone(),
        })
    };
    assert!(check_target(target(released), &snapshots, &first).is_ok());
    let reused = schema("1.0", 4096);
    let error = check_target(target(first.clone()), &snapshots, &reused).unwrap_err();
    assert!(
        error.contains("1.0 → 1.0") && error.contains("x-cordis-frame-limit-bytes"),
        "{error}"
    );
    let next = schema("2.0", 4096);
    let mut next_snapshots = snapshots.clone();
    next_snapshots.push(("2.0".to_owned(), next.clone()));
    assert!(check_target(target(first), &next_snapshots, &next).is_ok());
}

#[test]
#[should_panic(expected = "在本文件的 $defs 里找不到")]
fn references_resolve_within_their_own_file() {
    let index =
        std::fs::read_to_string(repo_path("contracts/boundary/Boundary.schema.json")).unwrap();
    let broken = r##"{"type": "object", "properties": {"phase": {"$ref": "#/$defs/HookPhase"}}, "additionalProperties": false}"##;
    let elsewhere = r##"{"type": "object", "properties": {}, "additionalProperties": false, "$defs": {"HookPhase": {"type": "string", "enum": ["before"]}}}"##;
    codegen::load_files(&[
        ("A.schema.json".into(), broken.into()),
        ("B.schema.json".into(), elsewhere.into()),
        ("Boundary.schema.json".into(), index),
    ]);
}
