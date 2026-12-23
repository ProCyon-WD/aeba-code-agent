use cordis_build as plan;
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(body: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "cordis-plan-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        fs::write(fixture.plan(), format!("version = 1\n[contracts]\na = 'crate::A'\nb = 'crate::B'\nc = 'crate::C'\nd = 'crate::D'\n{body}")).unwrap();
        fixture
    }
    fn plan(&self) -> PathBuf {
        self.0.join("plan.toml")
    }
    fn check(&self) -> Result<String, plan::PlanError> {
        plan::check(self.plan())
    }
    fn cli(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_cordis"))
            .args(args)
            .arg("--plan")
            .arg(self.plan())
            .output()
            .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            let _ = writeln!(
                std::io::stderr().lock(),
                "cannot remove temporary Cordis fixture {:?}: {error}",
                self.0
            );
        }
    }
}

#[test]
fn cleanup_failure_preserves_the_original_panic() {
    let fixture = Fixture::new("");
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "fixture_cleanup_child",
            "--ignored",
            "--nocapture",
        ])
        .env("CORDIS_CLEANUP_CHILD", fixture.0.join("not-a-directory"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot remove temporary Cordis fixture")
    );
}

#[test]
#[ignore = "subprocess helper"]
fn fixture_cleanup_child() {
    let Some(path) = std::env::var_os("CORDIS_CLEANUP_CHILD") else {
        return;
    };
    // A regular file makes directory cleanup fail on every platform.
    fs::write(&path, "replacement").unwrap();
    let result = std::panic::catch_unwind(move || {
        let _fixture = Fixture(PathBuf::from(path));
        panic!("original fixture failure");
    });
    assert_eq!(
        result.unwrap_err().downcast_ref::<&str>().copied(),
        Some("original fixture failure")
    );
}

#[test]
fn diamond_external_and_optional_are_finite() {
    let fixture = Fixture::new(
        "\n[[external]]\nservice='d'\n[[plugins]]\nid='root'\nrequires=[{service='a'}, {service='b'}, {service='d'}]\n[[plugins]]\nid='left'\nprovides=[{service='a'}]\nrequires=[{service='c'}]\n[[plugins]]\nid='right'\nprovides=[{service='b'}]\nrequires=[{service='c'}]\n[[plugins]]\nid='shared'\nprovides=[{service='c'}]\nrequires=[{service='a', optional=true}]\n",
    );
    let tree = fixture.check().unwrap();
    assert!(tree.contains("[already expanded]"));
    assert!(tree.contains("external --[d@root"));
    assert!(!tree.contains("[cycle]"));
    assert!(tree.lines().count() < 15);
    assert!(fixture.cli(&["check-deps"]).status.success());
}

#[test]
fn every_cyclic_component_has_a_closed_witness_and_locations() {
    let fixture = Fixture::new(
        "\n[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='b'}]\n[[plugins]]\nid='B'\nprovides=[{service='b'}]\nrequires=[{service='c'}]\n[[plugins]]\nid='C'\nprovides=[{service='c'}]\nrequires=[{service='a'}]\n[[plugins]]\nid='D'\nprovides=[{service='d'}]\nrequires=[{service='d'}]\n",
    );
    let error = fixture.check().unwrap_err().to_string();
    assert_eq!(error.matches("dependency cycle [").count(), 2);
    let cycle = error
        .lines()
        .find(|l| l.starts_with("dependency cycle [A, B, C]"))
        .unwrap();
    assert!(cycle.ends_with("--> A"));
    assert!(cycle.contains("b@root at "));
    assert!(cycle.contains("plan.toml:11:20"));
    assert!(error.contains("dependency cycle [D]: D --[d@root"));
    assert!(error.contains("[cycle]"));
    assert_eq!(fixture.cli(&["check-deps"]).status.code(), Some(1));
}

