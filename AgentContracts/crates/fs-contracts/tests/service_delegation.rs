//! Verify the typed Cordis service boundary independently of a filesystem provider.
use core_contracts::CancellationToken;
use fs_contracts::*;
use std::{
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
    task::{Context, Poll, Waker},
};

struct Provider;

fn source(target: &FsTarget) {
    assert_eq!(target.key().as_path(), Path::new("source"));
    assert_eq!(target.display_path(), Path::new("input"));
}

fn version() -> FsVersion {
    FsVersion::new("observed")
}

fn patch() -> FsPatchHunk {
    FsPatchHunk {
        line_number: 17,
        context: Some("anchor".into()),
        old_lines: vec!["old".into()],
        new_lines: vec!["new".into()],
        is_end_of_file: true,
    }
}

// Return a different typed failure from each operation. This also covers operations
// whose successful value owns a resource, without introducing fake I/O or a runtime.
macro_rules! routed {
    ($($method:ident($($arg:ident: $ty:ty),*) -> $output:ty $checks:block)*) => {
        $(
            fn $method<'a>(&'a self, $($arg: $ty,)* signal: &'a CancellationToken)
                -> FsFuture<'a, $output> {
                Box::pin(async move {
                    assert!(signal.is_cancelled());
                    $checks
                    Err(FsError::with_cause(FsErrorCode::Aborted, stringify!($method), std::io::Error::other("provider")))
                })
            }
        )*
    };
}

impl FileStore for Provider {
    fn process_path(&self, target: &FsTarget) -> PathBuf {
        source(target);
        "mapped".into()
    }

    fn process_path_from_host_path(&self, path: &Path) -> Option<PathBuf> {
        assert_eq!(path, Path::new("host"));
        None
    }

    fn file_url(&self, target: &FsTarget) -> Result<Url, FsError> {
        source(target);
        Ok(Url::parse("file:///mapped").unwrap())
    }

    fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool {
        source(parent);
        child.key().as_path() == Path::new("destination")
    }

