#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/HookSource"))]
pub enum HookSource {
    #[serde(rename = "userSettings")]
    UserSettings,
    #[serde(rename = "additionalSettings")]
    AdditionalSettings,
    #[serde(rename = "projectSettings")]
    ProjectSettings,
    #[serde(rename = "localSettings")]
    LocalSettings,
    #[serde(rename = "pluginHook")]
    PluginHook,
    #[serde(rename = "sessionHook")]
    SessionHook,
    #[serde(rename = "builtinHook")]
    BuiltinHook,
}

#[doc = "Hook 事件类型"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum HookEntryEvent {
    #[serde(rename = "PreToolUse")]
    PreToolUse,
    #[serde(rename = "PostToolUse")]
    PostToolUse,
    #[serde(rename = "PostToolUseFailure")]
    PostToolUseFailure,
    #[serde(rename = "Notification")]
    Notification,
    #[serde(rename = "UserPromptSubmit")]
    UserPromptSubmit,
    #[serde(rename = "SessionStart")]
    SessionStart,
    #[serde(rename = "SessionEnd")]
    SessionEnd,
    #[serde(rename = "Stop")]
    Stop,
    #[serde(rename = "StopFailure")]
    StopFailure,
    #[serde(rename = "SubagentStart")]
    SubagentStart,
    #[serde(rename = "SubagentStop")]
    SubagentStop,
    #[serde(rename = "PreCompact")]
    PreCompact,
    #[serde(rename = "PostCompact")]
    PostCompact,
    #[serde(rename = "PermissionRequest")]
    PermissionRequest,
    #[serde(rename = "PermissionDenied")]
    PermissionDenied,
    #[serde(rename = "Setup")]
    Setup,
    #[serde(rename = "TeammateIdle")]
    TeammateIdle,
    #[serde(rename = "TaskCreated")]
    TaskCreated,
    #[serde(rename = "TaskCompleted")]
    TaskCompleted,
    #[serde(rename = "Elicitation")]
    Elicitation,
    #[serde(rename = "ElicitationResult")]
    ElicitationResult,
    #[serde(rename = "ConfigChange")]
    ConfigChange,
    #[serde(rename = "WorktreeCreate")]
    WorktreeCreate,
    #[serde(rename = "WorktreeRemove")]
    WorktreeRemove,
    #[serde(rename = "InstructionsLoaded")]
    InstructionsLoaded,
    #[serde(rename = "CwdChanged")]
    CwdChanged,
    #[serde(rename = "FileChanged")]
    FileChanged,
    #[serde(rename = "PreShellExecute")]
    PreShellExecute,
    #[serde(rename = "PostShellExecute")]
    PostShellExecute,
    #[serde(rename = "SessionCompacting")]
    SessionCompacting,
    #[serde(rename = "SessionCompactionAutocontinue")]
    SessionCompactionAutocontinue,
    #[serde(rename = "CommandExecuteBefore")]
    CommandExecuteBefore,
    #[serde(rename = "SystemPromptTransform")]
    SystemPromptTransform,
    #[serde(rename = "ChatMessage")]
    ChatMessage,
    #[serde(rename = "ChatParams")]
    ChatParams,
    #[serde(rename = "ChatHeaders")]
    ChatHeaders,
    #[serde(rename = "ToolDefinitionTransform")]
    ToolDefinitionTransform,
    #[serde(rename = "ExperimentalChatMessagesTransform")]
    ExperimentalChatMessagesTransform,
    #[serde(rename = "ExperimentalTextComplete")]
    ExperimentalTextComplete,
    #[serde(rename = "PostRewind")]
    PostRewind,
    #[serde(rename = "MessageDisplay")]
    MessageDisplay,
}

#[doc = "Shell interpreter. 'bash' uses your $SHELL (bash/zsh/sh); 'powershell' uses pwsh. Defaults to bash."]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum HookEntryConfigCommandShell {
    #[serde(rename = "bash")]
    Bash,
    #[serde(rename = "powershell")]
    Powershell,
}

