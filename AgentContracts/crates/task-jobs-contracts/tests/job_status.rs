//! 任务状态的对内取值与对外投影。

use task_jobs_contracts::JobStatus;

/// 前台形态是在册任务的运行状态，对外与后台运行中的任务投影为同一个取值。
#[test]
fn foreground_projects_to_the_same_resource_status_as_running() {
    assert_eq!(JobStatus::Foreground.resource_status(), "running");
    assert_eq!(
        JobStatus::Foreground.resource_status(),
        JobStatus::Running.resource_status()
    );
}

/// 终态判定覆盖三种终态，运行中的各形态都不算终态。
#[test]
fn only_completed_failed_and_terminated_are_terminal() {
    for status in [
        JobStatus::Foreground,
        JobStatus::Running,
        JobStatus::Stopping,
    ] {
        assert!(!status.is_terminal(), "{status:?} should not be terminal");
    }
    for status in [
        JobStatus::Completed,
        JobStatus::Failed,
        JobStatus::Terminated,
    ] {
        assert!(status.is_terminal(), "{status:?} should be terminal");
    }
}
