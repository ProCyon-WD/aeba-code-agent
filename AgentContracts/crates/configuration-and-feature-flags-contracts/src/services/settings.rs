//! Typed settings ports for internal plugins.
use crate::settings::{
    ConfigLayer, ConfigRead, ConfigSource, LayerHash, Registration, SettingsError,
    SettingsMutation, WorkspaceBinding, WorkspaceHandle, WritableSource, WriteFields, WriteResult,
};
use cordis_rs::Service;
use std::{future::Future, pin::Pin, sync::Arc};

pub type SettingsFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, SettingsError>> + Send + 'a>>;
pub trait SettingsBackend: Send + Sync + 'static {
    fn register_fields(&self, registration: Registration) -> Result<(), SettingsError>;
    fn bind_workspace(&self, binding: WorkspaceBinding) -> SettingsFuture<'_, BoundWorkspace>;
    fn read_config<'a>(
        &'a self,
        workspace: &'a WorkspaceHandle,
        source: Option<ConfigSource>,
    ) -> SettingsFuture<'a, ConfigRead>;
    fn write_fields<'a>(
        &'a self,
        workspace: &'a WorkspaceHandle,
        change: WriteFields,
    ) -> SettingsFuture<'a, WriteResult>;
    fn write_fields_as<'a>(
        &'a self,
        owner: &'a str,
        workspace: &'a WorkspaceHandle,
        change: WriteFields,
    ) -> SettingsFuture<'a, WriteResult>;
    fn read_config_as<'a>(
        &'a self,
        _owner: &'a str,
        _workspace: &'a WorkspaceHandle,
        _source: Option<ConfigSource>,
    ) -> SettingsFuture<'a, ConfigRead> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn read_user(&self) -> SettingsFuture<'_, ConfigLayer> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn read_user_as<'a>(&'a self, _owner: &'a str) -> SettingsFuture<'a, ConfigLayer> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn write_user<'a>(
        &'a self,
        _mutation: SettingsMutation,
        _expected_hash: Option<LayerHash>,
    ) -> SettingsFuture<'a, WriteResult> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn write_user_as<'a>(
        &'a self,
        _owner: &'a str,
        _mutation: SettingsMutation,
        _expected_hash: Option<LayerHash>,
    ) -> SettingsFuture<'a, WriteResult> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn apply_mutation<'a>(
        &'a self,
        _workspace: &'a WorkspaceHandle,
        _source: WritableSource,
        _mutation: SettingsMutation,
    ) -> SettingsFuture<'a, WriteResult> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
    fn apply_mutation_as<'a>(
        &'a self,
        _owner: &'a str,
        _workspace: &'a WorkspaceHandle,
        _source: WritableSource,
        _mutation: SettingsMutation,
    ) -> SettingsFuture<'a, WriteResult> {
        Box::pin(async { Err(SettingsError::Unavailable("operation not supported".into())) })
    }
}

macro_rules! settings_service {
    ($service:ident,$name:literal) => {
        #[derive(Clone)]
        pub struct $service(Arc<dyn SettingsBackend>);
        impl $service {
            pub fn new(backend: Arc<dyn SettingsBackend>) -> Self {
                Self(backend)
            }
        }
        impl Service for $service {
            const NAME: &'static str = $name;
        }
    };
}
settings_service!(ConfigSchemaRegistry, "codeagent.settings.registry");
settings_service!(SettingsProvider, "codeagent.settings.provider");
settings_service!(SettingsWriter, "codeagent.settings.writer");

