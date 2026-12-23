//! Validate budget changes against ordinary Rust Plugin dylibs, without unloading.
use cordis_loader::{
    BuildSpec, LoaderConfig, LoaderPlugin, NativeModuleSpec, OperationStage, PluginLoader,
    native_image_diagnostics, set_native_image_limit,
};
use cordis_plugin_example_contracts::GreetingService;
use cordis_rs::{Runtime, ServiceVisibility, loader::ModuleRequest, sdk::PropertyContextExt};
use serde_json::json;
use std::path::{Path, PathBuf};

fn source(directory: &Path) -> PathBuf {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let implementation = workspace.join("examples/plugins/cordis-plugin");
    let target = directory.join("greeting/src");
    std::fs::create_dir_all(&target).unwrap();
    for name in ["lib.rs", "plugin.rs"] {
        std::fs::copy(implementation.join("src").join(name), target.join(name)).unwrap();
    }
    let core = workspace
        .join("crates/cordis-rs")
        .to_string_lossy()
        .replace('\\', "/");
    let contracts = implementation
        .join("contracts")
        .to_string_lossy()
        .replace('\\', "/");
    let manifest = directory.join("greeting/Cargo.toml");
    std::fs::write(
        &manifest,
        format!(
            r#"[workspace]
[package]
name="budget-greeting"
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

#[tokio::main]
async fn main() {
    let directory = PathBuf::from(std::env::args_os().nth(1).expect("trusted directory"));
    std::fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    assert_eq!(native_image_diagnostics().image_limit, 512);
    set_native_image_limit(1024).unwrap();
    assert_eq!(native_image_diagnostics().image_limit, 1024);
    set_native_image_limit(2).unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.clone()))
        .await
        .unwrap();
    let loader = root
        .reflect()
        .get::<PluginLoader>(ServiceVisibility::Published)
        .unwrap()
        .unwrap();
    let mut spec = BuildSpec {
        id: "greeting".into(),
        manifest: source(&directory),
        factory: "plugin".into(),
        prepared_factory: false,
        config: json!({"prefix":"first"}),
        offline: true,
    };
    loader.load(&spec).await.unwrap();
    spec.config = json!({"prefix":"second"});
    loader.replace(&spec).await.unwrap();
    let full = native_image_diagnostics();
    assert_eq!(full.images.len(), 2);
    let cached = full.images[0].path.clone();
    drop(full);
    loader
        .register_module(
            "cached".into(),
            NativeModuleSpec {
                artifact: cached,
                manifest: spec.manifest.clone(),
                dependencies: Vec::new(),
            },
        )
        .unwrap();
    let catalog = loader.module_catalog();
    let imported = catalog
        .import_from(ModuleRequest::new("cached", directory.clone()))
        .await
        .unwrap();
    let prepared = imported
        .exports
        .default
        .as_ref()
        .unwrap()
        .prepare(json!({"prefix":"reused"}))
        .unwrap();
    drop(prepared);
    catalog.invalidate(std::slice::from_ref(&imported.snapshot.location.key));
    drop(imported);
    assert_eq!(native_image_diagnostics().images.len(), 2);
    assert!(set_native_image_limit(1).is_err());
    assert!(set_native_image_limit(0).is_err());
    assert_eq!(native_image_diagnostics().image_limit, 2);
    let error = loader.replace(&spec).await.unwrap_err();
    assert_eq!(error.stage, OperationStage::Open);
    assert!(
        error.message.contains("image limit reached (2/2)"),
        "{error}"
    );
    {
        let service = root
            .reflect()
            .get::<GreetingService>(ServiceVisibility::Published)
            .unwrap()
            .unwrap();
        assert_eq!((service.0)("world").unwrap(), "v1: second world");
    }
    set_native_image_limit(3).unwrap();
    spec.config = json!({"prefix":"third"});
    loader.replace(&spec).await.unwrap();
    {
        let service = root
            .reflect()
            .get::<GreetingService>(ServiceVisibility::Published)
            .unwrap()
            .unwrap();
        assert_eq!((service.0)("world").unwrap(), "v1: third world");
    }
    assert_eq!(native_image_diagnostics().images.len(), 3);
    loader.unload("greeting").await.unwrap();
    owner.dispose().await.unwrap();
    let report = native_image_diagnostics();
    assert_eq!(report.images.len(), 3);
    set_native_image_limit(1024).unwrap();
    assert_eq!(native_image_diagnostics().images.len(), 3);
    println!(
        "IMAGE_LIMIT_OK {}",
        json!({"default":512,"configured":1024,"pinned":3,
        "reused_at_capacity":true,"overflow_preserved_service":true,"physical_unloading":false})
    );
}
