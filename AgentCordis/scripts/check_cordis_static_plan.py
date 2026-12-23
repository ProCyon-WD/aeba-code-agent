"""Exercise the real Cargo build-script gate, including compilation failures."""
from pathlib import Path
import json
import os
import shutil
import sys
import tempfile
import tomllib
from cordis_process import run_owned, termination_guard

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / "examples/plugins/cordis-static-plan"


def locked_packages(path):
    packages = tomllib.loads(path.read_text(encoding="utf-8"))["package"]
    return {(p["name"], p["version"], p.get("source", ""), p.get("checksum", "")) for p in packages}


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def toml_path(path):
    # TOML basic strings share JSON escapes; DEL also requires escaping.
    return json.dumps(path.as_posix(), ensure_ascii=False).replace("\x7f", "\\u007f")


def main():
    temporary = ROOT / "tmp"
    temporary.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="cordis-plan-gate-", dir=temporary) as directory:
        crate = Path(directory)
        shutil.copytree(EXAMPLE / "src", crate / "src")
        shutil.copy2(EXAMPLE / "build.rs", crate / "build.rs")
        plan = EXAMPLE.joinpath("cordis-plan.toml").read_text(encoding="utf-8")
        plan = plan.replace("crate::Storage", "crate::Storage // storage contract")
        crate.joinpath("cordis-plan.toml").write_text(plan, encoding="utf-8")
        manifest = EXAMPLE.joinpath("Cargo.toml").read_text(encoding="utf-8")
        for name in ("cordis-rs", "cordis-build"):
            manifest = manifest.replace(f'"../../../crates/{name}"', toml_path(ROOT / "crates" / name))
        crate.joinpath("Cargo.toml").write_text(manifest + "\n[workspace]\n", encoding="utf-8")
        shutil.copy2(ROOT / "Cargo.lock", crate / "Cargo.lock")
        env = os.environ.copy()
        env["CARGO_TARGET_DIR"] = str(crate / "target")

        def run_cargo(*args, manifest=crate / "Cargo.toml"):
            return run_owned(
                ["cargo", *args, "--manifest-path", str(manifest)],
                cwd=ROOT, env=env, timeout=300,
            )

        result = run_cargo("run", "--locked", "-p", "cordis-static-plan", manifest=ROOT / "Cargo.toml")
        require(result.returncode == 0, "locked workspace example did not run:\n" + result.stderr)
        # Prune the workspace lock offline, then reject any change to package pins.
        result = run_cargo("update", "--workspace", "--offline")
        if result.returncode:
            raise AssertionError("could not reuse workspace dependency pins:\n" + result.stderr)
        unexpected = locked_packages(crate / "Cargo.lock") - locked_packages(ROOT / "Cargo.lock")
        require(not unexpected, f"fixture dependencies differ from Cargo.lock: {sorted(unexpected)}")

        def cargo(command="check"):
            return run_cargo(command, "--locked")

        result = cargo("run")
        if result.returncode:
            raise AssertionError("valid plan did not run:\n" + result.stderr)
        original = crate.joinpath("src/main.rs").read_text(encoding="utf-8")
        timed_out = original.replace("while tools.state().state != cordis_rs::FiberState::Active {", "while std::hint::black_box(true) {")
        timed_out = timed_out.replace("Duration::from_secs(5)", "Duration::from_millis(1)")
        timed_out = timed_out.replace("match handle.dispose().await {", 'let disposal = handle.dispose().await; eprintln!("cleanup attempted: {name}"); match disposal {')
        crate.joinpath("src/main.rs").write_text(timed_out, encoding="utf-8")
        result = cargo("run")
        require(result.returncode != 0, "activation timeout was accepted")
        require("tools did not activate after storage publication" in result.stderr, result.stderr)
        for name in ("tools", "storage"):
            require(f"cleanup attempted: {name}" in result.stderr, result.stderr)
        require("cleanup failed:" not in result.stderr and "disposal failed:" not in result.stderr, result.stderr)
        crate.joinpath("src/main.rs").write_text("compile_error!(\"SOURCE_WAS_COMPILED\");", encoding="utf-8")
        cyclic = plan.replace('id = "storage"', 'id = "storage"\nrequires = [{ service = "example.storage" }]')
        crate.joinpath("cordis-plan.toml").write_text(cyclic, encoding="utf-8")
        result = cargo()
        require(result.returncode != 0, "cyclic plan was accepted")
        require("dependency cycle [storage]" in result.stderr, result.stderr)
        require("SOURCE_WAS_COMPILED" not in result.stderr, result.stderr)

        # Replace the plan after the CLI precheck; build.rs must reject the new input.
        crate.joinpath("cordis-plan.toml").write_text(plan, encoding="utf-8")
        result = run_cargo("build", "--locked", "-p", "cordis-build", "--bin", "cordis",
                           "--message-format=json", manifest=ROOT / "Cargo.toml")
        require(result.returncode == 0, "could not build CLI:\n" + result.stderr)
        artifacts = [json.loads(line) for line in result.stdout.splitlines()]
        executables = [Path(message["executable"]) for message in artifacts
                       if message.get("reason") == "compiler-artifact"
                       and message.get("target", {}).get("name") == "cordis"
                       and "bin" in message.get("target", {}).get("kind", [])
                       and message.get("executable")]
        require(len(executables) == 1, "Cargo did not report one CLI executable")
        cli = executables[0]
        replacement = crate / "cyclic-plan.toml"
        replacement.write_text(cyclic, encoding="utf-8")
        swap = crate / "replace_plan.py"
        swap.write_text('''from pathlib import Path
import subprocess, sys
manifest = Path(sys.argv[1])
manifest.with_name("cordis-plan.toml").write_bytes(manifest.with_name("cyclic-plan.toml").read_bytes())
raise SystemExit(subprocess.call(["cargo", "check", "--locked", "--manifest-path", str(manifest)]))
''', encoding="utf-8")
        result = run_owned([str(cli), "build", "--plan", str(crate / "cordis-plan.toml"), "--",
                            sys.executable, "-I", "-S", "-B", str(swap), str(crate / "Cargo.toml")],
                           cwd=ROOT, env=env, timeout=300)
        require(result.returncode != 0, "plan replaced after CLI precheck was accepted by build.rs")
        require("dependency cycle [storage]" in result.stderr, result.stderr)
        require("SOURCE_WAS_COMPILED" not in result.stderr, result.stderr)

        crate.joinpath("cordis-plan.toml").write_text(plan, encoding="utf-8")
        crate.joinpath("src/main.rs").write_text(original.replace('= "example.storage";', '= "wrong.name";'), encoding="utf-8")
        result = cargo()
        require(result.returncode != 0, "Service::NAME mismatch was accepted")
        require("Cordis plan Service::NAME mismatch" in result.stderr, result.stderr)

        crate.joinpath("cordis-plan.toml").write_text('''version = 1
[contracts]
a = "crate::A // realm service"
b = "crate::B /* optional service */"
c = "crate::MissingDisabledType"
[[external]]
service = "a"
realm = "left"
[[plugins]]
id = "active"
requires = [{ service = "a", realm = "left" }, { service = "a", realm = "right", optional = true }, { service = "b", optional = true }]
[[plugins]]
id = "off"
enabled = false
requires = [{ service = "c" }]
''', encoding="utf-8")
        crate.joinpath("src/main.rs").write_text('''use cordis_rs::{Runtime, Service};
struct A;
impl Service for A { const NAME: &'static str = "a"; }
struct B;
impl Service for B { const NAME: &'static str = "b"; }
mod checked { include!(concat!(env!("OUT_DIR"), "/dependencies.rs")); }
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let left = ctx.new_realm::<A>();
    let right = ctx.new_realm::<A>();
    let entries = checked::inject("active", |name, realm| match (name, realm) {
        ("a", "left") => left, ("a", "right") => right, _ => unreachable!(),
    }).entries();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].realm, Some(left));
    assert!(entries[0].required);
    assert_eq!(entries[1].realm, Some(right));
    assert!(!entries[1].required);
    assert_eq!(entries[2].name, "b");
    assert_eq!(entries[2].realm, None);
    assert!(!entries[2].required);
}
''', encoding="utf-8")
        result = cargo("run")
        if result.returncode:
            raise AssertionError("generated dependencies did not match runtime metadata:\n" + result.stderr)

        crate.joinpath("src/main.rs").write_text(original, encoding="utf-8")
        external = '''version = 1
[contracts]
"example.storage" = "crate::Storage"
[[external]]
service = "example.storage"
'''
        crate.joinpath("cordis-plan.toml").write_text(external, encoding="utf-8")
        result = cargo()
        if result.returncode:
            raise AssertionError("unconsumed external service did not compile:\n" + result.stderr)
        crate.joinpath("src/main.rs").write_text(original.replace('= "example.storage";', '= "wrong.name";'), encoding="utf-8")
        result = cargo()
        require(result.returncode != 0, "unconsumed external Service::NAME mismatch was accepted")
        require("Cordis plan Service::NAME mismatch" in result.stderr, result.stderr)
        print("Cargo dependency gate passed: automatic consumer activation, commented type paths, cycle before source compilation, plan replacement after CLI precheck, active/external Service::NAME mismatch, typed realm/optional metadata")


if __name__ == "__main__":
    with termination_guard():
        main()
