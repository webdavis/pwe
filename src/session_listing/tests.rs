use super::session_listing;
use agent::{Agent, State};
use environment::{
    FactCachePolicy, FactIdentity, FactValue, FailureKind, SavedFact, SourceFailure, Subject,
};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn policy() -> FactCachePolicy {
    FactCachePolicy {
        max_age: Duration::from_secs(60 * 60),
    }
}

fn saved(session: &str, key: &str, value: &str, since: SystemTime) -> SavedFact {
    SavedFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: session.to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        since,
        observed: since,
    }
}

fn observed_at(fact: SavedFact, observed: SystemTime) -> SavedFact {
    SavedFact { observed, ..fact }
}

fn with_pieces(fact: SavedFact, pieces: &[(&str, &str)]) -> SavedFact {
    SavedFact {
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, piece)| (name.to_string(), FactValue::Text(piece.to_string())))
                .collect(),
        ),
        ..fact
    }
}

fn reported_process(session: &str, at: SystemTime) -> SavedFact {
    with_numbers(
        saved(session, "session.process", "", at),
        &[("pid", 4242.0)],
    )
}

fn unknown(reason: &str) -> State {
    State::Unknown {
        reason: reason.to_string(),
    }
}

#[test]
fn a_live_session_is_listed_with_its_harness_folder_state_and_since() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.folder", "/work", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
        ]),
        policy(),
        now(),
    );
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

fn state_of(word: &str) -> State {
    session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", word, ago(30)),
        ]),
        policy(),
        now(),
    )
    .0
    .remove(0)
    .state
}

#[test]
fn each_state_a_harness_reports_is_the_agent_state() {
    for (word, state) in [
        ("idle", State::Idle),
        ("working", State::Working),
        (
            "blocked",
            State::Blocked {
                reason: None,
                tool: None,
            },
        ),
        ("done", State::Done),
        ("error", State::Error { message: None }),
    ] {
        assert_eq!(state_of(word), state, "{word}");
    }
}

#[test]
fn a_session_that_ended_is_not_listed() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "ended", ago(10)),
            saved("01a2", "agent.state", "done", ago(30)),
            saved("01b7", "session.state", "live", ago(60)),
            saved("01b7", "agent.state", "idle", ago(60)),
        ]),
        policy(),
        now(),
    );
    let sessions: Vec<_> = agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(sessions, ["01b7"]);
}

#[test]
fn a_session_with_no_session_state_is_not_listed() {
    let (agents, _) = session_listing(
        Ok(vec![saved("01a2", "agent.state", "working", ago(30))]),
        policy(),
        now(),
    );
    assert_eq!(agents, []);
}

#[test]
fn saved_facts_that_cannot_be_read_are_a_failure_of_the_listing() {
    let (_, failures) = session_listing(
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        }),
        policy(),
        now(),
    );
    assert_eq!(failures, ["saved facts: disk full"]);
}

#[test]
fn a_session_whose_folder_was_not_reported_is_listed_without_one() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            saved("01a2", "agent.state", "idle", ago(60)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(agents[0].folder, None);
}

#[test]
fn a_state_pwe_does_not_know_is_unknown_since_the_report_that_said_it() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            observed_at(saved("01a2", "agent.state", "retrying", ago(30)), ago(20)),
            saved("01a2", "agent.tool_call", "running", ago(5)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown("reported a state pwe does not know: retrying"),
            ago(20)
        )
    );
}

#[test]
fn a_live_session_with_no_agent_state_is_listed_as_unknown() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown("no report has said its state"), ago(60))
    );
}

#[test]
fn a_session_heard_from_too_long_ago_is_unknown_since_it_was_last_heard_from() {
    let last_heard = now() - policy().max_age - Duration::from_secs(1);
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", last_heard),
            saved("01a2", "agent.state", "working", last_heard),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown("not heard from in too long"), last_heard)
    );
}

