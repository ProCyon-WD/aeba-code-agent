"""Failures in the CI command runner must block the pipeline and retain evidence."""
import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run_cordis_ci import run_steps


class CiRunnerTests(unittest.TestCase):
    def test_ts_install_and_comparison_share_one_cross_process_lock(self):
        scripts = Path(__file__).resolve().parents[1]
        runner = '''
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from run_cordis_ci import run_steps
root, name = Path(sys.argv[2]), sys.argv[3]
(root / ('started-' + name)).touch()
install = "from pathlib import Path; import sys; p=Path(sys.argv[1]); p.joinpath('dependency').write_text(sys.argv[2]); p.joinpath('installed-'+sys.argv[2]).touch()"
compare = """
from pathlib import Path
import sys,time
p,name=Path(sys.argv[1]),sys.argv[2]
p.joinpath('comparing-'+name).touch()
deadline=time.monotonic()+15
while name=='first' and not p.joinpath('release').exists():
    if time.monotonic()>deadline: raise RuntimeError('release timeout')
    time.sleep(.02)
assert p.joinpath('dependency').read_text()==name, 'dependency replaced during comparison'
"""
raise SystemExit(run_steps([
    ('oracle-install', [sys.executable, '-c', install, str(root), name]),
    ('ts-comparison', [sys.executable, '-c', compare, str(root), name]),
], root, root / name))
'''
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            processes = []

            def wait_for(name):
                deadline = time.monotonic() + 10
                while not (root / name).exists():
                    if time.monotonic() > deadline:
                        self.fail(f'timed out waiting for {name}')
                    time.sleep(0.02)

            try:
                for name in ('first', 'second'):
                    processes.append(subprocess.Popen(
                        [sys.executable, '-B', '-c', runner, str(scripts), str(root), name],
                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True))
                    wait_for('comparing-first' if name == 'first' else 'started-second')
                time.sleep(0.3)
                self.assertFalse((root / 'installed-second').exists())
                (root / 'release').touch()
                for process in processes:
                    output, _ = process.communicate(timeout=20)
                    self.assertEqual(process.returncode, 0, output)
                self.assertTrue((root / 'comparing-second').exists())
            finally:
                (root / 'release').touch()
                for process in processes:
                    if process.poll() is None:
                        process.terminate()
                    process.communicate(timeout=20)

    def test_failed_install_releases_the_ts_lock(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            self.assertEqual(run_steps([
                ('oracle-install', [sys.executable, '-c', 'raise SystemExit(7)']),
            ], root, root / 'failed'), 7)
            self.assertEqual(run_steps([
                ('oracle-install', [sys.executable, '-c', 'raise SystemExit(0)']),
            ], root, root / 'retry'), 0)

    def test_failure_is_returned_and_later_commands_do_not_run(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            code = run_steps([
                ('failing', [sys.executable, '-c', 'print("regression"); raise SystemExit(7)']),
                ('later', [sys.executable, '-c', 'raise SystemExit(0)']),
            ], root, root / 'output')
            self.assertEqual(code, 7)
            report = json.loads((root / 'output/summary.json').read_text(encoding='utf-8'))
            self.assertEqual(report['status'], 'failed')
            self.assertEqual([step['name'] for step in report['steps']], ['failing'])
            self.assertIn('regression', (root / 'output/failing.log').read_text(encoding='utf-8'))
            self.assertFalse((root / 'output/later.log').exists())

    def test_missing_tool_fails_with_a_diagnostic(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            self.assertEqual(run_steps([('missing', ['cordis-ci-nonexistent-tool'])], root, root), 127)
            self.assertEqual(json.loads((root / 'summary.json').read_text(encoding='utf-8'))['status'], 'failed')
            self.assertTrue((root / 'missing.log').read_text(encoding='utf-8'))

    def test_success_keeps_the_ts_comparison_as_json(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            program = 'import sys; print("build diagnostics", file=sys.stderr); print("{\\"ok\\": true}")'
            self.assertEqual(run_steps([('ts-comparison', [sys.executable, '-c', program])], root, root), 0)
            self.assertEqual(json.loads((root / 'compat-v4.json').read_text(encoding='utf-8')), {'ok': True})
            self.assertIn('build diagnostics', (root / 'ts-comparison.log').read_text(encoding='utf-8'))
            self.assertEqual(json.loads((root / 'summary.json').read_text(encoding='utf-8'))['status'], 'passed')
