use super::{CutOff, Missed, Process, Session, decide};
use crate::{Report, Reported, State, UnknownReason};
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
        reports: vec![],
        missed: vec![],
        cut_off: None,
        heard: at(100),
        process: Process::Running,
    }
}

fn working_from_80_and_said_again_at_90() -> Vec<Report> {
    [80, 90]
        .map(|seconds| Report {
            at: at(seconds),
            event: Reported::AgentStart,
        })
        .to_vec()
}

#[test]
fn an_agent_is_in_the_state_a_report_last_said_since_that_state_began() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Working, at(80)));
}

fn unknown(reason: UnknownReason) -> State {
    State::Unknown { reason }
}

#[test]
fn an_agent_no_report_has_said_the_state_of_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(session());
    assert_eq!(
        (agent.state, agent.since),
        (unknown(UnknownReason::NothingSaid), at(100))
    );
}

fn missing(report: u64) -> UnknownReason {
    UnknownReason::ReportsMissing {
        first: report,
        last: report,
    }
}

fn missed(at_seconds: u64, report: u64) -> Missed {
    Missed {
        at: at(at_seconds),
        reason: missing(report),
    }
}

fn journal_unreadable() -> UnknownReason {
    UnknownReason::JournalUnreadable {
        detail: "denied".to_string(),
    }
}

#[test]
fn an_agent_is_unknown_since_the_newest_report_missed_after_its_state_was_said() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        missed: vec![missed(70, 1), missed(95, 3), missed(92, 2)],
        ..session()
    });
    assert_eq!((agent.state, agent.since), (unknown(missing(3)), at(95)));
}

#[test]
fn a_state_said_at_the_same_time_as_or_after_a_missed_report_is_kept() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        missed: vec![missed(90, 3), missed(85, 2)],
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Working, at(80)));
}

#[test]
fn an_agent_whose_reports_cannot_arrive_is_unknown_since_they_were_cut_off() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        missed: vec![missed(95, 3)],
        cut_off: Some(CutOff {
            since: at(60),
            reason: journal_unreadable(),
        }),
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (unknown(journal_unreadable()), at(60))
    );
}

#[test]
fn an_agent_whose_session_ended_has_ended_since_it_was_last_heard_from() {
    let agent = decide(Session {
        ended: true,
        reports: working_from_80_and_said_again_at_90(),
        cut_off: Some(CutOff {
            since: at(60),
            reason: journal_unreadable(),
        }),
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Ended, at(100)));
}

#[test]
fn an_agent_whose_harness_process_is_gone_has_ended_since_it_was_found_gone() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        cut_off: Some(CutOff {
            since: at(60),
            reason: journal_unreadable(),
        }),
        process: Process::Gone { since: at(120) },
        ..session()
    });
    assert_eq!((agent.state, agent.since), (State::Ended, at(120)));
}

#[test]
fn an_agent_whose_harness_did_not_say_its_process_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        process: Process::Unreported,
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (unknown(UnknownReason::ProcessUnreported), at(100))
    );
}

#[test]
fn an_agent_whose_reported_process_cannot_be_understood_is_unknown_since_it_was_last_heard_from() {
    let agent = decide(Session {
        reports: working_from_80_and_said_again_at_90(),
        process: Process::Unreadable,
        ..session()
    });
    assert_eq!(
        (agent.state, agent.since),
        (unknown(UnknownReason::ProcessUnreadable), at(100))
    );
}
