"""Exercise command-tree termination with real descendant processes."""
from pathlib import Path
from contextlib import ExitStack, contextmanager
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from cordis_process import WindowsJob, run_owned


def stop_test_process(process, job):
    if job:
        # Independent of run_owned's termination path, including its job object.
        job.kernel.TerminateJobObject(job.handle, 1)
    if process.returncode is None:
        if job:
            process.kill()
        else:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
    process.communicate(timeout=10)


@contextmanager
def tracked_processes(test):
    with ExitStack() as cleanup:
        job = WindowsJob() if os.name == "nt" else None
        if job:
            cleanup.callback(job.close)
        popen = subprocess.Popen
        processes = []

        def tracked_popen(*args, **kwargs):
            if not job:
                test.assertTrue(kwargs.get("start_new_session"))
            process = popen(*args, **kwargs)
            processes.append(process)
            cleanup.callback(stop_test_process, process, job)
            if job:
                job.assign(process.pid)
            return process

        with patch("cordis_process.subprocess.Popen", side_effect=tracked_popen):
            yield processes


class OwnedCommandTests(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "POSIX cancellation")
    def test_sigterm_during_spawn_waits_until_the_process_is_owned(self):
        with tracked_processes(self) as processes:
            spawn = subprocess.Popen

            def interrupted_spawn(*args, **kwargs):
                process = spawn(*args, **kwargs)
                os.kill(os.getpid(), signal.SIGTERM)
                return process

            with patch("cordis_process.subprocess.Popen", side_effect=interrupted_spawn):
                with self.assertRaises(SystemExit) as raised:
                    run_owned([sys.executable, "-B", "-c", "import time;time.sleep(60)"])
            self.assertEqual(raised.exception.code, 128 + signal.SIGTERM)
            self.assertTrue(processes)
            self.assertEqual(processes[0].returncode, -signal.SIGKILL)

    @unittest.skipUnless(os.name == "posix", "POSIX cancellation")
    def test_sigterm_reaps_command_tree_and_unwinds_fixture_cleanup(self):
        scripts = str(Path(__file__).resolve().parents[1])
        child = "import sys,time;from pathlib import Path;time.sleep(3);Path(sys.argv[1]).write_text('orphan')"
        parent = ("import os,subprocess,sys,time;from pathlib import Path;"
                  "subprocess.Popen([sys.executable,'-B','-c',sys.argv[1],sys.argv[3]]);"
                  "Path(sys.argv[2]).write_text(str(os.getpid()));time.sleep(60)")
        for outer_guard in (False, True):
            with self.subTest(outer_guard=outer_guard), tempfile.TemporaryDirectory(prefix="cordis-sigterm-") as directory:
                root = Path(directory)
                ready, marker = root / "ready", root / "orphan"
                bootstrap = f'''
from contextlib import nullcontext
from pathlib import Path
import sys, tempfile
sys.path.insert(0, {scripts!r})
from cordis_process import run_owned, termination_guard
with termination_guard() if {outer_guard!r} else nullcontext():
    with tempfile.TemporaryDirectory(prefix="fixture-", dir={directory!r}) as fixture:
        Path({str(root / 'fixture')!r}).write_text(fixture)
        run_owned([sys.executable, '-B', '-c', {parent!r}, {child!r}, {str(ready)!r}, {str(marker)!r}], timeout=15)
'''
                process = subprocess.Popen([sys.executable, "-B", "-c", bootstrap],
                                           start_new_session=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                try:
                    deadline = time.monotonic() + 5
                    while not ready.is_file() and process.poll() is None and time.monotonic() < deadline:
                        time.sleep(0.01)
                    self.assertTrue(ready.is_file(), "command did not become ready")
                    process.send_signal(signal.SIGTERM)
                    _, stderr = process.communicate(timeout=10)
                    self.assertEqual(process.returncode, 128 + signal.SIGTERM, stderr)
                    self.assertFalse(Path((root / "fixture").read_text()).exists())
                    time.sleep(3.2)
                    self.assertFalse(marker.exists(), "a descendant survived SIGTERM")
                finally:
                    if ready.is_file():
                        try:
                            os.killpg(int(ready.read_text()), signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                    stop_test_process(process, None)

    def test_unix_success_terminates_the_command_group(self):
        process = Mock(pid=900001, returncode=0)
        process.communicate.return_value = (b"done", b"")
        with patch("cordis_process.os.name", "posix"), \
                patch("cordis_process.subprocess.Popen", return_value=process) as popen, \
                patch("cordis_process.signal.SIGKILL", 9, create=True), \
                patch("cordis_process.os.killpg", create=True) as killpg:
            result = run_owned(["example-command"])
        self.assertEqual(result.stdout, "done")
        self.assertTrue(popen.call_args.kwargs["start_new_session"])
        killpg.assert_called_once_with(process.pid, 9)

    def test_captures_output_and_preserves_exit_status(self):
        result = run_owned([sys.executable, "-B", "-c",
                            "import sys;sys.stdout.buffer.write('完成'.encode('utf-8'));sys.stderr.write('error output');sys.exit(7)"],
                           timeout=10)
        self.assertEqual(result.returncode, 7)
        self.assertEqual(result.stdout, "完成")
        self.assertEqual(result.stderr, "error output")

    def test_timeout_reaps_descendants_even_after_parent_exit(self):
        child = "import sys,time;from pathlib import Path;time.sleep(5);Path(sys.argv[1]).write_text('orphan')"
        for parent_waits in [True, False]:
            with self.subTest(parent_waits=parent_waits), tempfile.TemporaryDirectory(prefix="cordis-process-") as directory, tracked_processes(self) as processes:
                marker = Path(directory) / "orphan"
                parent = ("import subprocess,sys,time;subprocess.Popen([sys.executable,'-B','-c',sys.argv[1],sys.argv[2]]);"
                          "print('ready',flush=True);" + ("time.sleep(60)" if parent_waits else ""))
                with self.assertRaises(subprocess.TimeoutExpired) as raised:
                    run_owned([sys.executable, "-B", "-c", parent, child, str(marker)], timeout=3)
                self.assertIn("ready", raised.exception.output or "")
                self.assertTrue(processes)
                for process in processes:
                    self.assertIsNotNone(process.returncode, "command parent was not waited for")
                time.sleep(5.2)
                self.assertFalse(marker.exists(), "a descendant survived the timeout")

    def test_success_reaps_descendants_with_redirected_output(self):
        child = "import sys,time;from pathlib import Path;time.sleep(5);Path(sys.argv[1]).write_text('orphan')"
        parent = ("import subprocess,sys;subprocess.Popen([sys.executable,'-B','-c',sys.argv[1],sys.argv[2]],"
                  "stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);print('ready')")
        with tempfile.TemporaryDirectory(prefix="cordis-process-") as directory, tracked_processes(self) as processes:
            marker = Path(directory) / "orphan"
            result = run_owned([sys.executable, "-B", "-c", parent, child, str(marker)], timeout=3)
            self.assertEqual(result.returncode, 0)
            self.assertIn("ready", result.stdout)
            for process in processes:
                self.assertIsNotNone(process.returncode)
            time.sleep(5.2)
            self.assertFalse(marker.exists(), "a descendant survived successful command completion")

    @unittest.skipUnless(os.name == "nt", "Windows job assignment")
    def test_failed_job_assignment_does_not_start_the_command(self):
        with tempfile.TemporaryDirectory(prefix="cordis-process-") as directory:
            marker = Path(directory) / "command-started"
            with patch("cordis_process.WindowsJob.assign", side_effect=RuntimeError("assignment failed")):
                with self.assertRaisesRegex(RuntimeError, "assignment failed"):
                    run_owned([sys.executable, "-B", "-c", "import sys;from pathlib import Path;Path(sys.argv[1]).touch()", str(marker)], timeout=10)
            self.assertFalse(marker.exists())


if __name__ == "__main__":
    unittest.main()
