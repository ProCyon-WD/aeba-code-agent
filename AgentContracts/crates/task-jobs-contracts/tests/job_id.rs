//! 生产方指定任务编号时的形态约束。

use task_jobs_contracts::JobId;

#[test]
fn producer_supplied_ids_accept_letters_digits_dash_and_underscore() {
    for value in ["a1b2c3d4e", "sleep_0a9dada370782cb0", "task-42", "W"] {
        assert!(JobId::new(value).is_valid(), "{value} should be valid");
    }
}

#[test]
fn producer_supplied_ids_reject_path_and_whitespace_characters() {
    for value in [
        "",
        " ",
        "a b",
        "../escape",
        "a/b",
        "a\\b",
        "a.log",
        "a:b",
        "任务",
    ] {
        assert!(
            !JobId::new(value).is_valid(),
            "{value:?} should be rejected"
        );
    }
}

#[test]
fn producer_supplied_ids_are_length_bounded() {
    let longest = "a".repeat(128);
    assert!(JobId::new(longest).is_valid());
    assert!(!JobId::new("a".repeat(129)).is_valid());
}
