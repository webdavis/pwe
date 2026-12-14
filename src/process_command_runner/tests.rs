use super::answer;
use environment::{FailureKind, SourceFailure};

#[test]
fn a_command_that_succeeded_answers_with_what_it_printed() {
    assert_eq!(
        answer("git", true, b"main\n", b""),
        Ok("main\n".to_string())
    );
}

#[test]
fn a_command_that_failed_is_refused_with_its_program_and_its_error_text() {
    assert_eq!(
        answer("git", false, b"", b"fatal: not a git repository\n"),
        Err(SourceFailure {
            kind: FailureKind::Refused,
            message: "git: fatal: not a git repository".to_string()
        })
    );
}