#[test]
fn two_required_dependencies_cycle_but_optional_pairs_can_start() {
    let body = "\n[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='b'}]\n[[plugins]]\nid='B'\nprovides=[{service='b'}]\nrequires=[{service='a'}]\n";
    assert!(
        Fixture::new(body)
            .check()
            .unwrap_err()
            .to_string()
            .contains("dependency cycle [A, B]")
    );
    assert!(
        Fixture::new(&body.replace("requires=[{service=", "requires=[{optional=true, service="))
            .check()
            .is_ok()
    );
}

#[test]
fn conditions_disabled_items_and_external_realms_select_the_actual_graph() {
    let fixture = Fixture::new(
        "\n[conditions]\nextra=false\n[[external]]\nservice='a'\nrealm='session-a'\n[[plugins]]\nid='consumer'\nrequires=[{service='a', realm='session-a'}]\n[[plugins]]\nid='disabled'\nenabled=false\nprovides=[{service='a', realm='session-a'}]\n[[plugins]]\nid='conditional'\nwhen='extra'\nprovides=[{service='a', realm='session-a'}]\n",
    );
    assert!(!fixture.check().unwrap().contains("conditional"));
    let text = fs::read_to_string(fixture.plan()).unwrap();
    fs::write(fixture.plan(), text.replace("extra=false", "extra=true")).unwrap();
    assert!(
        fixture
            .check()
            .unwrap_err()
            .to_string()
            .contains("ambiguous provider")
    );
}

#[test]
fn incomplete_or_ambiguous_input_fails_closed() {
    for (body, expected) in [
        (
            "[[plugins]]\nid='A'\nrequires=[{service='a'}]",
            "missing provider for a@root",
        ),
        (
            "[[plugins]]\nid='A'\nrequires=[{service='a',realm='x'}]\nprovides=[{service='a',realm='y'}]",
            "missing provider for a@x",
        ),
        (
            "[[external]]\nservice='a'\n[[plugins]]\nid='A'\nprovides=[{service='a'}]",
            "ambiguous provider",
        ),
        (
            "[[plugins]]\nid='A'\n[[plugins]]\nid='A'",
            "duplicate plugin id",
        ),
        ("[[plugins]]\nid='A'\nwhen='missing'", "unknown condition"),
        (
            "[[plugins]]\nid='A'\nrequires=[{service='unknown',optional=true}]",
            "unknown contract",
        ),
        (
            "[[plugins]]\nid='A'\nrequires=[{service='a'},{service='a',optional=true}]",
            "duplicate dependency",
        ),
        ("[[plugins]]\nid='A'\nrequire=[]", "unknown field"),
        ("[[plugins]]\nid='A'\nenabled='no'", "invalid type"),
        ("[[plugins]]\nid='has space'", "invalid plugin id"),
    ] {
        assert!(
            Fixture::new(body)
                .check()
                .unwrap_err()
                .to_string()
                .contains(expected),
            "{expected}"
        );
    }
    let fixture = Fixture::new("");
    let text = fs::read_to_string(fixture.plan()).unwrap();
    fs::write(
        fixture.plan(),
        text.replace("crate::A", "crate::A; panic!()"),
    )
    .unwrap();
    assert!(
        fixture
            .check()
            .unwrap_err()
            .to_string()
            .contains("invalid contract")
    );
    fs::write(fixture.plan(), "version=99\ncontracts={}").unwrap();
    assert!(
        fixture
            .check()
            .unwrap_err()
            .to_string()
            .contains("unsupported plan version")
    );
}

