use super::story;
use agent::{Agent, State, UnknownReason};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

fn at(second: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(second)
}

fn held(key: &str, value: FactValue, since: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed: since,
        since: Some(since),
    }
}

fn text(key: &str, value: &str, since: SystemTime) -> EnvironmentFact {
    held(key, FactValue::Text(value.to_string()), since)
}

fn reported(number: u64, event: &str, since: SystemTime) -> EnvironmentFact {
    held(
        "agent.report",
        FactValue::Pieces(
            [
                ("event".to_string(), FactValue::Text(event.to_string())),
                ("report".to_string(), FactValue::Number(number as f64)),
            ]
            .into(),
        ),
        since,
    )
}

fn started(since: SystemTime) -> Vec<EnvironmentFact> {
    vec![
        text("session.state", "live", since),
        held(
            "session.process",
            FactValue::Pieces(
                [
                    ("pid".to_string(), FactValue::Number(4242.0)),
                    (
                        "started".to_string(),
                        FactValue::Text("Fri Dec 18 07:30:51 2026".to_string()),
                    ),
                ]
                .into(),
            ),
            since,
        ),
    ]
}

fn entry(state: State, since: SystemTime) -> Agent {
    Agent::new("omp".to_string(), "01a2".to_string(), state, since)
}

#[test]
fn one_state_said_is_a_story_of_one_entry_from_when_it_began() {
    let mut facts = started(at(10));
    facts.push(reported(2, "agent_start", at(10)));

    assert_eq!(story(&facts, "01a2"), [entry(State::Working, at(10))]);
}

#[test]
fn a_later_state_is_a_second_entry_from_when_it_began() {
    let mut facts = started(at(10));
    facts.push(reported(1, "session_start", at(10)));
    facts.push(reported(2, "agent_start", at(20)));

    assert_eq!(
        story(&facts, "01a2"),
        [entry(State::Idle, at(10)), entry(State::Working, at(20))]
    );
}

#[test]
fn two_states_said_in_one_moment_are_two_entries_in_the_order_said() {
    let mut facts = started(at(10));
    facts.push(reported(1, "session_start", at(10)));
    facts.push(reported(2, "agent_start", at(20)));
    facts.push(reported(3, "user_wait_start", at(20)));

    assert_eq!(
        story(&facts, "01a2"),
        [
            entry(State::Idle, at(10)),
            entry(State::Working, at(20)),
            entry(
                State::Blocked {
                    reason: None,
                    tool: None
                },
                at(20)
            ),
        ]
    );
}

#[test]
fn a_moment_that_does_not_change_the_state_adds_no_entry() {
    let mut facts = started(at(10));
    facts.push(reported(2, "agent_start", at(10)));
    facts.push(text("agent.tool_call", "running", at(20)));

    assert_eq!(story(&facts, "01a2"), [entry(State::Working, at(10))]);
}

#[test]
fn a_hole_after_the_state_is_an_unknown_entry_until_a_state_is_said_again() {
    let mut facts = started(at(10));
    facts.push(reported(2, "agent_start", at(10)));
    facts.push(held(
        "journal.hole",
        FactValue::Pieces(
            [
                ("first".to_string(), FactValue::Number(3.0)),
                ("last".to_string(), FactValue::Number(4.0)),
            ]
            .into(),
        ),
        at(20),
    ));
    facts.push(reported(5, "session_start", at(30)));

    assert_eq!(
        story(&facts, "01a2"),
        [
            entry(State::Working, at(10)),
            entry(
                State::Unknown {
                    reason: UnknownReason::ReportsMissing { first: 3, last: 4 }
                },
                at(20)
            ),
            entry(State::Idle, at(30)),
        ]
    );
}

#[test]
fn the_story_of_an_ended_session_ends_with_ended() {
    let mut facts = started(at(10));
    facts.push(reported(2, "agent_start", at(10)));
    facts.push(text("session.state", "ended", at(20)));

    assert_eq!(
        story(&facts, "01a2"),
        [entry(State::Working, at(10)), entry(State::Ended, at(20))]
    );
}

#[test]
fn a_state_said_before_the_session_began_is_told_from_when_it_began() {
    let mut facts = vec![reported(2, "agent_start", at(5))];
    facts.extend(started(at(10)));

    assert_eq!(story(&facts, "01a2"), [entry(State::Working, at(10))]);
}

#[test]
fn a_session_nothing_was_told_about_has_no_story() {
    let mut facts = started(at(10));
    facts.push(reported(2, "agent_start", at(10)));

    assert_eq!(story(&facts, "01b7"), []);
}
