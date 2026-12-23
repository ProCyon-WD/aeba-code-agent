//! Prefetch before polling the load plan, with bounded blocking file access.
use cordis_rs::{
    PluginRunContext, PreparedPlugin, Runtime,
    loader::{EntrySpec, LoadOutcome, LoadPlanBuilder, PreparedLoad},
    sdk::FunctionPlugin,
};
use std::{collections::HashMap, convert::Infallible, error::Error, io, sync::Arc};
use tokio::{runtime::Handle, sync::Semaphore};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

async fn prefetch(limit: Arc<Semaphore>, filename: &'static str) -> Result<String> {
    let permit = limit.acquire_owned().await?;
    Ok(tokio::task::spawn_blocking(move || {
        // A cancelled waiter must not release capacity while the read is still running.
        let _permit = permit;
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(filename))
    })
    .await??)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let budget = Arc::new(Semaphore::new(1));
    let mut builder = LoadPlanBuilder::new();
    let root = builder.root();
    let skipped = builder.add_entry(root, EntrySpec::new("disabled", ()).disabled(true))?;
    let missing = builder.add_entry(root, EntrySpec::new("missing", ()))?;
    let manifest = builder.add_entry(root, EntrySpec::new("manifest", ()))?;
    let source = builder.add_entry(root, EntrySpec::new("source", ()))?;

    // Prefetch only enabled inputs. Keep failures local to their entries.
    let (toml, rust) = tokio::join!(
        prefetch(budget.clone(), "Cargo.toml"),
        prefetch(budget, "src/lib.rs")
    );
    let unavailable = Err(io::Error::other("fixture: no input").into());
    let mut prepared = HashMap::new();
    for (id, key, input) in [
        (missing, "missing", unavailable),
        (manifest, "manifest", toml),
        (source, "source", rust),
    ] {
        let plugin =
            FunctionPlugin::new(key, |_: PluginRunContext, input: Arc<String>| async move {
                assert!(!input.is_empty());
                Ok::<_, Infallible>(())
            });
        let result =
            input.and_then(|text| Ok(PreparedLoad::new(PreparedPlugin::prepare(plugin, text)?)));
        prepared.insert(id, result);
    }

    let runtime = Runtime::new(Handle::current());
    let report = builder
        .build()
        .execute(&runtime.context(), Handle::current(), |entry| {
            assert_ne!(entry.id(), skipped);
            prepared
                .remove(&entry.id())
                .expect("one result per enabled entry")
        })
        .await;
    assert!(prepared.is_empty());
    assert_eq!(report.len(), 4);
    assert!(matches!(report[0].outcome, LoadOutcome::Disabled));
    assert!(matches!(
        report[1].outcome,
        LoadOutcome::Failed(cordis_rs::loader::LoadError::Resolve(_))
    ));
    for entry in report.into_iter().skip(2).rev() {
        let LoadOutcome::Mounted(handle) = entry.outcome else {
            panic!("prefetched entry did not mount");
        };
        assert_eq!(handle.ready().await?.state, cordis_rs::FiberState::Active);
        handle.dispose().await?;
    }
    Ok(())
}