#[test]
fn ambiguous_services_do_not_create_arbitrary_cycle_edges() {
    for body in [
        "[[external]]\nservice='a'\n[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='a'}]",
        "[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='a'}]\n[[plugins]]\nid='B'\nprovides=[{service='a'}]\nrequires=[{service='a'}]",
    ] {
        let error = Fixture::new(body).check().unwrap_err().to_string();
        assert!(error.contains("ambiguous provider for a@root"));
        assert!(!error.contains("dependency cycle ["));
        assert!(!error.contains("[cycle]"));
    }
    let fixture = Fixture::new(
        "[[external]]\nservice='a'\n[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='a'}]\n[[plugins]]\nid='B'\nprovides=[{service='b'}]\nrequires=[{service='b'}]",
    );
    let error = fixture.check().unwrap_err().to_string();
    assert!(error.contains("dependency cycle [B]: B --[b@root"));
    assert!(!error.contains("dependency cycle [A]"));
}

#[test]
fn diagnostic_labels_escape_invalid_identifiers() {
    let fixture = Fixture::new(
        r#"
[[external]]
service="a\nexternal-record"
realm="root\rrealm-record"
[[plugins]]
id="A\nplugin-record"
provides=[{service="b\nservice-record"}]
requires=[{service="a\nexternal-record",realm="root\rrealm-record"},{service="a\nexternal-record",realm="root\rrealm-record"},{service="b\nservice-record"},{service="c"}]
"#,
    );
    let error = fixture.check().unwrap_err().to_string();
    for label in [
        "A\nplugin-record",
        "a\nexternal-record",
        "root\rrealm-record",
        "b\nservice-record",
    ] {
        assert!(!error.contains(label));
        assert!(error.contains(&label.escape_debug().to_string()));
    }
    assert!(error.contains("required by A\\nplugin-record"));
    assert!(error.contains("dependency cycle [A\\nplugin-record]"));
    fs::write(
        fixture.plan(),
        "version=1\n[contracts]\na=\"crate::A\"\n[[plugins]]\nid=\"bad\u{1b}[31m\"\n",
    )
    .unwrap();
    let error = fixture.check().unwrap_err().to_string();
    assert!(!error.contains('\u{1b}'));
    assert!(error.contains("\\u{1b}[31m"));
}

#[test]
fn toml_diagnostics_escape_decoded_field_names() {
    for (body, decoded) in [
        (
            "version=1\ncontracts={}\n\"unexpected\\nforged-record\"=true\n",
            "unexpected\nforged-record",
        ),
        (
            "version=1\ncontracts={}\n[[plugins]]\nid='A'\n\"unexpected\\r\\n\\tforged-record\"=true\n",
            "unexpected\r\n\tforged-record",
        ),
    ] {
        let fixture = Fixture::new("");
        fs::write(fixture.plan(), body).unwrap();
        let error = fixture.check().unwrap_err().to_string();
        assert!(error.contains("unknown field"), "{error}");
        assert!(
            error.contains(&decoded.escape_debug().to_string()),
            "{error}"
        );
        assert!(!error.contains(decoded), "{error}");
        assert_eq!(error.lines().count(), 2, "{error}");
    }
}

#[test]
fn duplicate_diagnostics_always_reference_first_source_location() {
    let fixture =
        Fixture::new("[[plugins]]\nid='same'\n[[plugins]]\nid='same'\n[[plugins]]\nid='same'");
    let error = fixture.check().unwrap_err().to_string();
    let expected = format!("first at {}:8:4", fixture.plan().display());
    let duplicates: Vec<_> = error
        .lines()
        .filter(|line| line.contains("duplicate plugin id"))
        .collect();
    assert_eq!(duplicates.len(), 2);
    assert!(duplicates.iter().all(|line| line.contains(&expected)));

    let fixture = Fixture::new(
        "[[plugins]]\nid='B'\nprovides=[{service='a'}]\n[[plugins]]\nid='A'\nprovides=[{service='a'}]\n[[external]]\nservice='a'",
    );
    let text = fs::read_to_string(fixture.plan()).unwrap();
    let offset = text.find("service='a'").unwrap() + "service=".len();
    let line = text[..offset].bytes().filter(|byte| *byte == b'\n').count() + 1;
    let start = text[..offset].rfind('\n').unwrap() + 1;
    let column = text[start..offset].chars().count() + 1;
    let expected = format!("first at {}:{line}:{column}", fixture.plan().display());
    let error = fixture.check().unwrap_err().to_string();
    let duplicates: Vec<_> = error
        .lines()
        .filter(|line| line.contains("ambiguous provider"))
        .collect();
    assert_eq!(duplicates.len(), 2);
    assert!(duplicates.iter().all(|line| line.contains(&expected)));
}

