use crate::{process_to_check, record, running, unreadable_record};
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};
use std::collections::BTreeMap;
use std::time::SystemTime;

fn machine(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: key.to_string(),
    }
}

fn kept(value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: machine("service.process"),
        value,
        observed: SystemTime::UNIX_EPOCH,
        since: Some(SystemTime::UNIX_EPOCH),
    }
}

#[test]
fn the_kept_process_of_the_service_is_checked_under_its_process_state() {
    let saved = kept(FactValue::Pieces(BTreeMap::from([
        ("pid".to_string(), FactValue::Number(777.0)),
        (
            "started".to_string(),
            FactValue::Text("Fri Dec 18 07:30:51 2026".to_string()),
        ),
    ])));

    assert_eq!(
        process_to_check(&saved),
        Some((
            machine("service.process_state"),
            777,
            "Fri Dec 18 07:30:51 2026".to_string()
        ))
    );
}

#[test]
fn a_kept_process_that_cannot_be_understood_gives_nothing_to_check() {
    for value in [
        FactValue::Text("777".to_string()),
        FactValue::Pieces(BTreeMap::from([(
            "pid".to_string(),
            FactValue::Number(777.0),
        )])),
    ] {
        assert_eq!(process_to_check(&kept(value)), None);
    }
}

#[test]
fn the_service_runs_when_its_checked_process_state_says_running() {
    let checked = |state: &str| EnvironmentFact {
        identity: machine("service.process_state"),
        value: FactValue::Text(state.to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    };

    assert!(running(&[checked("running")]));
    assert!(!running(&[checked("gone")]));
}

#[test]
fn the_record_of_the_service_is_its_service_process_fact() {
    assert_eq!(record(), machine("service.process"));
}

#[test]
fn a_record_that_cannot_be_understood_is_a_failure_naming_it() {
    assert_eq!(
        unreadable_record(),
        InspectionFailure {
            identity: Some(machine("service.process")),
            kind: FailureKind::Unreadable,
            message: "unreadable value".to_string(),
        }
    );
}