#[doc = "Shell command hook type"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum HookEntryConfigCommandType {
    #[serde(rename = "command")]
    Command,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct HookEntryConfigCommand {
    #[doc = "If true, hook runs in background and wakes the model on exit code 2 (blocking error). Implies async."]
    #[serde(
        rename = "asyncRewake",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub async_rewake: Option<bool>,
    #[doc = "If true, hook runs in background without blocking"]
    #[serde(
        rename = "async",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_async: Option<bool>,
    #[doc = "If true, hook runs once and is removed after execution"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub once: Option<bool>,
    #[doc = "Custom status message to display in spinner while hook runs"]
    #[serde(
        rename = "statusMessage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub status_message: Option<String>,
    #[doc = "Timeout in seconds for this specific command"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub timeout: Option<f64>,
    #[doc = "Shell interpreter. 'bash' uses your $SHELL (bash/zsh/sh); 'powershell' uses pwsh. Defaults to bash."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub shell: Option<HookEntryConfigCommandShell>,
    #[doc = "PowerShell equivalent command. Used when shell is 'powershell' or when Git Bash is unavailable on Windows and this field is provided (explicit fallback — no implicit bash→powershell conversion). Ignored by older CodeAgentCLI versions (stripped as unknown field)."]
    #[serde(
        rename = "commandPowershell",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub command_powershell: Option<String>,
    #[doc = "Permission rule syntax to filter when this hook runs (e.g., \"Bash(git *)\"). Only runs if the tool call matches the pattern. Avoids spawning hooks for non-matching commands."]
    #[serde(
        rename = "if",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_if: Option<String>,
    #[doc = "Optional unique identifier for deduplication. Hooks with the same non-empty id under the same event and hook type are deduplicated to one (last-wins), regardless of source. Overrides content comparison in isHookEqual."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "Shell command to execute"]
    pub command: String,
    #[doc = "Shell command hook type"]
    #[serde(rename = "type")]
    pub field_type: HookEntryConfigCommandType,
}

#[doc = "LLM prompt hook type"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum HookEntryConfigPromptType {
    #[serde(rename = "prompt")]
    Prompt,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct HookEntryConfigPrompt {
    #[doc = "If true, hook runs once and is removed after execution"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub once: Option<bool>,
    #[doc = "Custom status message to display in spinner while hook runs"]
    #[serde(
        rename = "statusMessage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub status_message: Option<String>,
    #[doc = "Model to use for this prompt hook (e.g., \"codeagent-mainmodel-4-6\"). If not specified, uses the default small fast model."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[doc = "Timeout in seconds for this specific prompt evaluation"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub timeout: Option<f64>,
    #[doc = "Permission rule syntax to filter when this hook runs (e.g., \"Bash(git *)\"). Only runs if the tool call matches the pattern. Avoids spawning hooks for non-matching commands."]
    #[serde(
        rename = "if",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_if: Option<String>,
    #[doc = "Optional unique identifier for deduplication. Hooks with the same non-empty id under the same event and hook type are deduplicated to one (last-wins), regardless of source. Overrides content comparison in isHookEqual."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "Prompt to evaluate with LLM. Use $ARGUMENTS placeholder for hook input JSON."]
    pub prompt: String,
    #[doc = "LLM prompt hook type"]
    #[serde(rename = "type")]
    pub field_type: HookEntryConfigPromptType,
}

#[doc = "Agentic verifier hook type"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum HookEntryConfigAgentType {
    #[serde(rename = "agent")]
    Agent,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct HookEntryConfigAgent {
    #[doc = "If true, hook runs once and is removed after execution"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub once: Option<bool>,
    #[doc = "Custom status message to display in spinner while hook runs"]
    #[serde(
        rename = "statusMessage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub status_message: Option<String>,
    #[doc = "Model to use for this agent hook (e.g., \"codeagent-midmodel-4-6\"). If not specified, uses SmallModel."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[doc = "Timeout in seconds for agent execution (default 60)"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub timeout: Option<f64>,
    #[doc = "Permission rule syntax to filter when this hook runs (e.g., \"Bash(git *)\"). Only runs if the tool call matches the pattern. Avoids spawning hooks for non-matching commands."]
    #[serde(
        rename = "if",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_if: Option<String>,
    #[doc = "Optional unique identifier for deduplication. Hooks with the same non-empty id under the same event and hook type are deduplicated to one (last-wins), regardless of source. Overrides content comparison in isHookEqual."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "Prompt describing what to verify (e.g. \"Verify that unit tests ran and passed.\"). Use $ARGUMENTS placeholder for hook input JSON."]
    pub prompt: String,
    #[doc = "Agentic verifier hook type"]
    #[serde(rename = "type")]
    pub field_type: HookEntryConfigAgentType,
}