impl ConfigSchemaRegistry {
    pub fn register_fields(&self, registration: Registration) -> Result<(), SettingsError> {
        self.0.register_fields(registration)
    }
}
impl SettingsProvider {
    /// Hosts derive this scope from the owning plugin, never from request JSON.
    pub fn for_owner(&self, trusted_owner: &str) -> ScopedSettingsProvider {
        ScopedSettingsProvider {
            backend: Arc::clone(&self.0),
            owner: trusted_owner.to_owned(),
        }
    }
    /// Keep the binding for the lifetime of the workspace; concurrent users share its cached snapshot.
    pub async fn bind_workspace(
        &self,
        binding: WorkspaceBinding,
    ) -> Result<BoundWorkspace, SettingsError> {
        self.0.bind_workspace(binding).await
    }
    pub async fn read_config(
        &self,
        workspace: &WorkspaceHandle,
        source: Option<ConfigSource>,
    ) -> Result<ConfigRead, SettingsError> {
        self.0.read_config(workspace, source).await
    }
    pub async fn read_user(&self) -> Result<ConfigLayer, SettingsError> {
        self.0.read_user().await
    }
}

#[derive(Clone)]
pub struct ScopedSettingsProvider {
    backend: Arc<dyn SettingsBackend>,
    owner: String,
}
impl ScopedSettingsProvider {
    pub async fn read_config(
        &self,
        workspace: &WorkspaceHandle,
        source: Option<ConfigSource>,
    ) -> Result<ConfigRead, SettingsError> {
        self.backend
            .read_config_as(&self.owner, workspace, source)
            .await
    }
    pub async fn read_user(&self) -> Result<ConfigLayer, SettingsError> {
        self.backend.read_user_as(&self.owner).await
    }
}

/// An open settings workspace. Its last binding releases the cached view and file watches.
#[must_use = "keep this binding while using the workspace settings"]
pub struct BoundWorkspace {
    handle: WorkspaceHandle,
    release: Box<dyn Fn(&WorkspaceHandle) + Send + Sync>,
}

impl BoundWorkspace {
    pub fn new(
        handle: WorkspaceHandle,
        release: impl Fn(&WorkspaceHandle) + Send + Sync + 'static,
    ) -> Self {
        Self {
            handle,
            release: Box::new(release),
        }
    }
}

impl std::ops::Deref for BoundWorkspace {
    type Target = WorkspaceHandle;
    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

impl Drop for BoundWorkspace {
    fn drop(&mut self) {
        (self.release)(&self.handle);
    }
}
impl SettingsWriter {
    /// Hosts derive this scope from the owning plugin, never from request JSON.
    pub fn for_owner(&self, trusted_owner: &str) -> ScopedSettingsWriter {
        ScopedSettingsWriter {
            backend: Arc::clone(&self.0),
            owner: trusted_owner.to_owned(),
        }
    }
    pub async fn write_fields(
        &self,
        workspace: &WorkspaceHandle,
        change: WriteFields,
    ) -> Result<WriteResult, SettingsError> {
        self.0.write_fields(workspace, change).await
    }
    pub async fn write_user(
        &self,
        mutation: SettingsMutation,
        expected_hash: Option<LayerHash>,
    ) -> Result<WriteResult, SettingsError> {
        self.0.write_user(mutation, expected_hash).await
    }
    pub async fn apply_mutation(
        &self,
        workspace: &WorkspaceHandle,
        source: WritableSource,
        mutation: SettingsMutation,
    ) -> Result<WriteResult, SettingsError> {
        self.0.apply_mutation(workspace, source, mutation).await
    }
}

#[derive(Clone)]
pub struct ScopedSettingsWriter {
    backend: Arc<dyn SettingsBackend>,
    owner: String,
}
impl ScopedSettingsWriter {
    pub async fn write_fields(
        &self,
        workspace: &WorkspaceHandle,
        change: WriteFields,
    ) -> Result<WriteResult, SettingsError> {
        self.backend
            .write_fields_as(&self.owner, workspace, change)
            .await
    }
    pub async fn write_user(
        &self,
        mutation: SettingsMutation,
        expected_hash: Option<LayerHash>,
    ) -> Result<WriteResult, SettingsError> {
        self.backend
            .write_user_as(&self.owner, mutation, expected_hash)
            .await
    }
    pub async fn apply_mutation(
        &self,
        workspace: &WorkspaceHandle,
        source: WritableSource,
        mutation: SettingsMutation,
    ) -> Result<WriteResult, SettingsError> {
        self.backend
            .apply_mutation_as(&self.owner, workspace, source, mutation)
            .await
    }
}
