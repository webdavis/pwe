use super::sessions;
use agent::{Agent, State, UnknownReason, list};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn listed(facts: Vec<EnvironmentFact>) -> Vec<Agent> {
    list(sessions(&facts))
}

fn saved(session: &str, key: &str, value: &str, since: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: session.to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: since,
        since: Some(since),
    }
}

fn observed_at(fact: EnvironmentFact, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact { observed, ..fact }
}

fn with_pieces(fact: EnvironmentFact, pieces: &[(&str, &str)]) -> EnvironmentFact {
    EnvironmentFact {
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, piece)| (name.to_string(), FactValue::Text(piece.to_string())))
                .collect(),
        ),
        ..fact
    }
}

fn said(session: &str, pieces: &[(&str, &str)], since: SystemTime) -> EnvironmentFact {
    with_pieces(saved(session, "agent.report", "", since), pieces)
}

fn started(session: &str, since: SystemTime) -> EnvironmentFact {
    said(session, &[("event", "agent_start")], since)
}

fn reported_process(session: &str, at: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        value: FactValue::Pieces(
            [
                ("pid".to_string(), FactValue::Number(4242.0)),
                (
                    "started".to_string(),
                    FactValue::Text("Fri Dec 18 07:30:51 2026".to_string()),
                ),
            ]
            .into(),
        ),
        ..saved(session, "session.process", "", at)
    }
}

fn unknown(reason: UnknownReason) -> State {
    State::Unknown { reason }
}

#[test]
fn a_live_session_is_listed_with_its_harness_folder_state_and_since() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        saved("01a2", "agent.folder", "/work", ago(60)),
        started("01a2", ago(30)),
    ]);
    assert_eq!(
        agents,
        [{
            let mut agent = Agent::new(
                "omp".to_string(),
                "01a2".to_string(),
                State::Working,
                ago(30),
            );
            agent.folder = Some(PathBuf::from("/work"));
            agent
        }]
    );
}

fn state_of(pieces: &[(&str, &str)]) -> State {
    listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        said("01a2", pieces, ago(30)),
    ])
    .remove(0)
    .state
}

#[test]
fn each_state_a_harness_reports_is_the_agent_state() {
    for (pieces, state) in [
        (&[("event", "session_start")][..], State::Idle),
        (&[("event", "agent_start")], State::Working),
        (
            &[("event", "user_wait_start")],
            State::Blocked {
                reason: None,
                tool: None,
            },
        ),
        (&[("event", "agent_end"), ("outcome", "done")], State::Done),
        (
            &[("event", "agent_end"), ("outcome", "error")],
            State::Error { message: None },
        ),
    ] {
        assert_eq!(state_of(pieces), state, "{pieces:?}");
    }
}

#[test]
fn a_session_that_ended_is_not_listed() {
    let agents = listed(vec![
        saved("01a2", "session.state", "ended", ago(10)),
        said(
            "01a2",
            &[("event", "agent_end"), ("outcome", "done")],
            ago(30),
        ),
        saved("01b7", "session.state", "live", ago(60)),
        said("01b7", &[("event", "session_start")], ago(60)),
    ]);
    let sessions: Vec<_> = agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(sessions, ["01b7"]);
}

#[test]
fn a_session_with_no_session_state_is_not_listed() {
    let agents = listed(vec![started("01a2", ago(30))]);
    assert_eq!(agents, []);
}

#[test]
fn a_session_whose_folder_was_not_reported_is_listed_without_one() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        said("01a2", &[("event", "session_start")], ago(60)),
    ]);
    assert_eq!(agents[0].folder, None);
}

#[test]
fn a_state_pwe_does_not_know_is_unknown_since_the_report_that_said_it() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        observed_at(said("01a2", &[("event", "retrying")], ago(30)), ago(20)),
        saved("01a2", "agent.tool_call", "running", ago(5)),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown(UnknownReason::StateNotKnown {
                word: "retrying".to_string()
            }),
            ago(20)
        )
    );
}

#[test]
fn a_live_session_with_no_agent_state_is_listed_as_unknown() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown(UnknownReason::NothingSaid), ago(60))
    );
}

