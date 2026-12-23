//! Nominal properties types used by SDK event envelopes.
mod private {
    pub trait Sealed {}
}

/// A named properties payload from the SDK event contract.
///
/// Raw JSON and application-defined payloads cannot satisfy this bound.
///
/// ```compile_fail
/// fn accept<T: core_wire::events::SdkEventProperties>(_: T) {}
/// accept(serde_json::json!({"sessionID": "s"}));
/// ```
pub trait SdkEventProperties: private::Sealed + serde::Serialize {
    /// The SDK discriminator paired with this payload, including its Serde wire name.
    fn event_type(&self) -> impl serde::Serialize;
}

macro_rules! event_properties {
    ($module:ident { $($properties:ident => $kind:ident::$variant:ident),+ $(,)? }) => {
        $(
            impl private::Sealed for super::$module::$properties {}

            impl SdkEventProperties for super::$module::$properties {
                fn event_type(&self) -> impl serde::Serialize {
                    super::$module::$kind::$variant
                }
            }
        )+
    };
}

event_properties!(account {
    EventAccountAddedProperties => EventAccountAddedType::AccountAdded,
    EventAccountRemovedProperties => EventAccountRemovedType::AccountRemoved,
    EventAccountSwitchedProperties => EventAccountSwitchedType::AccountSwitched,
});

event_properties!(background_tool_result {
    EventBackgroundToolTaskStartedProperties => EventBackgroundToolTaskStartedType::BackgroundToolResultStarted,
    EventBackgroundToolResultProperties => EventBackgroundToolResultType::BackgroundToolResultCompleted,
    EventBackgroundToolTaskTerminatedProperties => EventBackgroundToolTaskTerminatedType::BackgroundToolResultTerminated,
});

event_properties!(catalog {
    EventCatalogModelUpdatedProperties => EventCatalogModelUpdatedType::CatalogModelUpdated,
});

event_properties!(command {
    EventCommandExecutedProperties => EventCommandExecutedType::CommandExecuted,
});

event_properties!(compact_boundary {
    EventCompactBoundaryProperties => EventCompactBoundaryType::CompactBoundary,
});

event_properties!(component {
    EventComponentStatusUpdatedProperties => EventComponentStatusUpdatedType::ComponentStatusUpdated,
});

event_properties!(cron {
    EventCronTaskFiredProperties => EventCronTaskFiredType::CronTaskFired,
});

event_properties!(dream {
    EventDreamStartedProperties => EventDreamStartedType::DreamStarted,
    EventDreamProgressProperties => EventDreamProgressType::DreamProgress,
    EventDreamCompletedProperties => EventDreamCompletedType::DreamCompleted,
    EventDreamFailedProperties => EventDreamFailedType::DreamFailed,
    EventDreamAbortedProperties => EventDreamAbortedType::DreamAborted,
});

event_properties!(field_loop {
    EventLoopDetectedProperties => EventLoopDetectedType::LoopDetected,
});

event_properties!(file {
    EventFileEditedProperties => EventFileEditedType::FileEdited,
    EventFileWatcherUpdatedProperties => EventFileWatcherUpdatedType::FileWatcherUpdated,
});

event_properties!(file_history {
    EventFileHistoryUpdatedProperties => EventFileHistoryUpdatedType::FileHistoryUpdated,
});

event_properties!(global {
    EventGlobalConfigUpdatedProperties => EventGlobalConfigUpdatedType::GlobalConfigUpdated,
});

event_properties!(installation {
    EventInstallationUpdatedProperties => EventInstallationUpdatedType::InstallationUpdated,
});

event_properties!(lsp {
    EventLspUpdatedProperties => EventLspUpdatedType::LspUpdated,
});

event_properties!(mcp {
    EventMcpToolsChangedProperties => EventMcpToolsChangedType::McpToolsChanged,
    EventMcpConfigChangedProperties => EventMcpConfigChangedType::McpConfigChanged,
    EventMcpStatusProperties => EventMcpStatusType::McpStatus,
    EventMcpSessionUpdateProperties => EventMcpSessionUpdateType::McpSessionUpdate,
    EventMcpSessionReloadProperties => EventMcpSessionReloadType::McpSessionReload,
    EventMcpElicitationRequestProperties => EventMcpElicitationRequestType::McpElicitationRequest,
    EventMcpElicitationCompleteProperties => EventMcpElicitationCompleteType::McpElicitationComplete,
});