#[doc = "HTTP hook type"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum HookEntryConfigHttpType {
    #[serde(rename = "http")]
    Http,
}

#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct HookEntryConfigHttp {
    #[doc = "If true, hook runs once and is removed after execution"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub once: Option<bool>,
    #[doc = "Custom status message to display in spinner while hook runs"]
    #[serde(
        rename = "statusMessage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub status_message: Option<String>,
    #[doc = "Explicit list of environment variable names that may be interpolated in header values. Only variables listed here will be resolved; all other $VAR references are left as empty strings. Required for env var interpolation to work."]
    #[serde(
        rename = "allowedEnvVars",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub allowed_env_vars: Option<Vec<String>>,
    #[doc = "Additional headers to include in the request. Values may reference environment variables using $VAR_NAME or ${VAR_NAME} syntax (e.g., \"Authorization\": \"Bearer $MY_TOKEN\"). Only variables listed in allowedEnvVars will be interpolated."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub headers: Option<::std::collections::BTreeMap<String, String>>,
    #[doc = "Timeout in seconds for this specific request"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub timeout: Option<f64>,
    #[doc = "Permission rule syntax to filter when this hook runs (e.g., \"Bash(git *)\"). Only runs if the tool call matches the pattern. Avoids spawning hooks for non-matching commands."]
    #[serde(
        rename = "if",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_if: Option<String>,
    #[doc = "Optional unique identifier for deduplication. Hooks with the same non-empty id under the same event and hook type are deduplicated to one (last-wins), regardless of source. Overrides content comparison in isHookEqual."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "URL to POST the hook input JSON to"]
    #[schemars(extend("format" = "uri"))]
    pub url: String,
    #[doc = "HTTP hook type"]
    #[serde(rename = "type")]
    pub field_type: HookEntryConfigHttpType,
}
impl ::std::fmt::Debug for HookEntryConfigHttp {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("HookEntryConfigHttp")
            .field("once", &self.once)
            .field("status_message", &self.status_message)
            .field("allowed_env_vars", &self.allowed_env_vars)
            .field("timeout", &self.timeout)
            .field("field_if", &self.field_if)
            .field("id", &self.id)
            .field("url", &self.url)
            .field("field_type", &self.field_type)
            .finish_non_exhaustive()
    }
}

#[doc = "MCP tool hook type - calls a connected MCP server tool"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum HookEntryConfigMcpToolType {
    #[serde(rename = "mcp_tool")]
    McpTool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct HookEntryConfigMcpTool {
    #[doc = "If true, hook runs once and is removed after execution"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub once: Option<bool>,
    #[doc = "Custom status message to display in spinner while hook runs"]
    #[serde(
        rename = "statusMessage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub status_message: Option<String>,
    #[doc = "Timeout in seconds for this specific MCP tool call"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("exclusiveMinimum" = 0), required, transform = crate::openapi_support::without_number_format)]
    pub timeout: Option<f64>,
    #[doc = "Permission rule syntax to filter when this hook runs (e.g., \"Bash(git *)\"). Only runs if the tool call matches the pattern. Avoids spawning hooks for non-matching commands."]
    #[serde(
        rename = "if",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_if: Option<String>,
    #[doc = "Optional unique identifier for deduplication. Hooks with the same non-empty id under the same event and hook type are deduplicated to one (last-wins), regardless of source. Overrides content comparison in isHookEqual."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "Arguments object for the MCP tool. String values support ${path.to.value} substitution from the hook input JSON; nested objects and arrays are substituted recursively."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    #[schemars(transform = crate::openapi_support::open_properties)]
    pub input: Option<::std::collections::BTreeMap<String, ::serde_json::Value>>,
    #[doc = "Name of the MCP tool to call on the server"]
    pub tool: String,
    #[doc = "Name of the MCP server (must already be connected in the current session)"]
    pub server: String,
    #[doc = "MCP tool hook type - calls a connected MCP server tool"]
    #[serde(rename = "type")]
    pub field_type: HookEntryConfigMcpToolType,
}