#[test]
fn a_subagent_is_listed_with_its_name_and_the_session_that_started_it() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01b7", "session.state", "live", ago(60)),
            saved("01b7", "agent.state", "working", ago(60)),
            saved("01b7", "agent.name", "EnvFixes", ago(60)),
            saved("01b7", "agent.parent", "01a2", ago(60)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].name.as_deref(), agents[0].parent.as_deref()),
        (Some("EnvFixes"), Some("01a2"))
    );
}

#[test]
fn a_blocked_agent_is_listed_with_what_it_waits_for() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "blocked", ago(10)),
            with_pieces(
                saved("01a2", "agent.wait", "", ago(10)),
                &[
                    ("reason", "approval"),
                    ("call", "toolu_1"),
                    ("tool", "bash"),
                ],
            ),
        ]),
        policy(),
        now(),
    );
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
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "error", ago(10)),
            saved("01a2", "agent.error", "529 overloaded", ago(10)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        agents[0].state,
        State::Error {
            message: Some("529 overloaded".to_string())
        }
    );
}

#[test]
fn the_error_of_an_earlier_run_is_not_the_error_of_this_one() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.error", "529 overloaded", ago(50)),
            saved("01a2", "agent.state", "error", ago(10)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(agents[0].state, State::Error { message: None });
}

fn with_numbers(fact: SavedFact, pieces: &[(&str, f64)]) -> SavedFact {
    SavedFact {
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
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            with_numbers(
                saved("01a2", "journal.hole", "", ago(10)),
                &[("first", 3.0), ("last", 4.0), ("revealed_ms", 5.0)],
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown("reports 3 to 4 were not received"), ago(10))
    );
}

#[test]
fn a_report_that_could_not_be_used_makes_the_agent_unknown_with_the_reason() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            with_pieces(
                saved("01a2", "journal.unusable_report", "", ago(10)),
                &[
                    ("kind", "unknown_event"),
                    ("detail", "an event named retry"),
                ],
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown("a report could not be used: an event named retry"),
            ago(10)
        )
    );
}

#[test]
fn a_usage_report_that_could_not_be_used_leaves_the_state_known() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            with_pieces(
                saved("01a2", "journal.unusable_usage_report", "", ago(10)),
                &[("kind", "malformed"), ("detail", "no token count")],
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(agents[0].state, State::Working);
}

#[test]
fn a_journal_that_cannot_be_read_makes_the_agent_unknown_since_it_could_not_be_read() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            observed_at(
                with_pieces(
                    saved("01a2", "journal.status", "", ago(20)),
                    &[("state", "unreadable"), ("reason", "permission denied")],
                ),
                ago(1),
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown("its journal cannot be read: permission denied"),
            ago(20)
        )
    );
}

#[test]
fn journal_bookkeeping_read_again_by_the_clock_is_not_hearing_from_the_session() {
    let last_heard = now() - policy().max_age - Duration::from_secs(1);
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", last_heard),
            saved("01a2", "agent.state", "working", last_heard),
            observed_at(
                saved("01a2", "journal.read_position", "", last_heard),
                ago(1),
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (unknown("not heard from in too long"), last_heard)
    );
}

#[test]
fn one_missed_report_is_named_alone() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            reported_process("01a2", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            with_numbers(
                saved("01a2", "journal.hole", "", ago(10)),
                &[("first", 3.0), ("last", 3.0), ("revealed_ms", 5.0)],
            ),
        ]),
        policy(),
        now(),
    );
    assert_eq!(agents[0].state, unknown("report 3 was not received"));
}

#[test]
fn a_session_whose_harness_process_is_gone_is_not_listed() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
            with_numbers(
                saved("01a2", "session.process", "", ago(60)),
                &[("pid", 4242.0)],
            ),
            saved("01a2", "session.process_state", "gone", ago(10)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(agents, []);
}

#[test]
fn a_session_whose_harness_did_not_say_its_process_is_unknown_with_the_reason() {
    let (agents, _) = session_listing(
        Ok(vec![
            saved("01a2", "session.state", "live", ago(60)),
            saved("01a2", "agent.state", "working", ago(30)),
        ]),
        policy(),
        now(),
    );
    assert_eq!(
        (agents[0].state.clone(), agents[0].since),
        (
            unknown("its harness did not say which process runs it"),
            ago(30)
        )
    );
}
