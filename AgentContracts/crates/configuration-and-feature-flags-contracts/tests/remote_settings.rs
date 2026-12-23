use configuration_and_feature_flags_contracts::{
    RemoteSettingsBackend, RemoteSettingsChange, RemoteSettingsChanged, RemoteSettingsDocument,
    RemoteSettingsProvider, RemoteSettingsSnapshot, RemoteSettingsWriter, SettingsError,
};
use cordis_rs::{Event, Service};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[test]
fn snapshot_reads_literal_keys_and_preserves_json_types() {
    #[derive(Debug, Deserialize, PartialEq)]
    struct Limits {
        max: u8,
    }

    let mut snapshot = RemoteSettingsSnapshot::default();
    assert_eq!(snapshot.revision, 0);
    assert!(snapshot.data.is_empty());
    snapshot.data.extend([
        ("limits".into(), json!({"max": 5})),
        ("limits.max".into(), json!(0)),
        ("enabled".into(), json!("false")),
        ("disabled".into(), json!(false)),
        ("empty".into(), Value::Null),
    ]);
    assert_eq!(snapshot.get_as::<Limits>("limits"), Some(Limits { max: 5 }));
    assert_eq!(snapshot.get_or("limits.max", 9_u8), 0);
    assert_eq!(snapshot.get("/limits/max"), None);
    assert_eq!(snapshot.get_as::<bool>("enabled"), None);
    assert_eq!(snapshot.get_as::<String>("limits.max"), None);
    assert!(!snapshot.get_or("disabled", true));
    assert!(snapshot.get_or("enabled", true));
    assert_eq!(snapshot.get("empty"), Some(&Value::Null));
    assert_eq!(snapshot.get_or("missing", 42), 42);
}

struct Backend {
    current: Mutex<Result<Arc<RemoteSettingsSnapshot>, SettingsError>>,
}

impl RemoteSettingsBackend for Backend {
    fn snapshot(&self) -> Result<Arc<RemoteSettingsSnapshot>, SettingsError> {
        self.current.lock().unwrap().clone()
    }

    fn replace(&self, data: RemoteSettingsDocument) -> Result<u64, SettingsError> {
        let mut guard = self.current.lock().unwrap();
        let revision = guard.as_ref().map_err(Clone::clone)?.revision + 1;
        *guard = Ok(Arc::new(RemoteSettingsSnapshot { revision, data }));
        Ok(revision)
    }
}

#[test]
fn writer_replaces_and_clears_without_changing_held_snapshots() {
    let backend = Arc::new(Backend {
        current: Mutex::new(Ok(Arc::default())),
    });
    let reader = RemoteSettingsProvider::new(backend.clone());
    let writer = RemoteSettingsWriter::new(backend);
    let document = [("items".into(), json!([1, 2]))].into_iter().collect();
    assert_eq!(writer.replace(document), Ok(1));
    let snapshot = reader.snapshot().unwrap();
    assert_eq!(snapshot.revision, 1);
    assert_eq!(reader.get("items"), Ok(Some(json!([1, 2]))));
    assert_eq!(reader.get_as::<Vec<u8>>("items"), Ok(Some(vec![1, 2])));
    assert_eq!(reader.get_or("items", 7), Ok(7));

    assert_eq!(writer.clear(), Ok(2));
    assert_eq!(reader.get("items"), Ok(None));
    assert_eq!(snapshot.get("items"), Some(&json!([1, 2])));
}

#[test]
fn services_preserve_backend_errors_even_with_a_fallback() {
    let error = SettingsError::Unavailable("retired".into());
    let backend = Arc::new(Backend {
        current: Mutex::new(Err(error.clone())),
    });
    let reader = RemoteSettingsProvider::new(backend.clone());
    let writer = RemoteSettingsWriter::new(backend);
    assert_eq!(writer.clear(), Err(error.clone()));
    assert_eq!(reader.get("key"), Err(error.clone()));
    assert_eq!(reader.get_as::<bool>("key"), Err(error.clone()));
    assert_eq!(reader.get_or("key", false), Err(error));
}

#[test]
fn services_and_event_use_distinct_names_and_exact_keys() {
    assert_eq!(RemoteSettingsProvider::NAME, "codeagent.settings.remote");
    assert_eq!(
        RemoteSettingsWriter::NAME,
        "codeagent.settings.remote.writer"
    );
    assert_eq!(RemoteSettingsChanged::NAME, "settings.remote.changed");
    let change: <RemoteSettingsChanged as Event>::Args = RemoteSettingsChange {
        revision: 8,
        changed_keys: vec!["plugin.limit".into()],
        removed_keys: vec!["old".into()],
    };
    assert!(change.affects("plugin.limit"));
    assert!(change.affects("old"));
    assert!(!change.affects("plugin"));
    assert!(!change.affects("OLD"));
}
