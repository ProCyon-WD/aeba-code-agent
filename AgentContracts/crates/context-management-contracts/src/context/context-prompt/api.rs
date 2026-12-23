//! context-prompt 的业务 trait 接口。

use super::PromptSectionHandle;
use super::{HookHandle, PostSystemPromptHook, PromptError, PromptOpts, PromptSection};
use crate::BoxFuture;
use crate::SessionId;

/// context-prompt 的业务接口，提供系统提示词的组装、段落与 hook 注册及模板管理。
pub trait ContextPromptApi: Send + Sync {
    /// 组装系统提示段数组：解析静态段、按 `priority` 升序插入的已注册段落与动态段（并行解析，普通段命中分段缓存、易失段每轮重算），过滤空段后在组装尾部经 transform 扩展 hook 与后置 hook 调整。
    /// 已注册系统提示词模板时以其替代内置默认模板；custom / append / agent 替换链不进本接口，由 `get_request_context` 组装时表达。
    /// # 参数
    /// - `session_id`：目标会话 ID，限定分段缓存的会话作用域。
    /// - `opts`：组装成分，含工具清单（决定工具相关段门控）、模型、附加工作目录、MCP server 连接清单（`mcp_instructions` 段依赖）与工作目录。
    /// # 返回值
    /// `Ok`：系统提示段数组；transform hook 异常时为未改写的原提示词，`CODEAGENT3_SIMPLE` 为真时为仅含产品名、CWD 与日期的极简提示。`Err(PromptError::BuildFailed)`：段落求值失败且无法回退。
    fn get_system_prompt<'a>(
        &'a self,
        session_id: &'a SessionId,
        opts: PromptOpts,
    ) -> BoxFuture<'a, Result<Vec<String>, PromptError>>;

    /// 注册后置 hook。每次系统提示词组装结束时调用后置 hook，允许调整最终段落数组。
    /// # 参数
    /// - `hook`：后置 hook，接收完整段落数组与组装选项并返回最终段落数组。
    /// # 返回值
    /// `Ok`：用于注销的 hook 句柄；`Err(PromptError::AlreadyRegistered)`：同一 hook 已注册。
    fn register_post_system_prompt_hook(
        &self,
        hook: PostSystemPromptHook,
    ) -> Result<HookHandle, PromptError>;

    /// 注销后置 hook。
    /// # 参数
    /// - `handle`：注册时返回的 hook 句柄。
    /// # 返回值
    /// 句柄已注销或本就不存在时返回 `Ok(())`。
    fn unregister_post_system_prompt_hook(&self, handle: HookHandle) -> Result<(), PromptError>;

    /// 注册系统提示词段落。按 priority 升序插入系统提示词组装序列。
    /// # 参数
    /// - `section`：提示词段落，含优先级与按组装选项生成文本的函数。
    /// # 返回值
    /// `Ok`：用于注销的段落句柄；`Err(PromptError::AlreadyRegistered)`：同一句柄已存在。
    fn register_section(&self, section: PromptSection) -> Result<PromptSectionHandle, PromptError>;

    /// 注销系统提示词段落。
    /// # 参数
    /// - `handle`：注册时返回的段落句柄。
    /// # 返回值
    /// 句柄已注销或本就不存在时返回 `Ok(())`。
    fn unregister_section(&self, handle: PromptSectionHandle) -> Result<(), PromptError>;

    /// 注册系统提示词模板替换：直接替换整个内置默认提示词模板，注册后 `get_system_prompt` 使用该模板替代内置默认模板。
    /// # 参数
    /// - `template`：完整的系统提示词模板文本。
    /// # 返回值
    /// 成功返回 `Ok(())`。
    fn register_system_prompt_template(&self, template: String) -> Result<(), PromptError>;

    /// 使会话的段落缓存失效（压缩 / 清理链消费），同时清除 beta header 锁存，下次 `get_system_prompt` 时各段全量重算。
    /// # 参数
    /// - `session_id`：目标会话 ID。
    /// # 返回值
    /// 成功返回 `Ok(())`。
    fn invalidate_sections(&self, session_id: &SessionId) -> Result<(), PromptError>;
}
