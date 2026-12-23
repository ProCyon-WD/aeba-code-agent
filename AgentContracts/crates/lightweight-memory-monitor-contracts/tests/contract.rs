//! 契约测试：服务槽名称稳定，错误文本不含路径或取值，样本类型是可比较的普通值。

use cordis_rs::Service;
use lightweight_memory_monitor_contracts::services::MemorySamplingService;
use lightweight_memory_monitor_contracts::{
    HostMemory, LifecycleSample, LifecycleTrigger, MemorySample, ReadError, SampleRange, SelfMemory,
};

/// SDV for the stable service name
/// # Brief
/// Read the service name constant and compare it with the registered name.
#[test]
fn sdv_service_name_is_stable() {
    assert_eq!(
        "codeagent.observability.lightweightmemory",
        MemorySamplingService::NAME
    );
}

/// SDV for content-free error text
/// # Brief
/// Format both error variants and compare the fixed sentences.
#[test]
fn sdv_read_error_display_is_content_free() {
    assert_eq!(
        "memory counter is unavailable",
        ReadError::Unavailable.to_string()
    );
    assert_eq!(
        "memory counter value is invalid",
        ReadError::InvalidValue.to_string()
    );
}

/// SDV for plain sample values
/// # Brief
/// Build a periodic sample, a lifecycle sample and a range, then compare clones.
#[test]
fn sdv_sample_types_are_plain_values() {
    let taken_at = std::time::SystemTime::UNIX_EPOCH;
    let memory = SelfMemory {
        resident: 4096,
        virtual_size: 8192,
        resident_peak: Some(4608),
        data: Some(1024),
        faults_minor: Some(5),
        faults_major: Some(1),
        faults_total: Some(6),
    };
    let sample = MemorySample {
        seq: 1,
        taken_at,
        self_memory: Some(memory.clone()),
        host: Some(HostMemory {
            total: 100,
            available: 60,
            swap_total: None,
            swap_free: None,
        }),
        active_sessions: None,
        incomplete: true,
    };
    assert_eq!(sample, sample.clone());
    let lifecycle = LifecycleSample {
        trigger: LifecycleTrigger::Startup,
        taken_at,
        uptime_seconds: None,
        self_memory: Some(memory),
        active_sessions: Some(0),
    };
    assert_eq!(lifecycle, lifecycle.clone());
    assert_eq!(LifecycleTrigger::Shutdown, LifecycleTrigger::Shutdown);
    let range = SampleRange {
        start: taken_at,
        end: taken_at,
    };
    assert_eq!(range, range);
}
