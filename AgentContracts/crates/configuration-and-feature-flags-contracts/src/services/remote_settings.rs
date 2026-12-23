//! In-process access to a separately published, unregistered JSON document.
use crate::settings::SettingsError;
use cordis_rs::{Event, Service};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::sync::Arc;

pub type RemoteSettingsDocument = Map<String, Value>;

/// Hold a single snapshot when reading multiple keys from the same revision.
#[derive(Clone, Default)]
pub struct RemoteSettingsSnapshot {
    pub revision: u64,
    pub data: RemoteSettingsDocument,
}

impl RemoteSettingsSnapshot {
    /// Look up a literal top-level key, including any dots or slashes.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }

    /// Missing keys and values that do not deserialize as `T` return `None`.
    pub fn get_as<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        T::deserialize(self.get(key)?).ok()
    }

    pub fn get_or<T: DeserializeOwned>(&self, key: &str, fallback: T) -> T {
        self.get_as(key).unwrap_or(fallback)
    }
}

pub trait RemoteSettingsBackend: Send + Sync + 'static {
    fn snapshot(&self) -> Result<Arc<RemoteSettingsSnapshot>, SettingsError>;

    /// Replace the entire document and return the resulting revision.
    fn replace(&self, document: RemoteSettingsDocument) -> Result<u64, SettingsError>;
}

#[derive(Clone)]
pub struct RemoteSettingsProvider(Arc<dyn RemoteSettingsBackend>);

impl RemoteSettingsProvider {
    pub fn new(backend: Arc<dyn RemoteSettingsBackend>) -> Self {
        Self(backend)
    }

    pub fn snapshot(&self) -> Result<Arc<RemoteSettingsSnapshot>, SettingsError> {
        self.0.snapshot()
    }

    pub fn get(&self, key: &str) -> Result<Option<Value>, SettingsError> {
        Ok(self.snapshot()?.get(key).cloned())
    }

    pub fn get_as<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, SettingsError> {
        Ok(self.snapshot()?.get_as(key))
    }

    /// Use the fallback for missing or incompatible values. Backend errors propagate.
    pub fn get_or<T: DeserializeOwned>(&self, key: &str, fallback: T) -> Result<T, SettingsError> {
        Ok(self.snapshot()?.get_or(key, fallback))
    }
}

impl Service for RemoteSettingsProvider {
    const NAME: &'static str = "codeagent.settings.remote";
}

#[derive(Clone)]
pub struct RemoteSettingsWriter(Arc<dyn RemoteSettingsBackend>);

impl RemoteSettingsWriter {
    pub fn new(backend: Arc<dyn RemoteSettingsBackend>) -> Self {
        Self(backend)
    }

    pub fn replace(&self, document: RemoteSettingsDocument) -> Result<u64, SettingsError> {
        self.0.replace(document)
    }

    pub fn clear(&self) -> Result<u64, SettingsError> {
        self.replace(RemoteSettingsDocument::new())
    }
}

impl Service for RemoteSettingsWriter {
    const NAME: &'static str = "codeagent.settings.remote.writer";
}

/// Top-level keys affected by a publication. Read values from the provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteSettingsChange {
    pub revision: u64,
    pub changed_keys: Vec<String>,
    pub removed_keys: Vec<String>,
}

impl RemoteSettingsChange {
    pub fn affects(&self, key: &str) -> bool {
        self.changed_keys
            .iter()
            .chain(&self.removed_keys)
            .any(|k| k == key)
    }
}

/// A global notification sent after a remote snapshot is published.
pub struct RemoteSettingsChanged;

impl Event for RemoteSettingsChanged {
    const NAME: &'static str = "settings.remote.changed";
    type Args = RemoteSettingsChange;
    type Output = ();
}
