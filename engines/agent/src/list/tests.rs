use super::list;
use crate::{Outcome, Process, Report, Reported, Session, State, Wait};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn reported(state: State) -> Reported {
    match state {
        State::Idle => Reported::SessionStart,
        State::Working => Reported::AgentStart,
        State::Done => Reported::AgentEnd {
            outcome: Outcome::Done,
        },
        State::Error { message } => Reported::AgentEnd {
            outcome: Outcome::Error { message },
        },
        State::Blocked { reason, tool } => Reported::WaitStart(Wait {
            reason,
            call: None,
            tool,
        }),
        State::Ended | State::Unknown { .. } => unreachable!(),
    }
}

fn session(name: &str, state: Option<State>, since: SystemTime) -> Session {
    Session {
        harness: "omp".to_string(),
        session: name.to_string(),
        folder: None,
        name: None,
        parent: None,
        ended: false,
        reports: state
            .map(|state| Report {
                at: since,
                event: reported(state),
            })
            .into_iter()
            .collect(),
        missed: vec![],
        cut_off: None,
        heard: since,
        process: Process::Running,
    }
}

#[test]
fn a_session_that_ended_is_left_out() {
    let agents = list(vec![
        Session {
            ended: true,
            ..session("ended", Some(State::Working), ago(1))
        },
        session("live", Some(State::Working), ago(1)),
    ]);
    let sessions: Vec<_> = agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(sessions, ["live"]);
}

#[test]
fn a_session_whose_harness_process_is_gone_is_left_out() {
    let agents = list(vec![
        Session {
            process: Process::Gone { since: ago(1) },
            ..session("gone", Some(State::Working), ago(1))
        },
        session("live", Some(State::Working), ago(1)),
    ]);
    let sessions: Vec<_> = agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(sessions, ["live"]);
}

#[test]
fn a_done_agent_stays_done_however_long_ago_it_finished() {
    let agents = list(vec![session(
        "done",
        Some(State::Done),
        ago(30 * 24 * 60 * 60),
    )]);
    assert_eq!(agents[0].state, State::Done);
}

#[test]
fn agents_are_listed_by_need_and_newest_first_within_a_state() {
    let agents = list(vec![
        session("unknown", None, ago(1)),
        session("working-older", Some(State::Working), ago(30)),
        session("working-newer", Some(State::Working), ago(10)),
        session("done", Some(State::Done), ago(1)),
        session("idle", Some(State::Idle), ago(1)),
        session("error", Some(State::Error { message: None }), ago(1)),
        session(
            "blocked",
            Some(State::Blocked {
                reason: None,
                tool: None,
            }),
            ago(1),
        ),
    ]);
    let sessions: Vec<_> = agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(
        sessions,
        [
            "blocked",
            "error",
            "done",
            "working-newer",
            "working-older",
            "idle",
            "unknown",
        ]
    );
}
