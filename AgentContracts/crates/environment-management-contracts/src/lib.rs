//! 环境变量服务契约。调用方传入自己的 Cordis 运行上下文，由宿主确定访问身份。
mod declaration;
pub mod native;
pub mod services;

use cordis_rs::PluginRunContext;
use std::{
    ffi::{OsStr, OsString},
    io,
};

pub use declaration::{Declaration, Field, IntegerRule, Scope};
#[doc(hidden)]
pub use linkme;
pub use services::{EnvironmentProvider, EnvironmentRegistry, EnvironmentWriter};

/// 同一代次的三个服务共享后端，避免凭据值出现在注册目录中。
pub trait EnvironmentBackend: Send + Sync + 'static {
    #[track_caller]
    fn register_fields(&self, caller: &PluginRunContext, fields: &[Field]) -> io::Result<()>;
    fn catalog(&self) -> io::Result<Vec<Declaration>>;
    fn integer(&self, caller: &PluginRunContext, name: &str) -> io::Result<Option<u64>>;
    fn read(
        &self,
        caller: &PluginRunContext,
        scope: Scope,
        name: &str,
    ) -> io::Result<Option<OsString>>;
    fn write(
        &self,
        caller: &PluginRunContext,
        scope: Scope,
        name: &str,
        value: Option<&OsStr>,
    ) -> io::Result<()>;
}
