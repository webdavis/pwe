use super::ProcessCommandConversation;
use environment::{CommandConversation, FailureKind, SourceFailure};
use std::cell::RefCell;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const PRINTS_ITS_PROCESS_AND_SLEEPS: &[&str] = &["/bin/sh", "-c", "echo $$; exec sleep 30"];

fn running(process: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-0", process])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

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

#[test]
fn a_conversation_stops_its_program_when_its_time_limit_passes() {
    let process = RefCell::new(String::new());

    let _ = ProcessCommandConversation.converse(
        PRINTS_ITS_PROCESS_AND_SLEEPS,
        &[],
        &|heard| {
            *process.borrow_mut() = heard.join("");
            false
        },
        Duration::from_millis(300),
    );

    assert!(!process.borrow().is_empty());
    assert!(!running(&process.borrow()), "{}", process.borrow());
}

#[test]
fn a_conversation_stops_its_program_once_the_caller_heard_enough() {
    let heard = ProcessCommandConversation.converse(
        PRINTS_ITS_PROCESS_AND_SLEEPS,
        &[],
        &|heard| !heard.is_empty(),
        Duration::from_secs(5),
    );

    let process = heard.unwrap().join("");
    assert!(!running(&process), "{process}");
}

#[test]
fn a_program_still_printing_after_the_caller_heard_enough_is_no_longer_read() {
    let stopped = std::env::temp_dir().join(format!("pwe-{}-printing-stopped", std::process::id()));
    let _ = std::fs::remove_file(&stopped);
    let stopped_mark = stopped.display().to_string();
    let keeps_printing = "(trap '' PIPE; echo answer; while echo more; do :; done; : > \"$0\") &";

    let heard = ProcessCommandConversation.converse(
        &["/bin/sh", "-c", keeps_printing, &stopped_mark],
        &[],
        &|heard| !heard.is_empty(),
        Duration::from_secs(5),
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while !stopped.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    let printing_stopped = stopped.exists();
    let _ = std::fs::remove_file(&stopped);

    assert_eq!(heard, Ok(vec!["answer".to_string()]));
    assert!(printing_stopped);
}

#[test]
fn a_conversation_without_a_command_is_unavailable() {
    let heard = ProcessCommandConversation.converse(&[], &[], &|_| true, Duration::from_secs(5));

    assert_eq!(
        heard,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "no command to run".to_string()
        })
    );
}