#[test]
fn a_subagent_is_listed_with_its_name_and_the_session_that_started_it() {
    let agents = listed(vec![
        saved("01b7", "session.state", "live", ago(60)),
        started("01b7", ago(60)),
        saved("01b7", "agent.name", "EnvFixes", ago(60)),
        saved("01b7", "agent.parent", "01a2", ago(60)),
    ]);
    assert_eq!(
        (agents[0].name.as_deref(), agents[0].parent.as_deref()),
        (Some("EnvFixes"), Some("01a2"))
    );
}

#[test]
fn a_blocked_agent_is_listed_with_what_it_waits_for() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        said(
            "01a2",
            &[
                ("event", "user_wait_start"),
                ("reason", "approval"),
                ("call", "toolu_1"),
                ("tool", "bash"),
            ],
            ago(10),
        ),
    ]);
    assert_eq!(
        agents[0].state,
        State::Blocked {
            reason: Some("approval".to_string()),
            tool: Some("bash".to_string()),
        }
    );
}

#[test]
fn an_agent_in_error_is_listed_with_the_error_its_harness_reported() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        said(
            "01a2",
            &[
                ("event", "agent_end"),
                ("outcome", "error"),
                ("error", "529 overloaded"),
            ],
            ago(10),
        ),
    ]);
    assert_eq!(
        agents[0].state,
        State::Error {
            message: Some("529 overloaded".to_string())
        }
    );
}

#[test]
fn the_error_of_an_earlier_run_is_not_the_error_of_this_one() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        said(
            "01a2",
            &[
                ("event", "agent_end"),
                ("outcome", "error"),
                ("error", "529 overloaded"),
            ],
            ago(50),
        ),
        started("01a2", ago(30)),
        said(
            "01a2",
            &[("event", "agent_end"), ("outcome", "error")],
            ago(10),
        ),
    ]);
    assert_eq!(agents[0].state, State::Error { message: None });
}

fn with_numbers(fact: EnvironmentFact, pieces: &[(&str, f64)]) -> EnvironmentFact {
    EnvironmentFact {
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
                .collect(),
        ),
        ..fact
    }
}

#[test]
fn reports_missed_after_the_last_said_state_make_the_agent_unknown_with_the_reason() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        with_numbers(
            saved("01a2", "journal.hole", "", ago(10)),
            &[("first", 3.0), ("last", 4.0), ("revealed_ms", 5.0)],
        ),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown(UnknownReason::ReportsMissing { first: 3, last: 4 }),
            ago(10)
        )
    );
}

#[test]
fn a_report_that_could_not_be_used_makes_the_agent_unknown_with_the_reason() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        with_pieces(
            saved("01a2", "journal.unusable_report", "", ago(10)),
            &[
                ("kind", "unknown_event"),
                ("detail", "an event named retry"),
            ],
        ),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown(UnknownReason::ReportUnusable {
                detail: "an event named retry".to_string()
            }),
            ago(10)
        )
    );
}

#[test]
fn a_usage_report_that_could_not_be_used_leaves_the_state_known() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        with_pieces(
            saved("01a2", "journal.unusable_usage_report", "", ago(10)),
            &[("kind", "malformed"), ("detail", "no token count")],
        ),
    ]);
    assert_eq!(agents[0].state, State::Working);
}

#[test]
fn a_journal_that_cannot_be_read_makes_the_agent_unknown_since_it_could_not_be_read() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        started("01a2", ago(30)),
        observed_at(
            with_pieces(
                saved("01a2", "journal.status", "", ago(20)),
                &[("state", "unreadable"), ("reason", "permission denied")],
            ),
            ago(1),
        ),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown(UnknownReason::JournalUnreadable {
                detail: "permission denied".to_string()
            }),
            ago(20)
        )
    );
}

#[test]
fn journal_bookkeeping_read_again_by_the_clock_is_not_hearing_from_the_session() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        observed_at(saved("01a2", "journal.reports_read", "", ago(60)), ago(1)),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown(UnknownReason::NothingSaid), ago(60))
    );
}

#[test]
fn one_missed_report_is_named_alone() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        with_numbers(
            saved("01a2", "journal.hole", "", ago(10)),
            &[("first", 3.0), ("last", 3.0), ("revealed_ms", 5.0)],
        ),
    ]);
    assert_eq!(
        agents[0].state,
        unknown(UnknownReason::ReportsMissing { first: 3, last: 3 })
    );
}

