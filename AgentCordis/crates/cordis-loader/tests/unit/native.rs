use super::NativeImage;

#[test]
fn pinned_budgets_accept_512_and_1024_and_preserve_the_limit_on_rejection() {
    let mut registry = super::ImageRegistry {
        limit: 512,
        images: Vec::new(),
    };
    for id in 0..512 {
        registry.pin(format!("image-{id}.dll").into(), ()).unwrap();
    }
    registry.pin("image-0.dll".into(), ()).unwrap();
    assert_eq!(registry.images.len(), 512);
    assert!(registry.pin("overflow.dll".into(), ()).is_err());
    assert!(registry.set_limit(511).is_err());
    assert!(registry.set_limit(0).is_err());
    assert_eq!(registry.limit, 512);
    registry.set_limit(1024).unwrap();
    for id in 512..1024 {
        registry.pin(format!("image-{id}.dll").into(), ()).unwrap();
    }
    assert!(registry.pin("overflow.dll".into(), ()).is_err());
    assert!(registry.set_limit(512).is_err());
    assert_eq!(registry.images.len(), 1024);
    assert_eq!(registry.limit, 1024);
    registry.set_limit(1024).unwrap();
}

#[test]
fn concurrent_last_slot_admission_cannot_exceed_the_budget() {
    let mut registry = super::ImageRegistry {
        limit: 512,
        images: Vec::new(),
    };
    for id in 0..511 {
        registry.pin(format!("image-{id}.dll").into(), ()).unwrap();
    }
    let registry = std::sync::Arc::new(std::sync::Mutex::new(registry));
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(16));
    let handles: Vec<_> = (0..16)
        .map(|id| {
            let registry = registry.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                registry
                    .lock()
                    .unwrap()
                    .pin(format!("candidate-{id}.dll").into(), ())
                    .is_ok()
            })
        })
        .collect();
    let admitted = handles
        .into_iter()
        .filter_map(|h| h.join().unwrap().then_some(()))
        .count();
    assert_eq!(admitted, 1);
    assert_eq!(registry.lock().unwrap().images.len(), 512);
}

#[test]
fn incompatible_library_is_rejected_before_its_invalid_rust_factory_is_called() {
    let directory = tempfile::tempdir().unwrap();
    let library = directory
        .path()
        .join(format!("wrong_header{}", std::env::consts::DLL_SUFFIX));
    let output = std::process::Command::new("rustc")
        .args([
            "--crate-name",
            "cordis_wrong_header",
            "--crate-type",
            "cdylib",
            "--edition=2024",
        ])
        .arg(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/wrong_header.rs.txt"),
        )
        .arg("-o")
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let error = NativeImage::open(&library)
        .err()
        .expect("foreign build must fail before factory invocation");
    assert!(
        error.message.contains("different Rust/Core build"),
        "{error}"
    );
    assert_eq!(error.stage, crate::OperationStage::Open);
}
