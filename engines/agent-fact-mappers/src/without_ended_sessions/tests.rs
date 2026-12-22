use super::without_ended_sessions;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn fact(subject: Subject, key: &str, value: FactValue, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject,
            key: key.to_string(),
        },
        value,
        observed,
        since: Some(observed),
    }
}

fn said(session: &str, key: &str, text: &str, observed: SystemTime) -> EnvironmentFact {
    fact(
        Subject::Session {
            harness: "omp".to_string(),
            session: session.to_string(),
        },
        key,
        FactValue::Text(text.to_string()),
        observed,
    )
}

fn process(session: &str, observed: SystemTime) -> EnvironmentFact {
    fact(
        Subject::Session {
            harness: "omp".to_string(),
            session: session.to_string(),
        },
        "session.process",
        FactValue::Pieces([("pid".to_string(), FactValue::Number(4242.0))].into()),
        observed,
    )
}

fn sessions_in(facts: &[EnvironmentFact]) -> Vec<&str> {
    let mut sessions: Vec<&str> = facts
        .iter()
        .filter_map(|fact| match &fact.identity.subject {
            Subject::Session { session, .. } => Some(session.as_str()),
            _ => None,
        })
        .collect();
    sessions.dedup();
    sessions
}

#[test]
fn the_facts_of_a_session_that_reported_its_end_are_left_out() {
    let branch = fact(
        Subject::Folder {
            path: "/work".to_string(),
        },
        "git.branch",
        FactValue::Text("main".to_string()),
        at(10),
    );
    let kept = without_ended_sessions(vec![
        said("01a2", "session.state", "ended", at(20)),
        said("01a2", "agent.folder", "/work", at(15)),
        said("01b7", "session.state", "live", at(10)),
        process("01b7", at(10)),
        said("01b7", "agent.folder", "/work", at(10)),
        branch.clone(),
    ]);

    assert_eq!(sessions_in(&kept), ["01b7"]);
    assert!(kept.contains(&branch), "{kept:?}");
}

#[test]
fn the_facts_of_a_session_whose_process_is_gone_are_left_out() {
    let kept = without_ended_sessions(vec![
        said("01a2", "session.state", "live", at(10)),
        process("01a2", at(10)),
        said("01a2", "agent.folder", "/work", at(15)),
        said("01a2", "session.process_state", "gone", at(20)),
    ]);

    assert_eq!(kept, []);
}

#[test]
fn the_facts_of_a_session_whose_state_is_unknown_are_kept() {
    let facts = vec![
        said("01a2", "session.state", "live", at(10)),
        said("01a2", "agent.folder", "/work", at(15)),
    ];

    assert_eq!(without_ended_sessions(facts.clone()), facts);
}
