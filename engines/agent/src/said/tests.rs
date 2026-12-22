use super::said;
use crate::decide::Said;
use crate::{Outcome, Report, Reported, State, Wait};
use std::time::{Duration, SystemTime};

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn report(seconds: u64, event: Reported) -> Report {
    Report {
        at: at(seconds),
        event,
    }
}

fn state(state: State, at_seconds: u64, since_seconds: u64) -> Option<Said> {
    Some(Said {
        state,
        at: at(at_seconds),
        since: at(since_seconds),
    })
}

#[test]
fn a_session_that_only_started_is_idle_since_it_started() {
    assert_eq!(
        said(&[report(10, Reported::SessionStart)]),
        state(State::Idle, 10, 10)
    );
}

#[test]
fn an_agent_that_started_is_working_since_it_started() {
    assert_eq!(
        said(&[
            report(10, Reported::SessionStart),
            report(20, Reported::AgentStart)
        ]),
        state(State::Working, 20, 20)
    );
}

fn ended(outcome: Outcome) -> Reported {
    Reported::AgentEnd { outcome }
}

#[test]
fn an_agent_that_ended_done_is_done_since_it_ended() {
    assert_eq!(
        said(&[
            report(20, Reported::AgentStart),
            report(30, ended(Outcome::Done))
        ]),
        state(State::Done, 30, 30)
    );
}

#[test]
fn an_agent_whose_run_was_aborted_is_idle_since_it_ended() {
    assert_eq!(
        said(&[
            report(20, Reported::AgentStart),
            report(30, ended(Outcome::Aborted))
        ]),
        state(State::Idle, 30, 30)
    );
}

#[test]
fn an_agent_that_ended_in_an_error_is_in_error_with_the_error_it_gave() {
    assert_eq!(
        said(&[
            report(20, Reported::AgentStart),
            report(
                30,
                ended(Outcome::Error {
                    message: Some("529 overloaded".to_string())
                })
            )
        ]),
        state(
            State::Error {
                message: Some("529 overloaded".to_string())
            },
            30,
            30
        )
    );
}

#[test]
fn a_state_said_again_holds_since_it_was_first_said() {
    assert_eq!(
        said(&[
            report(10, Reported::SessionStart),
            report(20, ended(Outcome::Aborted))
        ]),
        state(State::Idle, 20, 10)
    );
}

fn wait(reason: &str, call: &str, tool: &str) -> Wait {
    Wait {
        reason: Some(reason.to_string()),
        call: Some(call.to_string()),
        tool: Some(tool.to_string()),
    }
}

fn blocked(reason: &str, tool: &str) -> State {
    State::Blocked {
        reason: Some(reason.to_string()),
        tool: Some(tool.to_string()),
    }
}

#[test]
fn an_agent_with_waits_open_is_blocked_on_the_last_one_opened_since_the_first() {
    assert_eq!(
        said(&[
            report(20, Reported::AgentStart),
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, Reported::WaitStart(wait("question", "toolu_2", "ask"))),
        ]),
        state(blocked("question", "ask"), 40, 30)
    );
}

#[test]
fn an_agent_is_working_since_its_last_open_wait_ended() {
    assert_eq!(
        said(&[
            report(10, Reported::SessionStart),
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, Reported::WaitEnd(wait("approval", "toolu_1", "bash"))),
        ]),
        state(State::Working, 40, 40)
    );
}

#[test]
fn a_wait_that_ends_while_another_stays_open_shows_the_other_without_saying_the_state_again() {
    assert_eq!(
        said(&[
            report(20, Reported::AgentStart),
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, Reported::WaitStart(wait("question", "toolu_2", "ask"))),
            report(50, Reported::WaitEnd(wait("question", "toolu_2", "ask"))),
        ]),
        state(blocked("approval", "bash"), 40, 30)
    );
}

#[test]
fn a_wait_end_closes_no_open_wait_that_differs_in_its_call() {
    assert_eq!(
        said(&[
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, Reported::WaitEnd(wait("approval", "toolu_2", "bash"))),
        ]),
        state(blocked("approval", "bash"), 30, 30)
    );
}

fn plan_review() -> Wait {
    Wait {
        reason: Some("plan_review".to_string()),
        call: None,
        tool: None,
    }
}

#[test]
fn a_wait_end_closes_every_open_wait_it_cannot_be_told_apart_from() {
    assert_eq!(
        said(&[
            report(30, Reported::WaitStart(plan_review())),
            report(40, Reported::WaitStart(plan_review())),
            report(50, Reported::WaitEnd(plan_review())),
        ]),
        state(State::Working, 50, 50)
    );
}

#[test]
fn a_wait_left_open_when_the_agent_ended_does_not_keep_its_next_run_blocked() {
    assert_eq!(
        said(&[
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, ended(Outcome::Aborted)),
            report(50, Reported::AgentStart),
        ]),
        state(State::Working, 50, 50)
    );
}

#[test]
fn an_error_that_gives_no_error_after_an_error_keeps_the_error_given() {
    let overloaded = Some("529 overloaded".to_string());

    assert_eq!(
        said(&[
            report(
                30,
                ended(Outcome::Error {
                    message: overloaded.clone()
                })
            ),
            report(40, ended(Outcome::Error { message: None })),
        ]),
        state(
            State::Error {
                message: overloaded
            },
            40,
            30
        )
    );
}

#[test]
fn an_agent_that_starts_again_with_a_wait_still_open_is_working() {
    assert_eq!(
        said(&[
            report(30, Reported::WaitStart(wait("approval", "toolu_1", "bash"))),
            report(40, Reported::AgentStart),
        ]),
        state(State::Working, 40, 40)
    );
}
