use cordis_rs::{
    CleanupFailureKind, LifecycleError, PluginRunContext, PreparationError, Runtime,
    ServiceLookupError, sdk::FunctionPlugin,
};
use std::{error::Error, io, sync::Arc};

#[tokio::test]
async fn typed_causes_survive_grouping_and_fixed_diagnostics() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let first = FunctionPlugin::new("one", |_: PluginRunContext, _: Arc<()>| async {
        Err::<(), _>(io::Error::other("private failure"))
    });
    let second = FunctionPlugin::new("two", |_: PluginRunContext, _: Arc<()>| async {
        Err::<(), _>("bad".parse::<u32>().unwrap_err())
    });
    let mut keys = Vec::new();
    for plugin in [first, second] {
        let handle = root
            .spawn(cordis_rs::PreparedPlugin::prepare(plugin, ()).unwrap())
            .await
            .unwrap();
        let err = handle.ready().await.unwrap_err();
        keys.push(err.code());
        assert_eq!(cordis_rs::diagnostic_number(err.code()), Some(1002));
        assert_eq!(err.to_string(), "plugin activation failed");
        let mut cause: &(dyn Error + 'static) = &err;
        while let Some(next) = cause.source() {
            cause = next;
        }
        if keys.len() == 1 {
            assert_eq!(cause.to_string(), "private failure");
        } else {
            assert!(cause.downcast_ref::<std::num::ParseIntError>().is_some());
        }
        handle.dispose().await.unwrap();
    }
    assert_eq!(keys, ["cordis.activate", "cordis.activate"]);
}

#[test]
fn error_keys_do_not_use_plugin_text() {
    let denied = LifecycleError::UpdateDenied(Box::new(io::Error::other("private failure")));
    assert_eq!(denied.code(), "cordis.update_denied");
    assert!(!denied.to_string().contains("private failure"));
    assert!(denied.source().unwrap().is::<io::Error>());
    assert_eq!(
        PreparationError::Configuration(io::Error::other("bad input")).code(),
        "cordis.prepare"
    );
    assert_eq!(
        ServiceLookupError::Missing { name: "x" }.code(),
        "cordis.dependency.missing"
    );
    assert_eq!(
        CleanupFailureKind::Panicked.code(),
        "cordis.cleanup.panicked"
    );
    #[cfg(feature = "loader")]
    {
        use cordis_rs::loader::LoadError;
        assert_eq!(LoadError::Spawn(denied).code(), "cordis.update_denied");
        assert_eq!(LoadError::ResolverPanicked.code(), "cordis.load.resolve");
    }
}

#[test]
fn numeric_codes_are_namespaced_stable_and_independent_of_display() {
    use cordis_rs::diagnostic_number;
    let blocks: &[(u32, &str, &[&str])] = &[
        (
            1001,
            "",
            &[
                "prepare",
                "activate",
                "closing",
                "recursive_wait",
                "stale_change",
                "update_denied",
                "update_panicked",
                "driver_stopped",
                "event_scope",
            ],
        ),
        (
            2001,
            "dependency.",
            &[
                "control",
                "undeclared",
                "inactive",
                "invalid_name",
                "missing",
                "type_conflict",
                "mismatch",
            ],
        ),
        (
            3001,
            "cleanup.",
            &["action", "panicked", "cancelled", "recursive_wait"],
        ),
        (4001, "load.", &["placement", "group_config", "resolve"]),
    ];
    for &(first, prefix, keys) in blocks {
        for (i, key) in keys.iter().enumerate() {
            assert_eq!(
                diagnostic_number(&format!("cordis.{prefix}{key}")),
                Some(first + i as u32)
            );
        }
    }
    assert_eq!(diagnostic_number("cordis.load"), Some(4000));
    for unknown in [
        "plugin.activate",
        "插件启动失败",
        "plugin activation failed",
        "cordis.future",
    ] {
        assert_eq!(diagnostic_number(unknown), None);
    }
    #[cfg(feature = "loader")]
    {
        use cordis_rs::loader::{LoadError, PlanError};
        let err = LoadError::Spawn(LifecycleError::UpdateDenied(Box::new(io::Error::other(
            "sensitive",
        ))));
        assert_eq!(diagnostic_number(err.code()), Some(1006));
        assert!(!err.to_string().contains("sensitive"));
        assert_eq!(
            PlanError::MissingPluginKey.to_string(),
            "plugin key cannot be empty"
        );
    }
}
