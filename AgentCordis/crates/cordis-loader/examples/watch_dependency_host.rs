//! Exercise path dependency recovery and discovery with an ordinary Plugin watch.
use cordis_loader::{BuildSpec, LoaderConfig, LoaderPlugin, PluginLoader, WatchHandle};
use cordis_plugin_example_contracts::GreetingService;
use cordis_rs::{Context, Runtime};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

fn greeting(root: &Context) -> Option<String> {
    root.get::<GreetingService>()
        .ok()?
        .call(|s, _| (s.0)("world").ok())
        .ok()?
}

async fn wait(root: &Context, watch: &mut WatchHandle, attempts: u64, expected: &str) {
    let result = tokio::time::timeout(Duration::from_secs(120), async {
        loop {
            let status = watch.status();
            eprintln!(
                "WATCH_DEPENDENCY {expected}: {status:?}; current={:?}",
                greeting(root)
            );
            if status.attempts >= attempts && !status.building {
                assert!(status.error.is_none(), "{status:?}");
                assert!(status.loaded.is_some(), "{status:?}");
                assert_eq!(greeting(root).as_deref(), Some(expected));
                break;
            }
            watch.changed().await.unwrap();
        }
    })
    .await;
    assert!(
        result.is_ok(),
        "{expected}: {:?}; current={:?}",
        watch.status(),
        greeting(root)
    );
}

async fn wait_for_initial_compile_error(watch: &mut WatchHandle) {
    tokio::time::timeout(Duration::from_secs(120), async {
        loop {
            let status = watch.status();
            if let Some(error) = status.error {
                assert!(error.contains("initial path dependency failure"), "{error}");
                assert_eq!(status.attempts, 1);
                assert!(status.loaded.is_none());
                break;
            }
            watch.changed().await.unwrap();
        }
    })
    .await
    .unwrap();
}

async fn assert_stable(watch: &WatchHandle, attempts: u64) {
    tokio::time::sleep(Duration::from_secs(1)).await;
    let status = watch.status();
    assert_eq!(status.attempts, attempts, "{status:?}");
    assert!(status.error.is_none(), "{status:?}");
}

fn dependency(directory: &std::path::Path, name: &str, source: &str) -> PathBuf {
    let helper = directory.join(name);
    std::fs::create_dir_all(helper.join("src")).unwrap();
    std::fs::write(
        helper.join("Cargo.toml"),
        format!("[workspace]\n[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
    )
    .unwrap();
    let path = helper.join("src/lib.rs");
    std::fs::write(&path, source).unwrap();
    path
}

#[tokio::main]
async fn main() {
    let directory = PathBuf::from(std::env::args_os().nth(1).expect("trusted directory"));
    std::fs::create_dir_all(directory.join("target/src")).unwrap();
    let directory = directory.canonicalize().unwrap();
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_owned();
    let original = workspace.join("examples/plugins/cordis-plugin");
    for name in ["lib.rs", "plugin.rs"] {
        std::fs::copy(
            original.join("src").join(name),
            directory.join("target/src").join(name),
        )
        .unwrap();
    }
    let core = workspace
        .join("crates/cordis-rs")
        .to_string_lossy()
        .replace('\\', "/");
    let contracts = original
        .join("contracts")
        .to_string_lossy()
        .replace('\\', "/");
    let manifest = directory.join("target/Cargo.toml");
    let manifest_text = format!(
        r#"[workspace]
[package]
name="dependency-watch-greeting"
version="0.1.0"
edition="2024"
[dependencies]
cordis-rs={{path="{core}"}}
cordis-plugin-example-contracts={{path="{contracts}"}}
serde={{version="1",features=["derive"]}}
initial-data={{path="../initial-data"}}
"#
    );
    std::fs::write(&manifest, &manifest_text).unwrap();
    let initial = dependency(
        &directory,
        "initial-data",
        "compile_error!(\"initial path dependency failure\");",
    );
    let source = directory.join("target/src/plugin.rs");
    let code = std::fs::read_to_string(&source).unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.clone()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    let spec = BuildSpec {
        id: "greeting".into(),
        manifest: manifest.clone(),
        factory: "plugin".into(),
        prepared_factory: false,
        config: json!({"prefix":"hello"}),
        offline: true,
    };
    let mut watch = loader.watch(spec).unwrap();
    wait_for_initial_compile_error(&mut watch).await;
    std::fs::write(initial, "pub const READY: bool = true;").unwrap();
    wait(&root, &mut watch, 2, "v1: hello world").await;
    assert_stable(&watch, 2).await;
    let helper = dependency(
        &directory,
        "watch-data",
        "pub const VERSION: &str = \"v6\";",
    );
    std::fs::write(
        &manifest,
        format!("{manifest_text}\nwatch-data={{path=\"../watch-data\"}}\n"),
    )
    .unwrap();
    std::fs::write(
        &source,
        code.replace(
            "const VERSION: &str = \"v1\";",
            "const VERSION: &str = watch_data::VERSION;",
        ),
    )
    .unwrap();
    wait(&root, &mut watch, 3, "v6: hello world").await;
    assert_stable(&watch, 3).await;
    std::fs::write(helper, "pub const VERSION: &str = \"v7\";").unwrap();
    wait(&root, &mut watch, 4, "v7: hello world").await;
    watch.stop();
    watch.stopped().await;
    owner.dispose().await.unwrap();
    println!("WATCH_DEPENDENCY_OK");
}
