//! 宿主与插件的兼容性错误。

use thiserror::Error;

#[derive(Debug, Error, Eq, PartialEq)]
pub enum HostCompatibilityError {
    #[error("host compatibility profile is invalid")]
    InvalidProfile,
    #[error("plugin API range {required} excludes host API {actual}")]
    HostApi { required: String, actual: String },
    #[error("plugin does not target host platform {actual}")]
    TargetPlatform { actual: String },
    #[error("plugin protocol {plugin} is incompatible with host protocol {host}")]
    Protocol { plugin: String, host: String },
}
