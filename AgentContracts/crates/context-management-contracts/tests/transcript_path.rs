//! `TranscriptStoreBackend::transcript_path` 与 `TranscriptApi::get_transcript_path` 的缺省实现：
//! 不提供转录文件位置的实现方无需改动，缺省一律回答「没有文件」（`Ok(None)`）。

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use context_management_contracts::BoxFuture;
use context_management_contracts::SessionId;
use context_management_contracts::transcript::transcript::{
    AppendReceipt, BoxEntryStream, DeleteReport, EntryInput, EntryRecord, EntryValue, OperationId,
    ReadChunk, ReadParams, ReadStreamParams, Revision, StoreError, TranscriptApi, TranscriptError,
    TranscriptStoreBackend, TranscriptSummary, TranscriptTarget,
};

/// 缺省实现的 Future 立即就绪；一次轮询足以取值，挂起即视为契约被破坏。
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!("transcript path defaults must be ready immediately"),
    }
}

fn assert_none(path: Result<Option<PathBuf>, TranscriptError>) {
    assert!(matches!(path, Ok(None)), "expected Ok(None), got {path:?}");
}

/// 读写接口与本测试无关：必选方法一律以 `unreachable!` 占位，只保留签名以满足契约。
macro_rules! stub_backend_methods {
    () => {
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
            _entry: EntryValue,
            _expected_revision: Option<Revision>,
            _operation_id: Option<OperationId>,
        ) -> BoxFuture<'a, Result<AppendReceipt, TranscriptError>> {
            unreachable!("not exercised")
        }

        fn read_events<'a>(
            &'a self,
            _target: &'a TranscriptTarget,
            _params: &'a ReadParams,
        ) -> BoxFuture<'a, Result<Vec<EntryRecord>, TranscriptError>> {
            unreachable!("not exercised")
        }

        fn read_events_stream<'a>(
            self: Arc<Self>,
            _target: &'a TranscriptTarget,
            _params: ReadStreamParams,
            _chunk: ReadChunk,
        ) -> BoxEntryStream<'a> {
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

        fn list_transcripts(
            &self,
            _limit: Option<u32>,
        ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>> {
            unreachable!("not exercised")
        }
    };
}

/// 只实现必选方法的最小后端：验证缺省实现不需要实现方补充任何东西。
struct MinimalBackend;

impl TranscriptStoreBackend for MinimalBackend {
    fn kind(&self) -> &'static str {
        "minimal"
    }

    stub_backend_methods!();
}

/// 覆盖了 `transcript_path` 的后端：给出工作目录时推导路径，否则沿用缺省的「没有文件」。
struct LocatedBackend;

impl TranscriptStoreBackend for LocatedBackend {
    fn kind(&self) -> &'static str {
        "located"
    }

    stub_backend_methods!();

    fn transcript_path<'a>(
        &'a self,
        session_id: &'a SessionId,
        working_directory: Option<&'a Path>,
        _parent_session_id: Option<&'a SessionId>,
    ) -> BoxFuture<'a, Result<Option<PathBuf>, TranscriptError>> {
        let path = working_directory.map(|cwd| cwd.join(format!("{}.jsonl", session_id.as_str())));
        Box::pin(async move { Ok(path) })
    }
}

/// 只实现必选方法的最小端口：验证端口的缺省实现同样不需要补充。
struct MinimalApi;

impl TranscriptApi for MinimalApi {
    fn register_store(&self, backend: Box<dyn TranscriptStoreBackend>) -> Result<(), StoreError> {
        // 同类后端去重按 `kind()` 判定；这里只验证能登记上面那个最小后端。
        backend.kind();
        Ok(())
    }

    fn unregister_store(&self, _backend_kind: &str) -> Result<(), StoreError> {
        Ok(())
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

    fn read_events<'a>(
        &'a self,
        _target: &'a TranscriptTarget,
        _params: &'a ReadParams,
    ) -> BoxFuture<'a, Result<Vec<EntryRecord>, TranscriptError>> {
        unreachable!("not exercised")
    }

    fn read_events_stream<'a>(
        &'a self,
        _target: &'a TranscriptTarget,
        _params: ReadStreamParams,
        _chunk: ReadChunk,
    ) -> BoxEntryStream<'a> {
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

    fn list_transcripts(
        &self,
        _limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>> {
        unreachable!("not exercised")
    }
}

#[test]
fn backend_path_defaults_to_none_regardless_of_arguments() {
    let backend = MinimalBackend;
    let session_id = SessionId::from("s");
    let parent = SessionId::from("p");
    let cwd = Path::new("/w");

    assert_none(ready(backend.transcript_path(
        &session_id,
        Some(cwd),
        Some(&parent),
    )));
    assert_none(ready(backend.transcript_path(&session_id, None, None)));
}

#[test]
fn api_path_defaults_to_none() {
    let api = MinimalApi;
    let session_id = SessionId::from("s");

    assert_none(ready(api.get_transcript_path(&session_id)));
}

/// 实现方覆盖后，有工作目录才能推导；没有工作目录时「没有文件」与缺省一致。
#[test]
fn overridden_backend_path_derives_only_with_a_working_directory() {
    let backend = LocatedBackend;
    let session_id = SessionId::from("s");
    let parent = SessionId::from("p");
    let cwd = Path::new("/w");

    let path = ready(backend.transcript_path(&session_id, Some(cwd), Some(&parent)));
    assert!(matches!(path, Ok(Some(path)) if path == *"/w/s.jsonl"));
    assert_none(ready(backend.transcript_path(&session_id, None, None)));
}
