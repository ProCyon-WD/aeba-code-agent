//! An empty application profile with an explicitly installed Loader.
use cordis_loader::{LoaderConfig, LoaderPlugin, PluginLoader, native_image_diagnostics};
use cordis_rs::{FiberState, Runtime};
use serde_json::json;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(
        args.next()
            .ok_or("usage: empty_loader_host <empty plugins.json> [--check]")?,
    )
    .canonicalize()?;
    let check = args.next().is_some_and(|arg| arg == "--check");
    // guide:start empty-loader
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    assert!(root.loader().is_err());
    let owner = root
        .plugin(
            LoaderPlugin,
            LoaderConfig::new(path.parent().unwrap().into()),
        )
        .await?;
    assert_eq!(owner.state().state, FiberState::Active);
    let loader = root.get::<PluginLoader>()?.call(|l, _| l.clone())?;
    let tree = loader.configuration().unwrap();
    tree.load(0, path).await?;
    // guide:end empty-loader
    assert!(
        tree.root().is_empty(),
        "this example expects an empty profile"
    );
    assert!(loader.entries().is_empty());
    assert!(native_image_diagnostics().images.is_empty());
    println!(
        "EMPTY_LOADER_READY {}",
        json!({"business_entries":0,"native_images":0,"loader_active":true})
    );
    if !check {
        println!("Press Enter to stop the host.");
        tokio::task::spawn_blocking(|| std::io::stdin().read_line(&mut String::new())).await??;
    }
    let report = owner.dispose().await?;
    assert!(report.cleanup_failures.is_empty());
    assert!(runtime.snapshot().fibers.is_empty());
    Ok(())
}
