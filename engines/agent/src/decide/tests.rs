use super::{Said, Session, decide};
use crate::State;
use std::time::{Duration, SystemTime};

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn session() -> Session {
    Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
        folder: None,
        name: None,
        parent: None,
        ended: false,
        said: None,
        missed: vec![],
        cut_off: None,
        heard: at(100),
    }
}

fn said(state: State, at_seconds: u64, since_seconds: u64) -> Option<Said> {
    Some(Said {
        state,
        at: at(at_seconds),
        since: at(since_seconds),
    })
}

#[test]
fn an_agent_is_in_the_state_a_report_last_said_since_that_state_began() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Working, at(80)));
}

fn unknown(reason: &str) -> State {
    State::Unknown {
        reason: reason.to_string(),
    }
}

#[test]
fn an_agent_no_report_has_said_the_state_of_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(session());
    assert_eq!(
        (agent.state, agent.since),
        (unknown("no report has said its state"), at(100))
    );
}
