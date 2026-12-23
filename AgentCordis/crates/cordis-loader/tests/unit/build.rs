use super::tree;

#[test]
fn a_plugin_at_the_development_root_does_not_snapshot_its_host_artifact_cache() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("src")).unwrap();
    std::fs::write(root.path().join("src/lib.rs"), "pub fn plugin() {}\n").unwrap();
    std::fs::create_dir_all(root.path().join(".cordis-host/lib")).unwrap();
    std::fs::write(root.path().join(".cordis-host/lib/host.rlib"), [1, 2, 3]).unwrap();
    let snapshot = root.path().join(".cordis-artifacts/test/implementation");
    tree(root.path(), &snapshot).unwrap();
    assert!(snapshot.join("src/lib.rs").is_file());
    assert!(!snapshot.join(".cordis-host").exists());
    assert!(!snapshot.join(".cordis-artifacts").exists());
}

#[test]
fn failed_snapshot_cleanup_waits_for_the_last_inflight_copy_owner() {
    use super::BuildDirectory;
    use std::sync::{Arc, atomic::AtomicBool};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("generation");
    std::fs::create_dir(&path).unwrap();
    let staging = Arc::new(BuildDirectory {
        path: path.clone(),
        delivered: AtomicBool::new(false),
    });
    let copy = staging.clone();
    drop(staging);
    assert!(path.exists());
    std::fs::write(path.join("last-copy"), "complete").unwrap();
    drop(copy);
    assert!(!path.exists());
}
#[test]
fn native_input_tracking_includes_text_inputs_and_sibling_path_packages() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("plugin");
    let sibling = root.path().join("sibling");
    std::fs::create_dir(&plugin).unwrap();
    std::fs::create_dir(&sibling).unwrap();
    std::fs::write(plugin.join("prompt.txt"), "old").unwrap();
    std::fs::write(sibling.join("lib.rs"), "old").unwrap();
    let roots = vec![plugin.clone(), sibling.clone()];
    let first = super::input_state(&roots, true).unwrap();
    std::fs::write(plugin.join("prompt.txt"), "new").unwrap();
    assert_ne!(super::input_state(&roots, true).unwrap(), first);
    let second = super::input_state(&roots, true).unwrap();
    std::fs::write(sibling.join("lib.rs"), "new").unwrap();
    assert_ne!(super::input_state(&roots, true).unwrap(), second);
}

#[test]
fn native_input_tracking_includes_target_root_but_skips_nested_target() {
    let root = tempfile::tempdir().unwrap();
    let plugin = root.path().join("target");
    let source = plugin.join("lib.rs");
    let output = plugin.join("target/generated.rs");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    std::fs::write(&source, "original").unwrap();
    std::fs::write(&output, "generated").unwrap();
    let roots = [plugin];

    let baseline = super::input_state(&roots, true).unwrap();
    std::fs::write(&output, "regenerated").unwrap();
    assert_eq!(super::input_state(&roots, false).unwrap(), baseline);
    std::fs::write(&source, "edited").unwrap();
    let current = super::input_state(&roots, false).unwrap();
    assert_ne!(current, baseline);
    assert_eq!(super::input_state(&roots, true).unwrap(), current);
}