event_properties!(message {
    EventMessageUpdatedProperties => EventMessageUpdatedType::MessageUpdated,
    EventMessageCreatedProperties => EventMessageCreatedType::MessageCreated,
    EventMessageRemovedProperties => EventMessageRemovedType::MessageRemoved,
    EventMessagePartUpdatedProperties => EventMessagePartUpdatedType::MessagePartUpdated,
    EventMessagePartDeltaProperties => EventMessagePartDeltaType::MessagePartDelta,
});

event_properties!(model {
    EventModelChangedProperties => EventModelChangedType::ModelChanged,
    EventModelPermissionLostProperties => EventModelPermissionLostType::ModelPermissionLost,
    EventModelPermissionRestoredProperties => EventModelPermissionRestoredType::ModelPermissionRestored,
    EventModelCatalogEmptyProperties => EventModelCatalogEmptyType::ModelCatalogEmpty,
});

event_properties!(permission {
    EventPermissionAskedProperties => EventPermissionAskedType::PermissionAsked,
    EventPermissionRepliedProperties => EventPermissionRepliedType::PermissionReplied,
    EventPermissionModeChangedProperties => EventPermissionModeChangedType::PermissionModeChanged,
    EventPermissionRulesUpdatedProperties => EventPermissionRulesUpdatedType::PermissionRulesUpdated,
    EventPermissionTimeoutProperties => EventPermissionTimeoutType::PermissionTimeout,
    EventPermissionRequestedProperties => EventPermissionRequestedType::PermissionRequested,
});

event_properties!(plugin {
    EventPluginAddedProperties => EventPluginAddedType::PluginAdded,
});

event_properties!(providers {
    EventProvidersRefreshedProperties => EventProvidersRefreshedType::ProvidersRefreshed,
});

event_properties!(question {
    EventQuestionAskedProperties => EventQuestionAskedType::QuestionAsked,
    EventQuestionRepliedProperties => EventQuestionRepliedType::QuestionReplied,
    EventQuestionRejectedProperties => EventQuestionRejectedType::QuestionRejected,
});

event_properties!(queue {
    EventQueueStatusChangedProperties => EventQueueStatusChangedType::QueueStatusChanged,
});

event_properties!(review {
    EventReviewProgressWorkerStartedProperties => EventReviewProgressWorkerStartedType::ReviewProgressWorkerStarted,
    EventReviewProgressWorkerActivityProperties => EventReviewProgressWorkerActivityType::ReviewProgressWorkerActivity,
    EventReviewProgressWorkerFinishedProperties => EventReviewProgressWorkerFinishedType::ReviewProgressWorkerFinished,
    EventReviewProgressWorkerFailedProperties => EventReviewProgressWorkerFailedType::ReviewProgressWorkerFailed,
    EventReviewProgressMergeStartedProperties => EventReviewProgressMergeStartedType::ReviewProgressMergeStarted,
    EventReviewProgressMergeFinishedProperties => EventReviewProgressMergeFinishedType::ReviewProgressMergeFinished,
    EventReviewProgressReviewDirectCompleteProperties => EventReviewProgressReviewDirectCompleteType::ReviewProgressReviewDirectComplete,
    EventReviewProgressReviewCompletedProperties => EventReviewProgressReviewCompletedType::ReviewProgressReviewCompleted,
    EventReviewProgressReviewFailedProperties => EventReviewProgressReviewFailedType::ReviewProgressReviewFailed,
    EventReviewProgressReviewCancelledProperties => EventReviewProgressReviewCancelledType::ReviewProgressReviewCancelled,
});

event_properties!(sdk {
    EventSdkMessageProperties => EventSdkMessageType::SdkMessage,
});

event_properties!(server {
    EventServerHeartbeatProperties => EventServerHeartbeatType::ServerHeartbeat,
    EventServerInstanceDisposedProperties => EventServerInstanceDisposedType::ServerInstanceDisposed,
    EventServerReloadedProperties => EventServerReloadedType::ServerReloaded,
});