#[test]
fn long_dependency_lines_preserve_unicode_columns() {
    let fixture = Fixture::new("");
    let count = 5000;
    let mut text = String::from("# 存储🙂\nversion=1\n[contracts]\n");
    for i in 0..count {
        text.push_str(&format!("s{i}='crate::S{i}'\n"));
    }
    for i in 0..count {
        text.push_str(&format!("[[external]]\nservice='s{i}'\n"));
    }
    text.push_str("[[plugins]]\nid='consumer'\n");
    let line_number = text.lines().count() + 1;
    let dependencies = (0..count)
        .map(|i| format!("{{service='s{i}'}}"))
        .collect::<Vec<_>>()
        .join(",");
    let line = format!("requires=[{{service='会话🙂',optional=true}},{dependencies}]\n");
    let offset = line.rfind(&format!("'s{}'", count - 1)).unwrap();
    let column = line[..offset].chars().count() + 1;
    text.push_str(&line);
    fs::write(fixture.plan(), text).unwrap();
    let error = fixture.check().unwrap_err().to_string();
    assert_eq!(error.matches("external --[").count(), count);
    assert!(error.contains(&format!("plan.toml:{line_number}:{column}]")));
}

#[test]
fn output_order_is_independent_of_plugin_declaration_order() {
    let a = "[[plugins]]\nid='A'\nprovides=[{service='a'}]\n";
    let b = "[[plugins]]\nid='B'\nrequires=[{service='a'}]\n";
    let fixture = Fixture::new(&format!("{a}{b}"));
    let first = fixture.check().unwrap();
    let text = fs::read_to_string(fixture.plan()).unwrap();
    fs::write(
        fixture.plan(),
        text.replace(&format!("{a}{b}"), &format!("{b}{a}")),
    )
    .unwrap();
    // Source positions intentionally move with the declarations.
    let names = |tree: String| {
        tree.lines()
            .skip(1)
            .map(|l| l.split(" at ").next().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(first), names(fixture.check().unwrap()));
}

#[test]
fn trees_start_with_consumers_independently_of_plugin_names() {
    for (consumer, middle, provider) in [("C", "B", "A"), ("A", "B", "C")] {
        let fixture = Fixture::new(&format!(
            "[[plugins]]\nid='{consumer}'\nrequires=[{{service='b'}}]\n[[plugins]]\nid='{middle}'\nprovides=[{{service='b'}}]\nrequires=[{{service='a'}}]\n[[plugins]]\nid='{provider}'\nprovides=[{{service='a'}}]"
        ));
        let tree = fixture.check().unwrap();
        let lines: Vec<_> = tree.lines().skip(1).collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], consumer);
        assert!(lines[1].starts_with(&format!("  {middle} --[b@root")));
        assert!(lines[2].starts_with(&format!("    {provider} --[a@root")));
        assert!(!tree.contains("already expanded"));
    }
}

#[test]
fn locations_count_unicode_characters_and_io_errors_are_reported() {
    let fixture = Fixture::new("[[plugins]]\nid='A'\nrequires=[{ realm='会话', service='a' }]\n");
    assert!(
        fixture
            .check()
            .unwrap_err()
            .to_string()
            .contains("plan.toml:9:33")
    );
    assert!(
        plan::check(fixture.0.join("absent.toml"))
            .unwrap_err()
            .to_string()
            .contains("absent.toml")
    );
    fs::write(fixture.plan(), "version=1\ncontracts={}\n").unwrap();
    assert!(
        plan::generate(fixture.plan(), &fixture.0)
            .unwrap_err()
            .to_string()
            .contains("cordis-plan-")
    );
}

