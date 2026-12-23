use super::*;
use std::sync::Mutex;

#[test]
fn identifiers_reject_zero_and_format_as_w3c_hex() {
    assert_eq!(TraceId::from_bytes([0; 16]), None);
    assert_eq!(OperationId::new(0), None);
    let mut bytes = [0; 16];
    bytes[15] = 0xab;
    let trace = TraceId::from_bytes(bytes).unwrap();
    assert_eq!(trace.to_string(), "000000000000000000000000000000ab");
    let operation = OperationId::new(0x0102).unwrap();
    assert_eq!(operation.to_bytes(), [0, 0, 0, 0, 0, 0, 1, 2]);
    assert_eq!(operation.to_string(), "0000000000000102");
    assert!(TraceFlags::SAMPLED.is_sampled());
    assert!(!TraceFlags::default().is_sampled());
}

#[derive(Default)]
struct Phases(Mutex<Vec<EffectPhase>>);
impl LifecycleHooks for Phases {
    fn effect(&self, event: &EffectEvent<'_>) {
        self.0.lock().unwrap().push(event.phase);
    }
}

struct Panics;
impl LifecycleHooks for Panics {
    fn effect(&self, _: &EffectEvent<'_>) {
        panic!("hook failure");
    }
}

#[test]
fn effect_probes_report_completion_exactly_once() {
    let slot = Arc::new(HookSlot::default());
    let phases = Arc::new(Phases::default());
    slot.install(phases.clone()).unwrap();
    assert_eq!(
        slot.install(Arc::new(Phases::default())),
        Err(HooksInstalled)
    );

    let label: Arc<str> = "setup".into();
    EffectProbe::setup(slot.clone(), EffectId::allocate(), None, label.clone())
        .finish(EffectPhase::SetupFinished { succeeded: true });
    drop(EffectProbe::setup(
        slot.clone(),
        EffectId::allocate(),
        None,
        label.clone(),
    ));
    EffectProbe::cleanup(slot.clone(), EffectId::allocate(), None, label.clone())
        .finish(EffectPhase::CleanupFinished(CleanupOutcome::Completed));
    drop(EffectProbe::cleanup(
        slot,
        EffectId::allocate(),
        None,
        label,
    ));
    assert_eq!(
        *phases.0.lock().unwrap(),
        [
            EffectPhase::SetupStarted,
            EffectPhase::SetupFinished { succeeded: true },
            EffectPhase::SetupStarted,
            EffectPhase::SetupFinished { succeeded: false },
            EffectPhase::CleanupStarted,
            EffectPhase::CleanupFinished(CleanupOutcome::Completed),
            EffectPhase::CleanupStarted,
            EffectPhase::CleanupFinished(CleanupOutcome::Cancelled),
        ]
    );
}

#[test]
fn hook_panics_do_not_escape() {
    let slot = Arc::new(HookSlot::default());
    slot.install(Arc::new(Panics)).unwrap();
    EffectProbe::setup(slot, EffectId::allocate(), None, "x".into())
        .finish(EffectPhase::SetupFinished { succeeded: true });
}

#[test]
fn an_empty_slot_emits_nothing() {
    let slot = Arc::new(HookSlot::default());
    EffectProbe::setup(slot, EffectId::allocate(), None, "x".into())
        .finish(EffectPhase::SetupFinished { succeeded: false });
}

#[test]
fn a_pair_started_before_hooks_are_installed_is_not_reported() {
    let slot = Arc::new(HookSlot::default());
    let phases = Arc::new(Phases::default());
    let started = EffectProbe::cleanup(slot.clone(), EffectId::allocate(), None, "late".into());
    slot.install(phases.clone()).unwrap();
    started.finish(EffectPhase::CleanupFinished(CleanupOutcome::Completed));
    EffectProbe::setup(slot, EffectId::allocate(), None, "next".into())
        .finish(EffectPhase::SetupFinished { succeeded: true });
    assert_eq!(
        *phases.0.lock().unwrap(),
        [
            EffectPhase::SetupStarted,
            EffectPhase::SetupFinished { succeeded: true },
        ]
    );
}

struct PanicsInDrop;
impl Drop for PanicsInDrop {
    fn drop(&mut self) {
        panic!("payload drop failure");
    }
}

struct PanicsWithPayload;
impl LifecycleHooks for PanicsWithPayload {
    fn effect(&self, _: &EffectEvent<'_>) {
        std::panic::panic_any(PanicsInDrop);
    }
}

#[test]
fn a_hook_panic_payload_is_dropped_inside_the_boundary() {
    let slot = Arc::new(HookSlot::default());
    slot.install(Arc::new(PanicsWithPayload)).unwrap();
    EffectProbe::setup(slot.clone(), EffectId::allocate(), None, "x".into())
        .finish(EffectPhase::SetupFinished { succeeded: true });
    slot.emit(|hooks| {
        hooks.effect(&EffectEvent {
            effect: EffectId::allocate(),
            fiber_id: None,
            label: "x",
            phase: EffectPhase::SetupStarted,
        })
    });
}
