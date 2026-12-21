use super::session_naming;
use environment::{FailureKind, SourceFailure};

#[test]
fn an_answer_that_is_not_the_settings_plist_is_a_failure_saying_so() {
    assert_eq!(
        session_naming("Rex is not installed\n"),
        Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "defaults did not answer with the Rex app's settings".to_string(),
        })
    );
}