#[test]
fn diagnostic_paths_escape_controls_without_changing_file_access() {
    let fixture = Fixture::new("");
    let path = fixture.0.join("plan\n\r.toml");
    let error = plan::check(&path).unwrap_err().to_string();
    assert!(error.contains("plan\\n\\r.toml"));
    assert!(!error.contains("plan\n\r.toml"));
    let output = fixture.0.join("missing\n\r").join("output.rs");
    let error = plan::generate(fixture.plan(), output)
        .unwrap_err()
        .to_string();
    assert!(error.contains("missing\\n\\r"));
    assert!(!error.contains("missing\n\r"));
    #[cfg(unix)]
    {
        fs::copy(fixture.plan(), &path).unwrap();
        let tree = plan::check(&path).unwrap();
        assert!(tree.contains("plan\\n\\r.toml"));
        assert!(!tree.contains("plan\n\r.toml"));
        fs::write(&path, "[[broken").unwrap();
        let error = plan::check(&path).unwrap_err().to_string();
        assert!(error.contains("plan\\n\\r.toml"));
        assert!(!error.contains("plan\n\r.toml"));
    }
}

#[test]
fn generation_uses_active_declarations_and_preserves_output_on_error() {
    let fixture = Fixture::new(
        "[[external]]\nservice='a'\nrealm='session-a'\n[[external]]\nservice='d'\n[[plugins]]\nid='A'\nrequires=[{service='a',realm='session-a'},{service='b',optional=true}]\n[[plugins]]\nid='disabled'\nenabled=false\nrequires=[{service='c'}]\n",
    );
    let output = fixture.0.join("generated.rs");
    plan::generate(fixture.plan(), &output).unwrap();
    let code = fs::read_to_string(&output).unwrap();
    let compact = code.replace(' ', "");
    assert!(compact.contains("require_in::<crate::A>"));
    assert!(compact.contains("optional::<crate::B>"));
    assert!(compact.contains("<crate::Dascordis_rs::Service>::NAME"));
    assert!(!compact.contains("<crate::C"));
    fs::write(fixture.plan(), "broken").unwrap();
    assert!(plan::generate(fixture.plan(), &output).is_err());
    assert_eq!(fs::read_to_string(&output).unwrap(), code);
}

#[test]
fn cli_build_does_not_invoke_child_on_error_and_preserves_exit_status() {
    let fixture =
        Fixture::new("[[plugins]]\nid='A'\nprovides=[{service='a'}]\nrequires=[{service='a'}]");
    let marker = fixture.0.join("child-ran");
    // Spawn this test executable as the child, without relying on a shell.
    let child = std::env::current_exe().unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_cordis"))
            .arg("build")
            .arg("--plan")
            .arg(fixture.plan())
            .arg("--")
            .arg(&child)
            .args(["--exact", "build_child", "--ignored"])
            .env("CORDIS_CHILD_MARKER", &marker)
            .output()
            .unwrap()
    };
    assert_eq!(run().status.code(), Some(1));
    assert!(!marker.exists());
    fs::write(fixture.plan(), "version=1\ncontracts={}").unwrap();
    assert_eq!(run().status.code(), Some(7));
    assert!(marker.exists());
    assert_eq!(fixture.cli(&["unknown"]).status.code(), Some(2));
    assert_eq!(
        Command::new(env!("CARGO_BIN_EXE_cordis"))
            .args(["check-deps", "--plan"])
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn cli_rejects_an_explicit_empty_build_command_before_checking_the_plan() {
    let fixture = Fixture::new("");
    for text in ["version=1\ncontracts={}", "broken"] {
        fs::write(fixture.plan(), text).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_cordis"))
            .arg("build")
            .arg("--plan")
            .arg(fixture.plan())
            .arg("--")
            .current_dir(&fixture.0)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .starts_with("usage:")
        );
    }
}

