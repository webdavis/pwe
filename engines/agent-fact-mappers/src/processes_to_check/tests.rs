use crate::processes_to_check;
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn session(id: &str) -> Subject {
    Subject::Session {
        harness: "omp".to_string(),
        session: id.to_string(),
    }
}

fn fact(id: &str, key: &str, value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: session(id),
            key: key.to_string(),
        },
        value,
        observed: SystemTime::UNIX_EPOCH,
        since: Some(SystemTime::UNIX_EPOCH),
    }
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

fn with_process(id: &str, state: &str, pid: f64) -> Vec<EnvironmentFact> {
    vec![
        fact(id, "session.state", text(state)),
        fact(
            id,
            "session.process",
            FactValue::Pieces(BTreeMap::from([
                ("pid".to_string(), FactValue::Number(pid)),
                ("started".to_string(), text("Fri Dec 18 07:30:51 2026")),
            ])),
        ),
    ]
}

#[test]
fn the_processes_to_check_are_those_of_the_sessions_that_need_a_check_under_their_process_state() {
    let facts = [
        with_process("01a2", "live", 4242.0),
        with_process("01b7", "ended", 5151.0),
    ]
    .concat();

    assert_eq!(
        processes_to_check(&facts),
        (
            vec![(
                FactIdentity {
                    subject: session("01a2"),
                    key: "session.process_state".to_string(),
                },
                4242,
                "Fri Dec 18 07:30:51 2026".to_string()
            )],
            vec![]
        )
    );
}

#[test]
fn a_process_reported_without_when_it_started_is_not_checked_and_is_a_failure_naming_its_session() {
    let facts = [
        fact("01a2", "session.state", text("live")),
        fact(
            "01a2",
            "session.process",
            FactValue::Pieces(BTreeMap::from([(
                "pid".to_string(),
                FactValue::Number(4242.0),
            )])),
        ),
    ];

    assert_eq!(
        processes_to_check(&facts),
        (
            vec![],
            vec![InspectionFailure {
                identity: Some(FactIdentity {
                    subject: session("01a2"),
                    key: "session.process".to_string(),
                }),
                kind: FailureKind::Unreadable,
                message: "omp session 01a2: unreadable value".to_string(),
            }]
        )
    );
}
