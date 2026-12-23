//! Explicit configuration validation before native preparation or update.
//! Schema libraries can adapt their issues here without becoming core dependencies.
use crate::{
    FiberHandle, Plugin, PrepareError, PrepareUpdateError, PreparedChange, PreparedPlugin,
    panic_boundary,
};
use std::{error::Error, fmt, sync::Arc};

/// 标识配置校验失败位置的一段路径。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PathSegment {
    /// 对象中某个字段的名称。
    Field(String),
    /// 序列中某个元素的下标。
    Index(usize),
}

impl From<&str> for PathSegment {
    fn from(value: &str) -> Self {
        Self::Field(value.to_owned())
    }
}
impl From<String> for PathSegment {
    fn from(value: String) -> Self {
        Self::Field(value)
    }
}
impl From<usize> for PathSegment {
    fn from(value: usize) -> Self {
        Self::Index(value)
    }
}
impl fmt::Display for PathSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Field(value) => f.write_str(value),
            Self::Index(value) => value.fmt(f),
        }
    }
}

/// 单个配置问题的说明和位置。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationIssue {
    /// 解释未通过的校验条件。
    pub message: String,
    /// 从输入根节点定位到问题的路径。
    pub path: Vec<PathSegment>,
}
impl ValidationIssue {
    /// 创建尚未附加位置的校验问题。
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            path: Vec::new(),
        }
    }
    /// 为校验问题补充所在的路径段。
    pub fn at(mut self, path: impl IntoIterator<Item = PathSegment>) -> Self {
        self.path = path.into_iter().collect();
        self
    }
}

/// 一次配置校验收集的全部问题。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationError {
    issues: Arc<[ValidationIssue]>,
}
impl ValidationError {
    /// Preserve order and duplicates; an empty issue list is still a validation error.
    pub fn new(issues: impl IntoIterator<Item = ValidationIssue>) -> Self {
        Self {
            issues: issues.into_iter().collect(),
        }
    }
    /// 各处校验失败的位置及原因。
    pub fn issues(&self) -> &[ValidationIssue] {
        &self.issues
    }
    /// Human-readable dotted path. Use the segments, not this string, for UI lookup.
    pub fn format_path(path: &[PathSegment]) -> String {
        path.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}
impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid config:\n")?;
        for (index, issue) in self.issues.iter().enumerate() {
            if index != 0 {
                f.write_str("\n")?;
            }
            write!(f, "  - {}", issue.message)?;
            if !issue.path.is_empty() {
                write!(f, " (at {})", Self::format_path(&issue.path))?;
            }
        }
        Ok(())
    }
}
impl Error for ValidationError {}

/// 配置检查未能返回有效输入的原因。
#[derive(Debug, thiserror::Error)]
pub enum ValidationFailure {
    /// 校验器报告了具体输入问题。
    #[error("{0}")]
    Issues(#[from] ValidationError),
    /// 校验器本身发生 panic。
    #[error("configuration validator panicked")]
    Panicked,
}

/// 从原始配置到插件准备结果之间的错误。
#[derive(Debug, thiserror::Error)]
pub enum ConfigPrepareError<E: Error + Send + Sync + 'static> {
    /// 配置模式校验失败。
    #[error("configuration validation failed: {0}")]
    Validation(#[source] ValidationFailure),
    /// 通过校验后插件准备失败。
    #[error("plugin configuration preparation failed")]
    Preparation(#[source] E),
}

type Validator<I, O> = dyn Fn(I) -> Result<O, ValidationError> + Send + Sync + 'static;

/// A typed adapter, not a schema language or a second plugin host.
/// Input and output are local preparation values and need not be Send or Clone.
pub struct ConfigSchema<I, O> {
    validate: Arc<Validator<I, O>>,
}
impl<I, O> Clone for ConfigSchema<I, O> {
    fn clone(&self) -> Self {
        Self {
            validate: self.validate.clone(),
        }
    }
}
impl<I, O> ConfigSchema<I, O> {
    /// 用校验函数定义配置约束。
    pub fn new<F>(validate: F) -> Self
    where
        F: Fn(I) -> Result<O, ValidationError> + Send + Sync + 'static,
    {
        Self {
            validate: Arc::new(validate),
        }
    }
    /// 校验输入并区分配置问题和校验器异常。
    pub fn validate(&self, input: I) -> Result<O, ValidationFailure> {
        panic_boundary::run(|| (self.validate)(input))
            .map_err(|_| ValidationFailure::Panicked)?
            .map_err(ValidationFailure::Issues)
    }
    /// 先按模式检查配置，再准备插件。
    pub fn prepare<P: Plugin<Config = O>>(
        &self,
        plugin: P,
        input: I,
    ) -> Result<PreparedPlugin<P>, ConfigPrepareError<PrepareError<P>>> {
        let config = self
            .validate(input)
            .map_err(ConfigPrepareError::Validation)?;
        PreparedPlugin::prepare(plugin, config).map_err(ConfigPrepareError::Preparation)
    }
    /// 校验候选输入并为现有实例准备更新。
    pub fn prepare_update<P: Plugin<Config = O>>(
        &self,
        fiber: &FiberHandle,
        input: I,
    ) -> Result<PreparedChange<P>, ConfigPrepareError<PrepareUpdateError<P>>> {
        let config = self
            .validate(input)
            .map_err(ConfigPrepareError::Validation)?;
        fiber
            .prepare_update::<P>(config)
            .map_err(ConfigPrepareError::Preparation)
    }
}
