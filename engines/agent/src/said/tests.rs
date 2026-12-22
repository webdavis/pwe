use super::said;
use crate::{Outcome, Report, Reported, Said, State};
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
