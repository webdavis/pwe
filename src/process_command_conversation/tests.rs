use super::ProcessCommandConversation;
use environment::{CommandConversation, FailureKind, SourceFailure};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn a_conversation_returns_the_lines_the_program_printed_once_the_caller_heard_enough() {
    let heard = ProcessCommandConversation.converse(
        &["/bin/cat"],
        &["one", "two", "three"],
        &|heard| heard.last().map(String::as_str) == Some("two"),
        Duration::from_secs(5),
    );

    assert_eq!(heard, Ok(vec!["one".to_string(), "two".to_string()]));
}

#[test]
fn a_conversation_that_does_not_hear_enough_within_its_time_limit_fails_saying_so() {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let heard = ProcessCommandConversation.converse(
            &["/bin/cat"],
            &["one"],
            &|_| false,
            Duration::from_millis(200),
        );
        let _ = sender.send(heard);
    });

    assert_eq!(
        receiver.recv_timeout(Duration::from_secs(5)),
        Ok(Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "/bin/cat: no answer within 200ms".to_string()
        }))
    );
}

#[test]
fn a_conversation_with_a_program_that_ends_without_hearing_what_was_said_fails_saying_it_ended() {
    let said = "x".repeat(100_000);

    let heard = ProcessCommandConversation.converse(
        &["/bin/sh", "-c", "exit 0"],
        &[&said],
        &|_| false,
        Duration::from_secs(5),
    );

    assert_eq!(
        heard,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "/bin/sh: ended before answering".to_string()
        })
    );
}

#[test]
fn a_program_that_cannot_be_started_is_unavailable_with_its_name() {
    let heard = ProcessCommandConversation.converse(
        &["pwe-no-such-program"],
        &[],
        &|_| true,
        Duration::from_secs(5),
    );

    let failure = heard.unwrap_err();
    assert_eq!(failure.kind, FailureKind::Unavailable);
    assert!(
        failure.message.starts_with("pwe-no-such-program: "),
        "{}",
        failure.message
    );
}