#[doc = "hook 命令定义"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(transform = crate::openapi_support::exclusive_union)]
#[schemars(inline)]
pub enum HookEntryConfig {
    Command(HookEntryConfigCommand),
    Prompt(HookEntryConfigPrompt),
    Agent(HookEntryConfigAgent),
    Http(HookEntryConfigHttp),
    McpTool(HookEntryConfigMcpTool),
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/HookEntry"))]
pub struct HookEntry {
    #[doc = "Hook 事件类型"]
    pub event: HookEntryEvent,
    #[doc = "hook 命令定义"]
    pub config: HookEntryConfig,
    #[doc = "hook 来源"]
    pub source: crate::responses::hooks::HookSource,
    #[doc = "匹配模式（无 matcher 事件为 undefined）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub matcher: Option<String>,
    #[doc = "插件名（仅 pluginHook 来源）"]
    #[serde(
        rename = "pluginName",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub plugin_name: Option<String>,
}

#[doc = "Hook 事件类型"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum HookEventMetadataEvent {
    #[serde(rename = "PreToolUse")]
    PreToolUse,
    #[serde(rename = "PostToolUse")]
    PostToolUse,
    #[serde(rename = "PostToolUseFailure")]
    PostToolUseFailure,
    #[serde(rename = "Notification")]
    Notification,
    #[serde(rename = "UserPromptSubmit")]
    UserPromptSubmit,
    #[serde(rename = "SessionStart")]
    SessionStart,
    #[serde(rename = "SessionEnd")]
    SessionEnd,
    #[serde(rename = "Stop")]
    Stop,
    #[serde(rename = "StopFailure")]
    StopFailure,
    #[serde(rename = "SubagentStart")]
    SubagentStart,
    #[serde(rename = "SubagentStop")]
    SubagentStop,
    #[serde(rename = "PreCompact")]
    PreCompact,
    #[serde(rename = "PostCompact")]
    PostCompact,
    #[serde(rename = "PermissionRequest")]
    PermissionRequest,
    #[serde(rename = "PermissionDenied")]
    PermissionDenied,
    #[serde(rename = "Setup")]
    Setup,
    #[serde(rename = "TeammateIdle")]
    TeammateIdle,
    #[serde(rename = "TaskCreated")]
    TaskCreated,
    #[serde(rename = "TaskCompleted")]
    TaskCompleted,
    #[serde(rename = "Elicitation")]
    Elicitation,
    #[serde(rename = "ElicitationResult")]
    ElicitationResult,
    #[serde(rename = "ConfigChange")]
    ConfigChange,
    #[serde(rename = "WorktreeCreate")]
    WorktreeCreate,
    #[serde(rename = "WorktreeRemove")]
    WorktreeRemove,
    #[serde(rename = "InstructionsLoaded")]
    InstructionsLoaded,
    #[serde(rename = "CwdChanged")]
    CwdChanged,
    #[serde(rename = "FileChanged")]
    FileChanged,
    #[serde(rename = "PreShellExecute")]
    PreShellExecute,
    #[serde(rename = "PostShellExecute")]
    PostShellExecute,
    #[serde(rename = "SessionCompacting")]
    SessionCompacting,
    #[serde(rename = "SessionCompactionAutocontinue")]
    SessionCompactionAutocontinue,
    #[serde(rename = "CommandExecuteBefore")]
    CommandExecuteBefore,
    #[serde(rename = "SystemPromptTransform")]
    SystemPromptTransform,
    #[serde(rename = "ChatMessage")]
    ChatMessage,
    #[serde(rename = "ChatParams")]
    ChatParams,
    #[serde(rename = "ChatHeaders")]
    ChatHeaders,
    #[serde(rename = "ToolDefinitionTransform")]
    ToolDefinitionTransform,
    #[serde(rename = "ExperimentalChatMessagesTransform")]
    ExperimentalChatMessagesTransform,
    #[serde(rename = "ExperimentalTextComplete")]
    ExperimentalTextComplete,
    #[serde(rename = "PostRewind")]
    PostRewind,
    #[serde(rename = "MessageDisplay")]
    MessageDisplay,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/HookEventMetadata"))]
pub struct HookEventMetadata {
    #[doc = "Hook 事件类型"]
    pub event: HookEventMetadataEvent,
    #[doc = "事件简要说明"]
    pub summary: String,
    #[doc = "事件详细描述"]
    pub description: String,
    #[doc = "匹配字段名（无 matcher 事件为 undefined）"]
    #[serde(
        rename = "matcherField",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub matcher_field: Option<String>,
    #[doc = "匹配候选值列表（无 matcher 事件为 undefined）"]
    #[serde(
        rename = "matcherValues",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub matcher_values: Option<Vec<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum HookListResponseHookEventsItem {
    #[serde(rename = "PreToolUse")]
    PreToolUse,
    #[serde(rename = "PostToolUse")]
    PostToolUse,
    #[serde(rename = "PostToolUseFailure")]
    PostToolUseFailure,
    #[serde(rename = "Notification")]
    Notification,
    #[serde(rename = "UserPromptSubmit")]
    UserPromptSubmit,
    #[serde(rename = "SessionStart")]
    SessionStart,
    #[serde(rename = "SessionEnd")]
    SessionEnd,
    #[serde(rename = "Stop")]
    Stop,
    #[serde(rename = "StopFailure")]
    StopFailure,
    #[serde(rename = "SubagentStart")]
    SubagentStart,
    #[serde(rename = "SubagentStop")]
    SubagentStop,
    #[serde(rename = "PreCompact")]
    PreCompact,
    #[serde(rename = "PostCompact")]
    PostCompact,
    #[serde(rename = "PermissionRequest")]
    PermissionRequest,
    #[serde(rename = "PermissionDenied")]
    PermissionDenied,
    #[serde(rename = "Setup")]
    Setup,
    #[serde(rename = "TeammateIdle")]
    TeammateIdle,
    #[serde(rename = "TaskCreated")]
    TaskCreated,
    #[serde(rename = "TaskCompleted")]
    TaskCompleted,
    #[serde(rename = "Elicitation")]
    Elicitation,
    #[serde(rename = "ElicitationResult")]
    ElicitationResult,
    #[serde(rename = "ConfigChange")]
    ConfigChange,
    #[serde(rename = "WorktreeCreate")]
    WorktreeCreate,
    #[serde(rename = "WorktreeRemove")]
    WorktreeRemove,
    #[serde(rename = "InstructionsLoaded")]
    InstructionsLoaded,
    #[serde(rename = "CwdChanged")]
    CwdChanged,
    #[serde(rename = "FileChanged")]
    FileChanged,
    #[serde(rename = "PreShellExecute")]
    PreShellExecute,
    #[serde(rename = "PostShellExecute")]
    PostShellExecute,
    #[serde(rename = "SessionCompacting")]
    SessionCompacting,
    #[serde(rename = "SessionCompactionAutocontinue")]
    SessionCompactionAutocontinue,
    #[serde(rename = "CommandExecuteBefore")]
    CommandExecuteBefore,
    #[serde(rename = "SystemPromptTransform")]
    SystemPromptTransform,
    #[serde(rename = "ChatMessage")]
    ChatMessage,
    #[serde(rename = "ChatParams")]
    ChatParams,
    #[serde(rename = "ChatHeaders")]
    ChatHeaders,
    #[serde(rename = "ToolDefinitionTransform")]
    ToolDefinitionTransform,
    #[serde(rename = "ExperimentalChatMessagesTransform")]
    ExperimentalChatMessagesTransform,
    #[serde(rename = "ExperimentalTextComplete")]
    ExperimentalTextComplete,
    #[serde(rename = "PostRewind")]
    PostRewind,
    #[serde(rename = "MessageDisplay")]
    MessageDisplay,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/HookListResponse"))]
pub struct HookListResponse {
    pub success: bool,
    #[doc = "是否已全局禁用所有 hook"]
    #[serde(rename = "hooksDisabled")]
    pub hooks_disabled: bool,
    #[doc = "按事件分组的 hook 配置，仅包含有 hook 的事件"]
    #[schemars(schema_with = "hook_groups_schema")]
    pub events: ::std::collections::BTreeMap<String, Vec<crate::responses::hooks::HookEntry>>,
    #[doc = "全部 Hook 事件类型列表"]
    #[serde(rename = "hookEvents")]
    pub hook_events: Vec<HookListResponseHookEventsItem>,
    #[doc = "全部事件类型的元数据"]
    #[serde(rename = "eventMetadata")]
    pub event_metadata: Vec<crate::responses::hooks::HookEventMetadata>,
    #[doc = "hook 总数"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: f64,
}

#[doc = "GET /hooks (`hooks.list`). 200 application/json. Hook 列表"]
pub type HooksListResponse200 = crate::responses::hooks::HookListResponse;

fn hook_groups_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    use schemars::JsonSchema;
    type Groups = std::collections::BTreeMap<String, Vec<HookEntry>>;
    let mut groups = Groups::json_schema(generator);
    let names = HookListResponseHookEventsItem::json_schema(generator).to_value();
    groups.insert("required".into(), names["enum"].clone());
    groups.insert("propertyNames".into(), names);
    groups
}
