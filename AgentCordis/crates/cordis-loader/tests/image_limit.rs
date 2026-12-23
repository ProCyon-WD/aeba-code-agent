use cordis_loader::{native_image_diagnostics, set_native_image_limit};

#[test]
fn host_can_change_the_shared_budget_without_loading_or_unloading_images() {
    assert_eq!(native_image_diagnostics().image_limit, 512);
    for limit in [1024, 512, 1] {
        set_native_image_limit(limit).unwrap();
        let report = native_image_diagnostics();
        assert_eq!(report.image_limit, limit);
        assert!(report.images.is_empty());
    }
    assert!(set_native_image_limit(0).is_err());
    assert_eq!(native_image_diagnostics().image_limit, 1);
}