    routed! {
        resolve(path: &'a Path, cwd: Option<&'a Path>) -> FsTarget {
            assert_eq!(path, Path::new("input"));
            assert_eq!(cwd, Some(Path::new("cwd")));
        }
        lstat(path: &'a Path, cwd: Option<&'a Path>) -> Option<FsPathStat> {
            assert_eq!(path, Path::new("link"));
            assert_eq!(cwd, None);
        }
        stat(target: &'a FsTarget) -> Option<FsStat> { source(target); }
        list_dir(target: &'a FsTarget) -> Vec<FsDirEntry> { source(target); }
        read_text(target: &'a FsTarget) -> FsTextRead { source(target); }
        stream_text(target: &'a FsTarget) -> FsTextStream { source(target); }
        read_bytes(target: &'a FsTarget, max_bytes: u64) -> Vec<u8> {
            source(target);
            assert_eq!(max_bytes, 32);
        }
        read_byte_range(target: &'a FsTarget, offset: u64, length: u64) -> Vec<u8> {
            source(target);
            assert_eq!((offset, length), (7, 2));
        }
        edit_text(target: &'a FsTarget, edit: &'a FsEditRequest, guard: FsMutationGuard) -> FsEditOutcome {
            source(target);
            assert_eq!((&*edit.old_string, &*edit.new_string, edit.replace_all), ("old", "new", true));
            assert_eq!(guard, FsMutationGuard::IfVersion(version()));
        }
        patch_text(target: &'a FsTarget, hunks: &'a [FsPatchHunk], guard: FsMutationGuard) -> FsEditOutcome {
            source(target);
            assert_eq!(hunks, &[patch()]);
            assert_eq!(guard, FsMutationGuard::Any);
        }
        delete_file(target: &'a FsTarget, guard: FsMutationGuard) -> FsDeleteOutcome {
            source(target);
            assert_eq!(guard, FsMutationGuard::IfVersion(version()));
        }
        move_file(src: &'a FsTarget, dst: &'a FsTarget, options: &'a FsMoveOptions) -> FsMoveOutcome {
            source(src);
            assert_eq!(dst.key().as_path(), Path::new("destination"));
            assert_eq!(options.source_guard, FsMutationGuard::Any);
            assert_eq!(options.destination_intent, FsWriteIntent::CreateIfAbsent);
            assert_eq!(options.hunks.as_deref(), Some([patch()].as_slice()));
        }
        watch(target: &'a FsTarget, changed: FsWatchCallback) -> FsWatchHandle {
            source(target);
            changed(Ok(()));
        }
    }

    fn write_text<'a>(
        &'a self,
        target: &'a FsTarget,
        content: &'a str,
        intent: FsWriteIntent,
        signal: &'a CancellationToken,
    ) -> FsFuture<'a, FsWriteOutcome> {
        Box::pin(async move {
            source(target);
            assert!(!signal.is_cancelled());
            assert_eq!(content, "replacement");
            assert_eq!(intent, FsWriteIntent::Unconditional);
            Ok(FsWriteOutcome {
                operation: FsWriteOperation::Update,
                version: None,
                before: None,
                after: "committed".into(),
            })
        })
    }
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    match std::pin::pin!(future).as_mut().poll(&mut cx) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the test provider returns ready futures"),
    }
}

fn rejected<T>(name: &str, future: impl Future<Output = Result<T, FsError>>) {
    let error = ready(future).err().unwrap();
    assert_eq!(error.code, FsErrorCode::Aborted);
    assert_eq!(error.message, name);
    assert_eq!(error.cause.unwrap().to_string(), "provider");
}

#[test]
fn forwards_provider_paths_conditions_receipts_and_failures() {
    let service = FileSystemService::new(Provider);
    let file = FsTarget::new(FsTargetKey::new("source"), PathBuf::from("input"));
    let dst = FsTarget::new(FsTargetKey::new("destination"), PathBuf::from("output"));
    assert_eq!(service.process_path(&file), Path::new("mapped"));
    assert_eq!(service.process_path_from_host_path(Path::new("host")), None);
    assert_eq!(service.file_url(&file).unwrap().as_str(), "file:///mapped");
    assert!(service.contains(&file, &dst));

    let signal = CancellationToken::new();
    let receipt =
        ready(service.write_text(&file, "replacement", FsWriteIntent::Unconditional, &signal))
            .unwrap();
    assert_eq!(
        receipt,
        FsWriteOutcome {
            operation: FsWriteOperation::Update,
            version: None,
            before: None,
            after: "committed".into()
        }
    );
    signal.cancel();
    let service = service.clone();
    rejected(
        "resolve",
        service.resolve(Path::new("input"), Some(Path::new("cwd")), &signal),
    );
    rejected("lstat", service.lstat(Path::new("link"), None, &signal));
    rejected("stat", service.stat(&file, &signal));
    rejected("list_dir", service.list_dir(&file, &signal));
    rejected("read_text", service.read_text(&file, &signal));
    rejected("stream_text", service.stream_text(&file, &signal));
    rejected("read_bytes", service.read_bytes(&file, 32, &signal));
    rejected(
        "read_byte_range",
        service.read_byte_range(&file, 7, 2, &signal),
    );
    let guard = FsMutationGuard::IfVersion(version());
    let edit = FsEditRequest {
        old_string: "old".into(),
        new_string: "new".into(),
        replace_all: true,
    };
    rejected(
        "edit_text",
        service.edit_text(&file, &edit, guard.clone(), &signal),
    );
    rejected(
        "patch_text",
        service.patch_text(&file, &[patch()], FsMutationGuard::Any, &signal),
    );
    rejected("delete_file", service.delete_file(&file, guard, &signal));
    let options = FsMoveOptions {
        source_guard: FsMutationGuard::Any,
        destination_intent: FsWriteIntent::CreateIfAbsent,
        hunks: Some(vec![patch()]),
    };
    rejected(
        "move_file",
        service.move_file(&file, &dst, &options, &signal),
    );
    let calls = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observed = calls.clone();
    let changed: FsWatchCallback = Arc::new(move |event| {
        event.unwrap();
        observed.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    rejected("watch", service.watch(&file, changed, &signal));
    assert!(calls.load(std::sync::atomic::Ordering::SeqCst));
}
