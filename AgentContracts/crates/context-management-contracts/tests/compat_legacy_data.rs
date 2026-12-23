//! `TranscriptCompatibleBackend` 旧数据与子会话接口的缺省实现：契约只声明接口，`list_sub_transcripts`
//! 缺省返回空列表、`handover_transcript` 缺省返回「不搬运」、`delete_transcript` 缺省返回「未清除」
//! （都是 `Ok(false)`），旧数据的交接与清除由插槽实现方完成。

use std::path::Path;
use std::task::{Context, Poll, Waker};

use context_management_contracts::transcript::transcript::{
    TranscriptCompatibleBackend, TranscriptError, TranscriptSummary, TranscriptTranslateEnvironment,
};
use context_management_contracts::{BoxFuture, SessionId};

/// 只保留契约必需方法的最小插槽，`handover_transcript` 走缺省实现。
struct MinimalSlot;

impl TranscriptCompatibleBackend for MinimalSlot {
    fn kind(&self) -> &'static str {
        "minimal"
    }

    fn list_transcript(
        &self,
        _limit: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<TranscriptSummary>, TranscriptError>> {
        unreachable!("not exercised")
    }

    fn is_compatible(&self, _session_id: &SessionId) -> BoxFuture<'_, bool> {
        unreachable!("not exercised")
    }

    fn transcript_translate(
        &self,
        _session_id: &SessionId,
        _session_data_dir: &Path,
        _environment: &TranscriptTranslateEnvironment,
    ) -> BoxFuture<'_, Result<(), TranscriptError>> {
        unreachable!("not exercised")
    }
}

#[test]
fn sub_session_listing_is_empty_by_default() {
    let mut future = std::pin::pin!(MinimalSlot.list_sub_transcripts(None));

    let outcome = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));

    match outcome {
        Poll::Ready(Ok(listed)) => assert!(listed.is_empty()),
        _ => panic!("default list_sub_transcripts must return an empty list"),
    }
}

#[test]
fn handover_is_skipped_by_default() {
    let session_id = SessionId::from("s-1");
    let directory = Path::new("/data/s-1/compat");
    let mut future = std::pin::pin!(MinimalSlot.handover_transcript(&session_id, directory));

    let outcome = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));

    assert!(matches!(outcome, Poll::Ready(Ok(false))));
}

#[test]
fn legacy_delete_is_skipped_by_default() {
    let session_id = SessionId::from("s-1");
    let mut future = std::pin::pin!(MinimalSlot.delete_transcript(&session_id));

    let outcome = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));

    assert!(matches!(outcome, Poll::Ready(Ok(false))));
}
