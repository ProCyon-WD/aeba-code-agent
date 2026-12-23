"""Run the blocking Cordis checks on developer machines and CI runners."""
import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import errno
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

from cordis_api_audit.artifact_paths import intermediate_directory


ROOT = Path(__file__).resolve().parents[1]


def commands(suite, output):
    python = [sys.executable, '-B']
    if suite == 'native':
        return [
            ('toolchain', ['rustc', '-vV']),
            ('format', ['cargo', 'fmt', '--all', '--', '--check']),
            ('inventory-format', ['cargo', 'fmt', '--manifest-path', 'scripts/rust_api_inventory/Cargo.toml', '--', '--check']),
            ('test-layout', python + ['scripts/check_test_layout.py']),
            ('cordis-layers', python + ['scripts/check_cordis_layers.py']),
            ('python-tests', python + ['-m', 'unittest', 'discover', '-s', 'scripts/tests', '-p', 'test_*.py']),
            ('api-reference', python + ['scripts/cordis_api_audit/build_api_reference.py', '--check', '--work-dir', str(output / 'api')]),
            ('core-no-default', ['cargo', 'test', '--locked', '-p', 'cordis-rs', '--no-default-features']),
            ('static-plan-build', ['cargo', 'run', '--locked', '-p', 'cordis-build', '--bin', 'cordis', '--', 'build', '--plan', 'examples/plugins/cordis-static-plan/cordis-plan.toml', '--', 'cargo', 'run', '--locked', '-p', 'cordis-static-plan']),
            ('workspace-all-features', ['cargo', 'test', '--locked', '--workspace', '--all-features']),
            ('static-plan-gate', python + ['scripts/check_cordis_static_plan.py']),
            ('plugin-author', ['cargo', 'run', '--locked', '-p', 'cordis-rs', '--example', 'plugin_author', '--features', 'timer,environment']),
            ('tutorial', ['cargo', 'run', '--locked', '-p', 'cordis-rs', '--example', 'cordis_tutorial', '--', 'all']),
            ('tutorial-host', ['cargo', 'check', '--locked', '-p', 'cordis-loader', '--example', 'tutorial_host']),
            ('native-hmr', python + ['scripts/run_cordis_dev.py', '--package', 'cordis-loader', '--example', 'native_plugin_host', '--target-dir', 'target/cordis-native', '--', str(output / 'native-hmr')]),
            ('unified-loader', python + ['scripts/run_cordis_dev.py', '--package', 'cordis-loader', '--example', 'unified_loader_host', '--target-dir', 'target/cordis-native', '--', str(output / 'unified-loader')]),
            ('image-budget', python + ['scripts/run_cordis_dev.py', '--package', 'cordis-loader', '--example', 'image_limit_host', '--target-dir', 'target/cordis-native', '--', str(output / 'image-budget')]),
            ('dependency-watch', python + ['scripts/run_cordis_dev.py', '--package', 'cordis-loader', '--example', 'watch_dependency_host', '--target-dir', 'target/cordis-native', '--', str(output / 'dependency-watch')]),
            ('inventory-clippy', ['cargo', 'clippy', '--locked', '--manifest-path', 'scripts/rust_api_inventory/Cargo.toml', '--target-dir', 'target/cordis-api-inventory', '--all-targets', '--', '-D', 'warnings']),
            ('workspace-clippy', ['cargo', 'clippy', '--locked', '--workspace', '--all-targets', '--all-features', '--', '-D', 'warnings']),
        ]
    return [
        ('node-version', ['node', '--version']),
        ('oracle-install', ['npm', 'ci', '--prefix', 'scripts/cordis_api_audit/oracle', '--ignore-scripts', '--no-audit', '--no-fund']),
        ('ts-comparison', ['node', 'scripts/cordis_api_audit/oracle/verify.mjs']),
    ]


@contextmanager
def oracle_lock(root):
    lock = Path(root).resolve() / 'tmp/cordis-ci-oracle.lock'
    lock.parent.mkdir(parents=True, exist_ok=True)
    with lock.open('a+b') as handle:
        if os.name == 'nt':
            import msvcrt
            handle.seek(0, os.SEEK_END)
            if handle.tell() == 0:
                handle.write(b'0')
                handle.flush()
            while True:
                handle.seek(0)
                try:
                    msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
                    break
                except OSError as error:
                    if error.errno not in (errno.EACCES, errno.EAGAIN, errno.EDEADLK):
                        raise
                    time.sleep(0.1)
            try:
                yield
            finally:
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            import fcntl
            fcntl.flock(handle.fileno(), fcntl.LOCK_EX)
            try:
                yield
            finally:
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)


def run_steps(steps, root, output):
    steps = list(steps)
    if any(name in ('oracle-install', 'ts-comparison') for name, _ in steps):
        # npm ci replaces node_modules; protect installation and all its readers together.
        with oracle_lock(root):
            return _run_steps(steps, root, output)
    return _run_steps(steps, root, output)


def _run_steps(steps, root, output):
    output.mkdir(parents=True, exist_ok=True)
    summary = {'started_at': datetime.now(timezone.utc).isoformat(), 'status': 'running', 'steps': []}
    report = output / 'summary.json'
    report.write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')
    environment = os.environ.copy()
    environment.update(PYTHONIOENCODING='utf-8', CARGO_TERM_COLOR='never', RUST_BACKTRACE='1')
    environment.setdefault('NPM_CONFIG_CACHE', str(root / 'target/npm-cache'))
    for name, command in steps:
        print(f'[{name}] {subprocess.list2cmdline(command)}', flush=True)
        started = time.monotonic()
        # Resolve npm.cmd on Windows without a shell or PowerShell execution policy.
        executable = shutil.which(command[0]) or command[0]
        with (output / f'{name}.log').open('w', encoding='utf-8') as log:
            try:
                if name == 'ts-comparison':
                    # The oracle's child Cargo builds write diagnostics to stderr.
                    with (output / 'compat-v4.json').open('w', encoding='utf-8') as comparison:
                        result = subprocess.run([executable, *command[1:]], cwd=root, env=environment,
                                                stdout=comparison, stderr=log, check=False)
                else:
                    result = subprocess.run([executable, *command[1:]], cwd=root, env=environment,
                                            stdout=log, stderr=subprocess.STDOUT, check=False)
                code = result.returncode
            except OSError as error:
                log.write(str(error) + '\n')
                code = 127
        text = (output / f'{name}.log').read_text(encoding='utf-8', errors='replace')
        print(text, end='' if text.endswith('\n') else '\n', flush=True)
        summary['steps'].append({'name': name, 'exit_code': code, 'seconds': round(time.monotonic() - started, 2)})
        summary['status'] = 'failed' if code else 'running'
        report.write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')
        if code:
            print(f'FAILED: {name}; diagnostics: {output}', flush=True)
            return code if code > 0 else 1
    summary['status'] = 'passed'
    report.write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')
    print(f'PASSED: {len(steps)} checks; diagnostics: {output}', flush=True)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--suite', choices=['native', 'ts', 'all'], default='all')
    parser.add_argument('--output', type=Path, default=Path('tmp/cordis-ci'))
    options = parser.parse_args()
    output = intermediate_directory(ROOT, options.output)
    suites = ['native', 'ts'] if options.suite == 'all' else [options.suite]
    # Each attempt owns a fresh directory, so old HMR sources and logs cannot pass a rerun.
    run = output / datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ')
    for suite in suites:
        directory = run / suite
        code = run_steps(commands(suite, directory), ROOT, directory)
        if code:
            return code
    return 0


if __name__ == '__main__':
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    sys.exit(main())
