use super::{ProcessCommandRunner, answer};
use environment::{CommandRunner, FailureKind, SourceFailure};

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

#[test]
fn a_program_that_cannot_be_started_is_unavailable() {
    let failure = ProcessCommandRunner
        .run(&["pwe-no-such-program"])
        .unwrap_err();

    assert_eq!(failure.kind, FailureKind::Unavailable);
}

#[test]
fn no_words_is_no_command_to_run() {
    assert_eq!(
        ProcessCommandRunner.run(&[]),
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "no command to run".to_string()
        })
    );
}

#[test]
fn a_program_that_ran_answers_with_what_it_printed() {
    assert_eq!(
        ProcessCommandRunner.run(&["/bin/echo", "pwe", "ran"]),
        Ok("pwe ran\n".to_string())
    );
}
