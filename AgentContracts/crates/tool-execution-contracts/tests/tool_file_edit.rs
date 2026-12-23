use std::sync::{Arc, Mutex};

use tool_execution_contracts::{
    ToolExecutionFeedback, ToolExecutionReport, ToolFileEdit, ToolInvocationResult, ToolOutcome,
    ToolRuntimeError,
};

#[test]
fn file_edit_report_reaches_the_feedback_sink() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let feedback = ToolExecutionFeedback::new(move |report| {
        let ToolExecutionReport::FileEdit(edit) = report else {
            return Ok(());
        };
        sink.lock().expect("sink").push(edit);
        Ok(())
    });

    feedback
        .report_file_edit(ToolFileEdit::Created {
            path: "a.txt".into(),
        })
        .unwrap();
    feedback
        .report_file_edit(ToolFileEdit::Changed {
            path: "b.txt".into(),
        })
        .unwrap();

    assert_eq!(
        *seen.lock().expect("sink"),
        vec![
            ToolFileEdit::Created {
                path: "a.txt".into()
            },
            ToolFileEdit::Changed {
                path: "b.txt".into()
            },
        ]
    );
}

#[test]
fn file_edit_exposes_its_path_for_both_operations() {
    assert_eq!(
        ToolFileEdit::Created {
            path: "a.txt".into()
        }
        .path(),
        "a.txt"
    );
    assert_eq!(
        ToolFileEdit::Changed {
            path: "b.txt".into()
        }
        .path(),
        "b.txt"
    );
}

#[test]
fn result_carries_file_edits_only_when_attached() {
    use tool_execution_contracts::{ToolAccessPolicy, ToolAuthority};

    let authority = ToolAuthority::new();
    let capability = authority.capability();
    let access = ToolAccessPolicy::new(
        authority
            .caller("file-caller".into(), "session".into(), vec![capability])
            .unwrap(),
        authority.root_scope(),
        None,
        Default::default(),
    )
    .unwrap();
    let mut request = core_contracts::CallContext::new(
        "request".into(),
        "trace".into(),
        std::time::Instant::now() + std::time::Duration::from_secs(5),
        "subject".into(),
    );
    request.session_id = Some("session".into());
    let context = tool_execution_contracts::ToolCallContext::new(request, access).unwrap();
    let call = Arc::new(tool_execution_contracts::ToolCall {
        call_id: "call-1".into(),
        name: tool_execution_contracts::ToolName::new("Write").unwrap(),
        arguments: serde_json::json!({ "file_path": "a.txt" }),
    });
    let caller = context.access().caller().reference();
    let edit = ToolFileEdit::Created {
        path: "a.txt".into(),
    };
    let base = ToolInvocationResult::new(
        Arc::clone(&call),
        caller.clone(),
        None,
        None,
        Ok(ToolOutcome::Completed(
            tool_execution_contracts::ToolResult::text("done"),
        )),
        tool_execution_contracts::ToolExecutionState::Returned,
    );
    assert!(base.file_edits().is_empty());

    let attached = base.clone().with_file_edits(vec![edit.clone()]);
    assert_eq!(attached.file_edits(), &[edit]);
}

#[test]
fn a_rejected_report_returns_the_sink_error() {
    let feedback = ToolExecutionFeedback::new(|_| Err(ToolRuntimeError::Unavailable));

    let error = feedback
        .report_file_edit(ToolFileEdit::Created {
            path: "a.txt".into(),
        })
        .unwrap_err();

    assert!(matches!(error, ToolRuntimeError::Unavailable));
}
