"""Ensure the acceptance gate fails closed under Python optimization."""
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tomllib
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "check_cordis_static_plan.py"
sys.path.insert(0, str(SCRIPT.parent))
import check_cordis_static_plan as gate


class StaticPlanGateTests(unittest.TestCase):
    def test_runs_use_separate_build_outputs_and_remove_them(self):
        targets = []

        def capture(command, **kwargs):
            targets.append(Path(kwargs["env"]["CARGO_TARGET_DIR"]))
            raise RuntimeError("captured build output")

        with patch.object(gate, "run_owned", side_effect=capture):
            for _ in range(2):
                with self.assertRaisesRegex(RuntimeError, "captured build output"):
                    gate.main()
        self.assertNotEqual(targets[0], targets[1])
        for target in targets:
            self.assertEqual(target.parent.parent, gate.ROOT / "tmp")
            self.assertTrue(target.parent.name.startswith("cordis-plan-gate-"))
            self.assertFalse(target.parent.exists())

    def test_manifest_paths_preserve_quotes_controls_and_unicode(self):
        path = PurePosixPath('cordis"review/back\\slash/space tab\tline\n🙂\x7f')
        self.assertEqual(tomllib.loads("path = " + gate.toml_path(path))["path"], path.as_posix())

    def test_optimized_gate_rejects_broken_results_and_changed_dependency_pins(self):
        for mode, expected in [("activation", "activation timeout was accepted"),
                               ("cycle", "cyclic plan was accepted"),
                               ("lock", "fixture dependencies differ from Cargo.lock")]:
            with self.subTest(mode=mode):
                bootstrap = f'''
from pathlib import Path
import runpy
import sys
from types import SimpleNamespace
from unittest.mock import patch
sys.path.insert(0, {str(SCRIPT.parent)!r})
calls = []
def cargo(command, **kwargs):
    calls.append(command)
    if len(calls) == 1:
        if command[1:6] != ["run", "--locked", "-p", "cordis-static-plan", "--manifest-path"]:
            raise RuntimeError("must prepare the locked workspace before offline pruning")
    if command[1] == "update" and {mode!r} == "lock":
        manifest = Path(command[-1])
        with manifest.with_name("Cargo.lock").open("a", encoding="utf-8") as output:
            output.write("\\n[[package]]\\nname = 'unexpected-package'\\nversion = '999.0.0'\\n")
    source = Path(command[-1]).parent / "src/main.rs"
    if {mode!r} == "cycle" and source.is_file() and "black_box(true)" in source.read_text(encoding="utf-8"):
        return SimpleNamespace(returncode=1, stderr="tools did not activate after storage publication\\ncleanup attempted: tools\\ncleanup attempted: storage", stdout="")
    return SimpleNamespace(returncode=0, stderr="", stdout="")
with patch("cordis_process.run_owned", side_effect=cargo):
    runpy.run_path({str(SCRIPT)!r}, run_name="__main__")
'''
                result = subprocess.run([sys.executable, "-O", "-B", "-c", bootstrap],
                                        capture_output=True, text=True, encoding="utf-8", errors="replace")
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(expected, result.stderr)


if __name__ == "__main__":
    unittest.main()
