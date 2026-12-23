//! `TranscriptApi::session_exists` 与 `SessionApi::session_exists` 的缺省实现：契约只声明接口，
//! 缺省一律返回「不支持」，存在性判定由 Core 的转录层与会话层实现。

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use context_management_contracts::session::{
    AppendMessageError, CloseReport, CreateSessionParams, CrossProjectResumeResult,
    DeleteMessageError, ExportResponse, InsertMessageError, ListSessionsParams, Message, MessageId,
    MessageRange, MessageRevision, MessageView, ReplaceMessageError, ResetMessagesError,
    RewindMessageError, SessionApi, SessionCloseReason, SessionError, SessionHandle, SessionInfo,
    SessionLogEntry, SessionResponse,
};
use context_management_contracts::transcript::AppendReceipt;
use context_management_contracts::transcript::transcript::{
    BoxEntryStream, DeleteReport, EntryInput, EntryRecord, OperationId, ReadChunk, ReadParams,
    ReadStreamParams, Revision, StoreError, TranscriptApi, TranscriptError, TranscriptStoreBackend,
    TranscriptSummary, TranscriptTarget,
};
use context_management_contracts::{BoxFuture, CancellationToken, SessionId};

/// 缺省实现的 Future 立即就绪；一次轮询足以取值，挂起即视为契约被破坏。
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!("session_exists defaults must be ready immediately"),
    }
}

/// 与存在性检查无关的接口一律以 `unreachable!` 占位，只保留签名以满足契约。
macro_rules! stub_transcript_methods {
    () => {
        fn register_store(
            &self,
            _backend: Box<dyn TranscriptStoreBackend>,
        ) -> Result<(), StoreError> {
            unreachable!("not exercised")
        }

        fn unregister_store(&self, _backend_kind: &str) -> Result<(), StoreError> {
            unreachable!("not exercised")
        }

        fn create_transcripts<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _working_directory: &'a Path,
            _parent_session_id: Option<SessionId>,
        ) -> BoxFuture<'a, Result<(), TranscriptError>> {
            unreachable!("not exercised")
        }

        fn append_entry<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _entry: EntryInput,
            _expected_revision: Option<Revision>,
            _operation_id: Option<OperationId>,
        ) -> BoxFuture<'a, Result<AppendReceipt, TranscriptError>> {
            unreachable!("not exercised")
        }

        fn flush<'a>(
            &'a self,
            _session_id: &'a SessionId,
        ) -> BoxFuture<'a, Result<(), TranscriptError>> {
            unreachable!("not exercised")
        }

        fn delete_transcript<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _await_deletion: bool,
        ) -> BoxFuture<'a, Result<DeleteReport, TranscriptError>> {
            unreachable!("not exercised")
        }

        fn read_events<'a>(
            &'a self,
            _target: &'a TranscriptTarget,
            _params: &'a ReadParams,
        ) -> BoxFuture<'a, Result<Vec<EntryRecord>, TranscriptError>> {
            unreachable!("not exercised")
        }

        fn list_transcripts(
            &self,
            _limit: Option<u32>,
        ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>> {
            unreachable!("not exercised")
        }
    };
}
/// 只保留契约必需方法的最小转录端口，`session_exists` 走缺省实现。
struct MinimalApi;

impl TranscriptApi for MinimalApi {
    stub_transcript_methods!();

    fn read_events_stream<'a>(
        &'a self,
        _target: &'a TranscriptTarget,
        _params: ReadStreamParams,
        _chunk: ReadChunk,
    ) -> BoxEntryStream<'a> {
        unreachable!("not exercised")
    }
}

