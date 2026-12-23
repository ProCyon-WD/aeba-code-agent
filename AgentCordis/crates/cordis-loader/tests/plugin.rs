use cordis_loader::{
    BuildSpec, LoaderConfig, LoaderPlugin, NativeModuleSpec, PluginLoader, native_image_diagnostics,
};
use cordis_plugin_example_contracts::GreetingService;
use cordis_rs::{
    FiberState, Runtime,
    loader::{ConfigNode, ConfigTree, PluginModule},
};
use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct StateService(Arc<AtomicUsize>);
impl cordis_rs::Service for StateService {
    const NAME: &'static str = "test.persistent-state";
}
struct Stateful;
impl cordis_rs::Plugin for Stateful {
    type Config = Arc<AtomicUsize>;
    type Input = Self::Config;
    type PrepareError = std::convert::Infallible;
    type ApplyError = cordis_rs::ResourceError;
    fn name(&self) -> &str {
        "stateful"
    }
    fn prepare(&self, state: Self::Config) -> Result<Self::Input, Self::PrepareError> {
        Ok(state)
    }
    fn inject(&self, _: &Self::Input) -> cordis_rs::InjectSpec {
        cordis_rs::InjectSpec::none()
    }
    async fn apply(
        &self,
        ctx: cordis_rs::PluginRunContext,
        state: &Self::Input,
    ) -> Result<(), Self::ApplyError> {
        state.fetch_add(1, Ordering::SeqCst);
        ctx.provide(Arc::new(StateService(state.clone())))?;
        Ok(())
    }
}

#[tokio::test]
async fn prelinked_factory_can_keep_non_serializable_state_owned_by_the_host() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    let state = Arc::new(AtomicUsize::new(10));
    for name in ["state@1", "state@2"] {
        let state = state.clone();
        loader
            .register_builtin(
                name,
                PluginModule::from_factory(move |_| {
                    let prepared =
                        cordis_rs::PreparedPlugin::prepare(Stateful, state.clone()).unwrap();
                    Ok(cordis_rs::loader::PreparedModule::new(
                        move |live, location, id, enabled| {
                            Box::pin(async move {
                                Ok(live.insert_at(location, id, prepared, enabled).await?)
                            })
                        },
                    ))
                }),
            )
            .unwrap();
    }
    let tree = loader.configuration().unwrap();
    let first = ConfigNode::Plugin {
        id: "state".into(),
        module: "state@1".into(),
        config: json!(null),
        disabled: false,
    };
    tree.create(0, None, 0, first).await.unwrap();
    assert_eq!(state.load(Ordering::SeqCst), 11);
    let second = ConfigNode::Plugin {
        id: "state".into(),
        module: "state@2".into(),
        config: json!(null),
        disabled: false,
    };
    tree.replace(tree.snapshot().revision, "state".into(), second)
        .await
        .unwrap();
    assert!(
        root.get::<StateService>()
            .unwrap()
            .call(|s, _| Arc::ptr_eq(&state, &s.0))
            .unwrap()
    );
    owner.dispose().await.unwrap();
    assert_eq!(state.load(Ordering::SeqCst), 12);
    assert!(root.get::<StateService>().is_err());
}

fn node(module: &str, prefix: &str) -> ConfigNode {
    ConfigNode::Plugin {
        id: "greeting".into(),
        module: module.into(),
        config: json!({"prefix":prefix}),
        disabled: false,
    }
}
fn greeting(root: &cordis_rs::Context) -> String {
    root.get::<GreetingService>()
        .unwrap()
        .call(|s, _| (s.0)("world").unwrap())
        .unwrap()
}