#[test]
fn a_session_whose_harness_process_is_gone_is_not_listed() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        started("01a2", ago(30)),
        with_numbers(
            saved("01a2", "session.process", "", ago(60)),
            &[("pid", 4242.0)],
        ),
        saved("01a2", "session.process_state", "gone", ago(10)),
    ]);
    assert_eq!(agents, []);
}

#[test]
fn a_session_whose_harness_did_not_say_its_process_is_unknown_with_the_reason() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        started("01a2", ago(30)),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown(UnknownReason::ProcessUnreported), ago(30))
    );
}

#[test]
fn a_session_whose_reported_process_cannot_be_understood_is_unknown_with_the_reason() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        saved("01a2", "session.process", "4242", ago(60)),
        started("01a2", ago(30)),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown(UnknownReason::ProcessUnreadable), ago(30))
    );
}

#[test]
fn a_session_not_heard_from_for_a_week_whose_process_runs_keeps_its_state() {
    let week_ago = ago(7 * 24 * 60 * 60);
    let agents = listed(vec![
        saved("01a2", "session.state", "live", week_ago),
        reported_process("01a2", week_ago),
        started("01a2", week_ago),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (State::Working, week_ago)
    );
}

#[test]
fn a_check_of_the_harness_process_is_not_hearing_from_the_session() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        observed_at(
            saved("01a2", "session.process_state", "running", ago(60)),
            ago(1),
        ),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown(UnknownReason::NothingSaid), ago(60))
    );
}

#[test]
fn a_wait_reason_that_is_not_text_is_not_shown() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        EnvironmentFact {
            value: FactValue::Pieces(
                [
                    (
                        "event".to_string(),
                        FactValue::Text("user_wait_start".to_string()),
                    ),
                    ("reason".to_string(), FactValue::Number(7.0)),
                    ("tool".to_string(), FactValue::Number(8.0)),
                ]
                .into(),
            ),
            ..saved("01a2", "agent.report", "", ago(10))
        },
    ]);
    assert_eq!(
        agents[0].state,
        State::Blocked {
            reason: None,
            tool: None,
        }
    );
}

#[test]
fn a_wait_reported_without_its_pieces_shows_no_reason() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        said("01a2", &[("event", "user_wait_start")], ago(10)),
    ]);
    assert_eq!(
        agents[0].state,
        State::Blocked {
            reason: None,
            tool: None,
        }
    );
}

#[test]
fn a_hole_whose_report_numbers_are_not_numbers_leaves_the_state_known() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        with_pieces(
            saved("01a2", "journal.hole", "", ago(10)),
            &[("first", "3"), ("last", "4")],
        ),
    ]);
    assert_eq!(agents[0].state, State::Working);
}

#[test]
fn a_hole_reported_without_its_pieces_leaves_the_state_known() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        saved("01a2", "journal.hole", "3 to 4", ago(10)),
    ]);
    assert_eq!(agents[0].state, State::Working);
}

#[test]
fn a_report_that_is_not_in_pieces_is_a_state_pwe_does_not_know() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        saved("01a2", "agent.report", "idle", ago(30)),
    ]);
    assert_eq!(
        agents[0].state,
        unknown(UnknownReason::StateNotKnown {
            word: String::new()
        })
    );
}

#[test]
fn an_agent_end_with_an_outcome_pwe_does_not_know_is_a_state_pwe_does_not_know() {
    let agents = listed(vec![
        saved("01a2", "session.state", "live", ago(60)),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
        said(
            "01a2",
            &[("event", "agent_end"), ("outcome", "paused")],
            ago(10),
        ),
    ]);
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown(UnknownReason::StateNotKnown {
                word: "agent_end".to_string()
            }),
            ago(10)
        )
    );
}

#[test]
fn a_session_whose_session_state_is_not_text_is_not_listed() {
    let agents = listed(vec![
        with_pieces(
            saved("01a2", "session.state", "", ago(60)),
            &[("state", "live")],
        ),
        reported_process("01a2", ago(60)),
        started("01a2", ago(30)),
    ]);
    assert_eq!(agents, []);
}
