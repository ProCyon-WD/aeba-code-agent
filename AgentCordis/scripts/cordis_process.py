"""Capture a command and clean up its process group or Windows job."""
from contextlib import contextmanager
import os
from pathlib import Path
import signal
import subprocess
import sys
import threading
import time


_launching = False
_pending_termination = None


def _terminate(signum, _frame):
    global _pending_termination
    signal.signal(signum, signal.SIG_IGN)
    _pending_termination = 128 + signum
    if not _launching:
        raise SystemExit(_pending_termination)


@contextmanager
def termination_guard():
    """Turn POSIX SIGTERM into unwinding; a repeated signal cannot skip cleanup."""
    global _pending_termination
    if os.name != "posix" or threading.current_thread() is not threading.main_thread():
        yield
        return
    previous = signal.getsignal(signal.SIGTERM)
    if previous is _terminate:
        yield
        return
    signal.signal(signal.SIGTERM, _terminate)
    try:
        yield
    finally:
        _pending_termination = None
        signal.signal(signal.SIGTERM, previous)


class WindowsJob:
    def __init__(self):
        import ctypes
        from ctypes import wintypes

        class BasicLimits(ctypes.Structure):
            _fields_ = [("process_time", ctypes.c_longlong), ("job_time", ctypes.c_longlong),
                        ("flags", wintypes.DWORD), ("min_working_set", ctypes.c_size_t),
                        ("max_working_set", ctypes.c_size_t), ("active_processes", wintypes.DWORD),
                        ("affinity", ctypes.c_size_t), ("priority", wintypes.DWORD),
                        ("scheduling", wintypes.DWORD)]

        class IOCounters(ctypes.Structure):
            _fields_ = [(name, ctypes.c_ulonglong) for name in
                        ("read_ops", "write_ops", "other_ops", "read_bytes", "write_bytes", "other_bytes")]

        class ExtendedLimits(ctypes.Structure):
            _fields_ = [("basic", BasicLimits), ("io", IOCounters),
                        ("process_memory", ctypes.c_size_t), ("job_memory", ctypes.c_size_t),
                        ("peak_process_memory", ctypes.c_size_t), ("peak_job_memory", ctypes.c_size_t)]

        class Accounting(ctypes.Structure):
            _fields_ = [(name, ctypes.c_longlong) for name in
                        ("user", "kernel", "period_user", "period_kernel")] + [
                        (name, wintypes.DWORD) for name in ("page_faults", "total", "active", "terminated")]

        self.ctypes, self.accounting = ctypes, Accounting
        self.kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        signatures = {
            "CreateJobObjectW": ([ctypes.c_void_p, wintypes.LPCWSTR], wintypes.HANDLE),
            "SetInformationJobObject": ([wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD], wintypes.BOOL),
            "QueryInformationJobObject": ([wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p], wintypes.BOOL),
            "OpenProcess": ([wintypes.DWORD, wintypes.BOOL, wintypes.DWORD], wintypes.HANDLE),
            "AssignProcessToJobObject": ([wintypes.HANDLE, wintypes.HANDLE], wintypes.BOOL),
            "TerminateJobObject": ([wintypes.HANDLE, wintypes.UINT], wintypes.BOOL),
            "CloseHandle": ([wintypes.HANDLE], wintypes.BOOL),
        }
        for name, (arguments, result) in signatures.items():
            function = getattr(self.kernel, name)
            function.argtypes, function.restype = arguments, result
        self.handle = self.kernel.CreateJobObjectW(None, None)
        if not self.handle:
            raise ctypes.WinError(ctypes.get_last_error())
        limits = ExtendedLimits()
        limits.basic.flags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; no breakaway.
        if not self.kernel.SetInformationJobObject(self.handle, 9, ctypes.byref(limits), ctypes.sizeof(limits)):
            error = ctypes.get_last_error()
            self.close()
            raise ctypes.WinError(error)

    def assign(self, pid):
        process = self.kernel.OpenProcess(0x0101, False, pid)  # SET_QUOTA | TERMINATE
        if not process:
            raise self.ctypes.WinError(self.ctypes.get_last_error())
        try:
            if not self.kernel.AssignProcessToJobObject(self.handle, process):
                raise self.ctypes.WinError(self.ctypes.get_last_error())
        finally:
            self.kernel.CloseHandle(process)

    def terminate(self):
        if not self.kernel.TerminateJobObject(self.handle, 1):
            raise self.ctypes.WinError(self.ctypes.get_last_error())
        deadline = time.monotonic() + 10
        while True:
            info = self.accounting()
            if not self.kernel.QueryInformationJobObject(self.handle, 1, self.ctypes.byref(info),
                                                        self.ctypes.sizeof(info), None):
                raise self.ctypes.WinError(self.ctypes.get_last_error())
            if info.active == 0:
                return
            if time.monotonic() >= deadline:
                raise RuntimeError("Windows command job did not terminate")
            time.sleep(0.01)

    def close(self):
        if self.handle:
            self.kernel.CloseHandle(self.handle)
            self.handle = None


def run_owned(command, *, cwd=None, env=None, timeout=300):
    with termination_guard():
        return _run_owned(command, cwd=cwd, env=env, timeout=timeout)


def _run_owned(command, *, cwd=None, env=None, timeout=300):
    global _launching
    if not command:
        raise ValueError("command must not be empty")
    job = WindowsJob() if os.name == "nt" else None
    process = None
    assigned = False
    try:
        arguments = ([sys.executable, "-I", "-S", "-B", str(Path(__file__).resolve()), "--child", *command]
                     if job else command)
        # Do not unwind Popen until its returned process has an owner.
        deferred = os.name == "posix" and threading.current_thread() is threading.main_thread()
        if deferred:
            _launching = True
        try:
            process = subprocess.Popen(arguments, cwd=cwd, env=env, stdin=subprocess.PIPE if job else subprocess.DEVNULL,
                                       stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                       start_new_session=not job,
                                       creationflags=subprocess.CREATE_NO_WINDOW if job else 0)
        finally:
            if deferred:
                _launching = False
        if deferred and _pending_termination is not None:
            raise SystemExit(_pending_termination)
        if job:
            # The proxy cannot spawn Cargo until it belongs to this job.
            job.assign(process.pid)
            assigned = True
        stdout, stderr = process.communicate(input=b"1" if job else None, timeout=timeout)
        if job:
            job.terminate()
        else:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        return subprocess.CompletedProcess(command, process.returncode,
                                           stdout.decode("utf-8", errors="replace"),
                                           stderr.decode("utf-8", errors="replace"))
    except BaseException as error:
        if process is not None:
            cleanup_error = None
            try:
                if job and assigned:
                    job.terminate()
                elif job:
                    process.kill()
                else:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
            except BaseException as failure:
                cleanup_error = failure
            finally:
                if job:
                    job.close()
            try:
                stdout, stderr = process.communicate(timeout=10)
                if isinstance(error, subprocess.TimeoutExpired):
                    error.output = stdout.decode("utf-8", errors="replace")
                    error.stderr = stderr.decode("utf-8", errors="replace")
            except BaseException as failure:
                cleanup_error = cleanup_error or failure
            if cleanup_error is not None:
                raise error from cleanup_error
        raise
    finally:
        if job:
            job.close()


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] != "--child" or sys.stdin.buffer.read(1) != b"1":
        raise SystemExit(2)
    raise SystemExit(subprocess.call(sys.argv[2:], stdin=subprocess.DEVNULL))