#[tokio::test]
async fn rejected_factory_captures_are_dropped_outside_the_registration_lock() {
    struct Reenter {
        loader: PluginLoader,
        called: Arc<AtomicUsize>,
    }
    impl Drop for Reenter {
        fn drop(&mut self) {
            self.loader
                .register_builtin(
                    "after-drop",
                    PluginModule::new(cordis_plugin_example::plugin),
                )
                .unwrap();
            self.called.fetch_add(1, Ordering::SeqCst);
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    loader
        .register_builtin("taken", PluginModule::new(cordis_plugin_example::plugin))
        .unwrap();
    let called = Arc::new(AtomicUsize::new(0));
    let capture = Reenter {
        loader: loader.clone(),
        called: called.clone(),
    };
    let rejected = PluginModule::from_factory(move |_| {
        let _keep = &capture;
        Err(cordis_rs::loader::ModuleError::Configuration(
            "not called".into(),
        ))
    });
    assert!(loader.register_builtin("taken", rejected).is_err());
    assert_eq!(called.load(Ordering::SeqCst), 1);
    assert!(
        loader
            .module_catalog()
            .builtins()
            .iter()
            .any(|name| name == "after-drop")
    );
    owner.dispose().await.unwrap();
}

#[tokio::test]
async fn empty_file_configuration_has_no_business_instances_and_accepts_later_additions() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("plugins.json");
    std::fs::write(&path, r#"{"version":1,"root":[]}"#).unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    let tree = loader.configuration().unwrap();
    let empty = tree.load(0, path).await.unwrap();
    assert!(empty.tree.root().is_empty());
    assert!(loader.entries().is_empty());
    assert!(loader.module_catalog().graph().is_empty());
    assert!(root.get::<GreetingService>().is_err());
    assert!(native_image_diagnostics().images.is_empty());
    loader
        .register_builtin(
            "greeting@later",
            PluginModule::new(cordis_plugin_example::plugin),
        )
        .unwrap();
    assert!(loader.entries().is_empty());
    tree.create(empty.revision, None, 0, node("greeting@later", "later"))
        .await
        .unwrap();
    assert_eq!(greeting(&root), "v1: later world");
    owner.dispose().await.unwrap();
    assert!(runtime.snapshot().fibers.is_empty());
}

#[tokio::test]
async fn explicit_loader_manages_prelinked_plugins_on_a_static_host_and_disposes_its_tree() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    assert!(runtime.snapshot().fibers.is_empty());
    assert!(root.loader().is_err());
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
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
    assert_eq!(loader.module_catalog().builtins(), ["greeting@builtin"]);
    let tree = loader.configuration().unwrap();
    let config:ConfigTree=serde_json::from_value(json!({"version":1,"root":[{
        "kind":"group","id":"app","children":[{"kind":"plugin","id":"greeting","module":"greeting@builtin","config":{"prefix":"hello"}}]
    }]})).unwrap();
    tree.apply(0, config, directory.path().into())
        .await
        .unwrap();
    assert_eq!(greeting(&root), "v1: hello world");
    assert!(native_image_diagnostics().images.is_empty());
    assert!(!directory.path().join(".cordis-host").exists());
    owner.dispose().await.unwrap();
    assert!(root.get::<GreetingService>().is_err());
    assert!(runtime.snapshot().fibers.is_empty());
}

#[tokio::test]
async fn versioned_module_replacement_preserves_old_service_on_failed_prepare() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    for name in ["greeting@1", "greeting@2"] {
        loader
            .register_builtin(name, PluginModule::new(cordis_plugin_example::plugin))
            .unwrap();
    }
    let tree = loader.configuration().unwrap();
    tree.create(0, None, 0, node("greeting@1", "first"))
        .await
        .unwrap();
    let old = root.get::<GreetingService>().unwrap();
    assert!(
        tree.replace(
            tree.snapshot().revision,
            "greeting".into(),
            node("greeting@2", "")
        )
        .await
        .is_err()
    );
    assert_eq!(greeting(&root), "v1: first world");
    assert_eq!(
        old.call(|s, _| (s.0)("world").unwrap()).unwrap(),
        "v1: first world"
    );
    tree.replace(
        tree.snapshot().revision,
        "greeting".into(),
        node("greeting@2", "second"),
    )
    .await
    .unwrap();
    assert_eq!(greeting(&root), "v1: second world");
    assert!(old.call(|s, _| (s.0)("world")).is_err());
    assert_eq!(
        tree.store("greeting").unwrap().options,
        node("greeting@2", "second")
    );
    assert!(native_image_diagnostics().images.is_empty());
    owner.dispose().await.unwrap();
}

#[tokio::test]
async fn native_capabilities_are_checked_on_use_and_module_names_cannot_shadow_builtins() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let owner = root
        .plugin(LoaderPlugin, LoaderConfig::new(directory.path().into()))
        .await
        .unwrap();
    let loader = root
        .get::<PluginLoader>()
        .unwrap()
        .call(|l, _| l.clone())
        .unwrap();
    loader
        .register_builtin(
            "greeting@1",
            PluginModule::new(cordis_plugin_example::plugin),
        )
        .unwrap();
    assert!(
        loader
            .register_builtin(
                "greeting@1",
                PluginModule::new(cordis_plugin_example::plugin)
            )
            .is_err()
    );
    let manifest = directory.path().join("Cargo.toml");
    std::fs::write(&manifest, "[package]\nname='fixture'\nversion='0.1.0'\n").unwrap();
    let spec = BuildSpec {
        id: "source".into(),
        manifest: manifest.clone(),
        factory: "plugin".into(),
        prepared_factory: false,
        config: json!({}),
        offline: true,
    };
    assert!(
        loader
            .register_source("greeting@1".into(), spec.clone())
            .is_err()
    );
    loader
        .register_source("source@2".into(), spec.clone())
        .unwrap();
    assert!(
        loader
            .register_builtin("source@2", PluginModule::new(cordis_plugin_example::plugin))
            .is_err()
    );
    let artifact = directory.path().join("not-a-library.dll");
    std::fs::write(&artifact, "must not be passed to the OS loader").unwrap();
    let module = NativeModuleSpec {
        artifact,
        manifest,
        dependencies: Vec::new(),
    };
    assert!(
        loader
            .register_module("greeting@1".into(), module.clone())
            .is_err()
    );
    loader.register_module("artifact@2".into(), module).unwrap();
    let tree = loader.configuration().unwrap();
    tree.create(0, None, 0, node("greeting@1", "healthy"))
        .await
        .unwrap();
    let error = loader.build(&spec).await.unwrap_err();
    assert!(
        error.message.contains("host links Core statically"),
        "{error}"
    );
    assert!(
        tree.replace(
            tree.snapshot().revision,
            "greeting".into(),
            node("artifact@2", "bad")
        )
        .await
        .unwrap_err()
        .to_string()
        .contains("host links Core statically")
    );
    assert_eq!(greeting(&root), "v1: healthy world");
    assert!(native_image_diagnostics().images.is_empty());
    assert!(!directory.path().join(".cordis-artifacts").exists());
    assert!(!directory.path().join(".cordis-host").exists());
    owner.dispose().await.unwrap();
}