event_properties!(session {
    EventSessionCreatedProperties => EventSessionCreatedType::SessionCreated,
    EventSessionUpdatedProperties => EventSessionUpdatedType::SessionUpdated,
    EventSessionGoalUpdatedProperties => EventSessionGoalUpdatedType::SessionGoalUpdated,
    EventSessionDeletedProperties => EventSessionDeletedType::SessionDeleted,
    EventSessionErrorProperties => EventSessionErrorType::SessionError,
    EventSessionStatusProperties => EventSessionStatusType::SessionStatus,
    EventSessionIdleProperties => EventSessionIdleType::SessionIdle,
    EventSessionCompactedProperties => EventSessionCompactedType::SessionCompacted,
    EventSessionStateChangedProperties => EventSessionStateChangedType::SessionStateChanged,
    EventSessionHookOutputProperties => EventSessionHookOutputType::SessionHookOutput,
    EventSessionHookExecutionProperties => EventSessionHookExecutionType::SessionHookExecution,
    EventSessionCompletedProperties => EventSessionCompletedType::SessionCompleted,
    EventSessionRevertedProperties => EventSessionRevertedType::SessionReverted,
    EventSessionAbortedSilentProperties => EventSessionAbortedSilentType::SessionAbortedSilent,
    EventQueuedCommandConsumedProperties => EventQueuedCommandConsumedType::SessionQueuedCommandConsumed,
    EventQueuedCommandSnapshotProperties => EventQueuedCommandSnapshotType::SessionQueuedCommandSnapshot,
    EventSessionNextCompactionStartedProperties => EventSessionNextCompactionStartedType::SessionNextCompactionStarted,
    EventSessionNextCompactionDeltaProperties => EventSessionNextCompactionDeltaType::SessionNextCompactionDelta,
    EventSessionNextCompactionEndedProperties => EventSessionNextCompactionEndedType::SessionNextCompactionEnded,
    EventSessionNextToolInputStartedProperties => EventSessionNextToolInputStartedType::SessionNextToolInputStarted,
    EventSessionNextToolInputDeltaProperties => EventSessionNextToolInputDeltaType::SessionNextToolInputDelta,
    EventSessionNextToolInputEndedProperties => EventSessionNextToolInputEndedType::SessionNextToolInputEnded,
    EventSessionNextToolProgressProperties => EventSessionNextToolProgressType::SessionNextToolProgress,
});

event_properties!(streaming {
    EventStreamingFallbackProperties => EventStreamingFallbackType::StreamingFallback,
});

event_properties!(task {
    EventTaskStartedProperties => EventTaskStartedType::TaskStarted,
    EventTaskProgressProperties => EventTaskProgressType::TaskProgress,
    EventTaskNotificationProperties => EventTaskNotificationType::TaskNotification,
    EventTaskSubagentIdleProperties => EventTaskSubagentIdleType::TaskSubagentIdle,
});

event_properties!(team {
    EventTeamMemberModeChangedProperties => EventTeamMemberModeChangedType::TeamMemberModeChanged,
    EventTeamSandboxPermissionRequestProperties => EventTeamSandboxPermissionRequestType::TeamSandboxPermissionRequest,
    EventTeamSandboxPermissionResponseProperties => EventTeamSandboxPermissionResponseType::TeamSandboxPermissionResponse,
    EventTeamPermissionRequestProperties => EventTeamPermissionRequestType::TeamPermissionRequest,
    EventTeamPermissionResponseProperties => EventTeamPermissionResponseType::TeamPermissionResponse,
    EventTeamPlanApprovalRequestProperties => EventTeamPlanApprovalRequestType::TeamPlanApprovalRequest,
    EventTeamPlanApprovalResponseProperties => EventTeamPlanApprovalResponseType::TeamPlanApprovalResponse,
    EventTeamMemberStatusChangedProperties => EventTeamMemberStatusChangedType::TeamMemberStatusChanged,
    EventTeamMemberTerminatedProperties => EventTeamMemberTerminatedType::TeamMemberTerminated,
    EventTeamDeletedProperties => EventTeamDeletedType::TeamDeleted,
    EventTeamInboxMessageProperties => EventTeamInboxMessageType::TeamInboxMessage,
    EventTeamPermissionUpdateProperties => EventTeamPermissionUpdateType::TeamPermissionUpdate,
    EventTeamModeSetRequestProperties => EventTeamModeSetRequestType::TeamModeSetRequest,
});

event_properties!(thinking {
    EventThinkingChangedProperties => EventThinkingChangedType::ThinkingChanged,
});

event_properties!(todo {
    EventTodoUpdatedProperties => EventTodoUpdatedType::TodoUpdated,
});

event_properties!(tui {
    EventTuiPromptInjectRequestProperties => EventTuiPromptInjectRequestType::TuiPromptInjectRequest,
    EventTuiPromptAppendRequestProperties => EventTuiPromptAppendRequestType::TuiPromptAppendRequest,
});

event_properties!(vcs {
    EventVcsBranchUpdatedProperties => EventVcsBranchUpdatedType::VcsBranchUpdated,
});

event_properties!(verbose {
    EventVerboseChangedProperties => EventVerboseChangedType::VerboseChanged,
});

event_properties!(working_directories {
    EventWorkingDirectoriesUpdatedProperties => EventWorkingDirectoriesUpdatedType::WorkingDirectoriesUpdated,
});
