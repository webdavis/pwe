use super::{CutOff, Missed, Process, Said, Session, decide};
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
        process: Process::Running,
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

fn missed(at_seconds: u64, reason: &str) -> Missed {
    Missed {
        at: at(at_seconds),
        reason: reason.to_string(),
    }
}

#[test]
fn an_agent_is_unknown_since_the_newest_report_missed_after_its_state_was_said() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        missed: vec![
            missed(70, "report 1 was not received"),
            missed(95, "report 3 was not received"),
            missed(92, "report 2 was not received"),
        ],
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (unknown("report 3 was not received"), at(95))
    );
}

#[test]
fn a_state_said_at_the_same_time_as_or_after_a_missed_report_is_kept() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        missed: vec![
            missed(90, "report 3 was not received"),
            missed(85, "report 2 was not received"),
        ],
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Working, at(80)));
}

#[test]
fn an_agent_whose_reports_cannot_arrive_is_unknown_since_they_were_cut_off() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        missed: vec![missed(95, "report 3 was not received")],
        cut_off: Some(CutOff {
            since: at(60),
            reason: "its journal cannot be read: denied".to_string(),
        }),
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (unknown("its journal cannot be read: denied"), at(60))
    );
}

#[test]
fn an_agent_whose_session_ended_has_ended_since_it_was_last_heard_from() {
    let agent = decide(Session {
        ended: true,
        said: said(State::Working, 90, 80),
        cut_off: Some(CutOff {
            since: at(60),
            reason: "its journal cannot be read: denied".to_string(),
        }),
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Ended, at(100)));
}

#[test]
fn an_agent_whose_harness_process_is_gone_has_ended_since_it_was_found_gone() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        cut_off: Some(CutOff {
            since: at(60),
            reason: "its journal cannot be read: denied".to_string(),
        }),
        process: Process::Gone { since: at(120) },
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Ended, at(120)));
}

#[test]
fn an_agent_whose_harness_did_not_say_its_process_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        process: Process::Unreported,
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (
            unknown("its harness did not say which process runs it"),
            at(100)
        )
    );
}

#[test]
fn an_agent_whose_reported_process_cannot_be_understood_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(Session {
        said: said(State::Working, 90, 80),
        process: Process::Unreadable,
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (
            unknown("pwe cannot understand which process its harness said runs it"),
            at(100)
        )
    );
}
