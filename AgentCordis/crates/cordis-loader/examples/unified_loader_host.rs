//! One configuration tree starts a prelinked plugin and adopts a native successor.
use cordis_loader::{
    BuildSpec, LoaderConfig, LoaderPlugin, NativeModuleSpec, PluginLoader, native_image_diagnostics,
};
use cordis_plugin_example_contracts::GreetingService;
use cordis_rs::{
    Context, FiberState, Runtime,
    loader::{ConfigNode, ConfigTree, PluginModule},
};
use serde_json::json;
use std::path::{Path, PathBuf};

fn source(directory: &Path) -> PathBuf {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let example = workspace.join("examples/plugins/cordis-plugin");
    let target = directory.join("greeting/src");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::copy(example.join("src/lib.rs"), target.join("lib.rs")).unwrap();
    let code = std::fs::read_to_string(example.join("src/plugin.rs")).unwrap();
    std::fs::write(target.join("plugin.rs"), code.replace("\"v1\"", "\"v2\"")).unwrap();
    let core = workspace
        .join("crates/cordis-rs")
        .to_string_lossy()
        .replace('\\', "/");
    let contracts = example
        .join("contracts")
        .to_string_lossy()
        .replace('\\', "/");
    let manifest = directory.join("greeting/Cargo.toml");
    std::fs::write(
        &manifest,
        format!(
            r#"[workspace]
[package]
name="unified-greeting"
version="0.1.0"
edition="2024"
[dependencies]
cordis-rs={{path="{core}"}}
cordis-plugin-example-contracts={{path="{contracts}"}}
serde={{version="1",features=["derive"]}}
"#
        ),
    )
    .unwrap();
    manifest
}
fn entry(module: &str, prefix: &str, fail_apply: bool) -> ConfigNode {
    ConfigNode::Plugin {
        id: "greeting".into(),
        module: module.into(),
        config: json!({"prefix":prefix,"fail_apply":fail_apply}),
        disabled: false,
    }
}
fn current(root: &Context, expected: &str) {
    let value = root
        .get::<GreetingService>()
        .unwrap()
        .call(|s, _| (s.0)("world").unwrap())
        .unwrap();
    assert_eq!(value, expected);
}

#[tokio::main]
async fn main() {
    let directory = PathBuf::from(std::env::args_os().nth(1).expect("trusted directory"));
    std::fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    // guide:start unified-loader
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    assert!(root.loader().is_err());
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.clone()))
        .await
        .unwrap();
    assert_eq!(owner.state().state, FiberState::Active);
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    loader
        .register_builtin(
            "greeting@builtin",
            PluginModule::new(cordis_plugin_example::plugin),
        )
        .unwrap();
    let tree = loader.configuration().unwrap();
    let config: ConfigTree = serde_json::from_value(json!({"version":1,"root":[{
        "kind":"plugin","id":"greeting","module":"greeting@builtin","config":{"prefix":"builtin"}
    }]}))
    .unwrap();
    tree.apply(0, config, directory.clone()).await.unwrap();
    // guide:end unified-loader
    current(&root, "v1: builtin world");
    assert!(native_image_diagnostics().images.is_empty());
    assert!(!directory.join(".cordis-host").exists());

    let spec = BuildSpec {
        id: "greeting".into(),
        manifest: source(&directory),
        factory: "plugin".into(),
        prepared_factory: false,
        config: json!({"prefix":"native"}),
        offline: true,
    };
    let artifact = loader.build(&spec).await.unwrap();
    assert!(native_image_diagnostics().images.is_empty());
    loader
        .register_module(
            "greeting@2".into(),
            NativeModuleSpec {
                artifact,
                manifest: spec.manifest,
                dependencies: Vec::new(),
            },
        )
        .unwrap();
    current(&root, "v1: builtin world");
    assert!(
        tree.replace(
            tree.snapshot().revision,
            "greeting".into(),
            entry("greeting@2", "", false)
        )
        .await
        .is_err()
    );
    current(&root, "v1: builtin world");
    assert!(
        tree.replace(
            tree.snapshot().revision,
            "greeting".into(),
            entry("greeting@2", "reject", true)
        )
        .await
        .is_err()
    );
    current(&root, "v1: builtin world");
    let old = root.get::<GreetingService>().unwrap();
    // guide:start unified-update
    tree.replace(
        tree.snapshot().revision,
        "greeting".into(),
        entry("greeting@2", "updated", false),
    )
    .await
    .unwrap();
    // New calls resolve the current service; existing ServiceRefs keep their original provider.
    current(&root, "v2: updated world");
    assert!(old.call(|s, _| (s.0)("world")).is_err());
    // guide:end unified-update
    assert_eq!(native_image_diagnostics().images.len(), 1);
    assert_eq!(
        tree.store("greeting").unwrap().options,
        entry("greeting@2", "updated", false)
    );
    drop(old);
    owner.dispose().await.unwrap();
    assert!(root.get::<GreetingService>().is_err());
    assert!(runtime.snapshot().fibers.is_empty());
    drop(tree);
    drop(loader);
    let report = native_image_diagnostics();
    assert_eq!(report.images.len(), 1);
    println!(
        "UNIFIED_LOADER_OK {}",
        json!({"builtin_images":0,"final_pinned_images":1,"prepared_failure_preserved_old":true,
        "apply_failure_restored_old":true,"pid_unchanged":true,"physical_unloading":false})
    );
}