#[test]
fn cli_output_errors_do_not_panic_or_start_a_build() {
    let fixture = Fixture::new("");
    let marker = fixture.0.join("child-ran");
    for command in ["check-deps", "build"] {
        for readonly_stderr in [false, true] {
            let mut invocation = Command::new(env!("CARGO_BIN_EXE_cordis"));
            invocation.arg(command).arg("--plan").arg(fixture.plan());
            if command == "build" {
                invocation
                    .arg("--")
                    .arg(std::env::current_exe().unwrap())
                    .args(["--exact", "build_child", "--ignored"])
                    .env("CORDIS_CHILD_MARKER", &marker);
            }
            invocation.stdout(fs::File::open(fixture.plan()).unwrap());
            if readonly_stderr {
                invocation.stderr(fs::File::open(fixture.plan()).unwrap());
            }
            let output = invocation.output().unwrap();
            assert_eq!(output.status.code(), Some(1));
            assert!(!marker.exists());
            if !readonly_stderr {
                let stderr = String::from_utf8(output.stderr).unwrap();
                assert!(stderr.contains("cannot write dependency tree"));
                assert!(!stderr.contains("panicked"));
            }
        }
    }
}

#[test]
#[ignore = "subprocess helper"]
fn build_child() {
    let Some(marker) = std::env::var_os("CORDIS_CHILD_MARKER") else {
        return;
    };
    fs::write(marker, std::process::id().to_string()).unwrap();
    std::process::exit(7);
}

#[test]
#[cfg(unix)]
fn cli_build_replaces_the_wrapper_process() {
    let fixture = Fixture::new("");
    let marker = fixture.0.join("build-pid");
    let child = Command::new(env!("CARGO_BIN_EXE_cordis"))
        .arg("build")
        .arg("--plan")
        .arg(fixture.plan())
        .arg("--")
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "build_child", "--ignored"])
        .env("CORDIS_CHILD_MARKER", &marker)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    assert_eq!(child.wait_with_output().unwrap().status.code(), Some(7));
    assert_eq!(fs::read_to_string(marker).unwrap(), pid.to_string());
}

#[test]
#[cfg(windows)]
fn cli_build_passes_batch_arguments_using_windows_rules() {
    let fixture = Fixture::new("");
    let script = fixture.0.join("child script.cmd");
    let marker = fixture.0.join("child output.txt");
    fs::write(&script, "@echo off\r\n> \"%~1\" echo(%2\r\nexit /b 9\r\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cordis"))
        .arg("build")
        .arg("--plan")
        .arg(fixture.plan())
        .arg("--")
        .arg(script)
        .arg(&marker)
        .arg("two words & a symbol")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(9));
    assert_eq!(
        fs::read_to_string(marker).unwrap().trim_end(),
        "\"two words & a symbol\""
    );
}

#[test]
fn deep_chains_do_not_overflow_the_stack() {
    let fixture = Fixture::new("");
    let count = 1500;
    let mut text = String::from("version=1\n[contracts]\n");
    for i in 0..count {
        text.push_str(&format!("s{i}='crate::S{i}'\n"));
    }
    text.push_str("external='crate::External'\n[[external]]\nservice='external'\n");
    for i in 0..count {
        text.push_str(&format!(
            "[[plugins]]\nid='p{i:04}'\nprovides=[{{service='s{i}'}}]\n"
        ));
        if i + 1 < count {
            text.push_str(&format!("requires=[{{service='s{}'}}]\n", i + 1));
        } else {
            text.push_str("requires=[{service='external'}]\n");
        }
    }
    fs::write(fixture.plan(), text).unwrap();
    let tree = fixture.check().unwrap();
    assert!(tree.contains("[depth 1499]"));
    assert!(tree.contains("[depth 1500] external --[external@root"));
    assert_eq!(tree.lines().count(), count + 2);
}