macro_rules! stub_session_methods {
    () => {
        fn create_session(
            &self,
            _params: CreateSessionParams,
        ) -> BoxFuture<'_, Result<SessionHandle, SessionError>> {
            unreachable!("not exercised")
        }

        fn open_session<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _cwd: Option<PathBuf>,
            _parent_session_id: Option<&'a SessionId>,
        ) -> BoxFuture<'a, Result<SessionHandle, SessionError>> {
            unreachable!("not exercised")
        }

        fn get_cwd(&self, _session_id: &SessionId) -> Result<PathBuf, SessionError> {
            unreachable!("not exercised")
        }

        fn change_cwd(
            &self,
            _session_id: &SessionId,
            _target_dir: PathBuf,
        ) -> Result<PathBuf, SessionError> {
            unreachable!("not exercised")
        }

        fn close_session<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _reason: Option<SessionCloseReason>,
        ) -> BoxFuture<'a, Result<CloseReport, SessionError>> {
            unreachable!("not exercised")
        }

        fn delete_session<'a>(
            &'a self,
            _session_id: &'a SessionId,
        ) -> BoxFuture<'a, Result<(), SessionError>> {
            unreachable!("not exercised")
        }

        fn list_sessions(
            &self,
            _params: ListSessionsParams,
        ) -> BoxFuture<'_, Result<Vec<SessionResponse>, SessionError>> {
            unreachable!("not exercised")
        }

        fn agentic_session_search<'a>(
            &'a self,
            _query: &'a str,
            _logs: &'a [SessionLogEntry],
            _signal: Option<CancellationToken>,
        ) -> BoxFuture<'a, Result<Vec<SessionLogEntry>, SessionError>> {
            unreachable!("not exercised")
        }

        fn check_cross_project_resume(
            &self,
            _session_id: &SessionId,
            _new_cwd: &std::path::Path,
        ) -> Result<CrossProjectResumeResult, SessionError> {
            unreachable!("not exercised")
        }

        fn export_session<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _filename: Option<&'a str>,
        ) -> BoxFuture<'a, Result<ExportResponse, SessionError>> {
            unreachable!("not exercised")
        }

        fn get_session_messages(
            &self,
            _session_id: &SessionId,
            _revision: Option<&MessageRevision>,
        ) -> Result<MessageView, SessionError> {
            unreachable!("not exercised")
        }

        fn append_message<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _message: Message,
            _expected_revision: Option<MessageRevision>,
        ) -> BoxFuture<'a, Result<AppendReceipt, AppendMessageError>> {
            unreachable!("not exercised")
        }

        fn replace_message<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _range: MessageRange,
            _messages: Vec<Message>,
            _expected_revision: Option<MessageRevision>,
        ) -> BoxFuture<'a, Result<AppendReceipt, ReplaceMessageError>> {
            unreachable!("not exercised")
        }

        fn insert_message<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _before_message_id: Option<MessageId>,
            _messages: Vec<Message>,
            _expected_revision: Option<MessageRevision>,
        ) -> BoxFuture<'a, Result<AppendReceipt, InsertMessageError>> {
            unreachable!("not exercised")
        }

        fn delete_message<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _range: MessageRange,
            _expected_revision: Option<MessageRevision>,
        ) -> BoxFuture<'a, Result<AppendReceipt, DeleteMessageError>> {
            unreachable!("not exercised")
        }

        fn rewind_message<'a>(
            &'a self,
            _session_id: &'a SessionId,
            _message_id: MessageId,
            _expected_revision: Option<MessageRevision>,
        ) -> BoxFuture<'a, Result<AppendReceipt, RewindMessageError>> {
            unreachable!("not exercised")
        }

        fn reset_messages<'a>(
            &'a self,
            _session_id: &'a SessionId,
        ) -> BoxFuture<'a, Result<SessionInfo, ResetMessagesError>> {
            unreachable!("not exercised")
        }

        fn get_session<'a>(
            &'a self,
            _session_id: &'a SessionId,
        ) -> BoxFuture<'a, Result<SessionResponse, SessionError>> {
            unreachable!("not exercised")
        }
    };
}

/// 只保留契约必需方法的最小会话端口，`session_exists` 走缺省实现。
struct MinimalSession;

impl SessionApi for MinimalSession {
    stub_session_methods!();
}

#[test]
fn transcript_session_exists_is_unsupported_by_default() {
    let error = ready(MinimalApi.session_exists(&SessionId::from("s-1"))).unwrap_err();

    assert!(matches!(
        error,
        TranscriptError::BackendError { ref session_id, ref reason }
            if session_id == "s-1" && reason == "session_exists is not supported"
    ));
}

#[test]
fn session_session_exists_is_unsupported_by_default() {
    let error = ready(MinimalSession.session_exists(&SessionId::from("s-1"))).unwrap_err();

    assert!(matches!(
        error,
        SessionError::Internal(ref reason) if reason == "session_exists is not supported"
    ));
}
