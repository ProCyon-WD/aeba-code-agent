//! `/context` 命令的入口契约：命令名、参数解析与命令执行归 context 插件。

use std::fmt;

/// `/context` 的命令名，命令注册方按此名称暴露入口。
pub const CONTEXT_COMMAND_NAME: &str = "context";

/// `/context` 的参数。当前命令无参数，保留结构化参数以便后续扩展。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextCommandArgs;

/// `/context` 参数解析失败。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextCommandError(pub String);

impl fmt::Display for ContextCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid /context argument: {}", self.0)
    }
}

impl std::error::Error for ContextCommandError {}

/// 解析 `/context` 命令参数：只接受空参数，未知参数原样报错。
pub fn parse_context_command(args: &str) -> Result<ContextCommandArgs, ContextCommandError> {
    let args = args.trim();
    if args.is_empty() {
        Ok(ContextCommandArgs)
    } else {
        Err(ContextCommandError(args.to_owned()))
    }
}
