use super::said;
use crate::{Report, Reported, Said, State};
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
