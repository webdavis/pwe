use super::{encode, encode_history};
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, Inspection, InspectionFailure, Subject,
};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

fn fact(key: &str, value: &str, observed_ms: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(observed_ms),
        since: None,
    }
}

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: Some(FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: "git.branch".to_string(),
        }),
        kind: FailureKind::Refused,
        message: message.to_string(),
    }
}

#[test]
fn an_empty_inspection_is_a_versioned_object_with_no_facts_and_no_failures() {
    assert_eq!(
        encode(&Inspection::default()),
        r#"{"version":1,"facts":[],"failures":[]}"#
    );
}

#[test]
fn each_fact_carries_its_subject_its_key_its_value_and_when_it_was_observed() {
    let inspection = Inspection {
        facts: vec![fact("git.branch", "main", 1_500), fact("a", "b", 2)],
        failures: vec![],
    };

    assert_eq!(
        encode(&inspection),
        concat!(
            r#"{"version":1,"facts":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","value":"main","observed_ms":1500},"#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"a","value":"b","observed_ms":2}"#,
            r#"],"failures":[]}"#
        )
    );
}

#[test]
fn a_fact_that_says_when_its_value_began_carries_it_before_when_it_was_observed() {
    let inspection = Inspection {
        facts: vec![EnvironmentFact {
            since: Some(SystemTime::UNIX_EPOCH + Duration::from_millis(1_000)),
            ..fact("git.branch", "main", 1_500)
        }],
        failures: vec![],
    };

    assert_eq!(
        encode(&inspection),
        concat!(
            r#"{"version":1,"facts":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","value":"main","since_ms":1000,"observed_ms":1500}"#,
            r#"],"failures":[]}"#
        )
    );
}

#[test]
fn each_failure_carries_the_fact_it_names_its_kind_and_its_message() {
    let inspection = Inspection {
        facts: vec![],
        failures: vec![failure("git: not found"), failure("gh: no token")],
    };

    assert_eq!(
        encode(&inspection),
        concat!(
            r#"{"version":1,"facts":[],"failures":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","kind":"refused","message":"git: not found"},"#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","kind":"refused","message":"gh: no token"}"#,
            r#"]}"#
        )
    );
}

#[test]
fn quotes_backslashes_and_control_characters_are_escaped() {
    let inspection = Inspection {
        facts: vec![fact("a\"b", "c\\d\n", 0)],
        failures: vec![failure("tab\tand\u{1}")],
    };

    assert_eq!(
        encode(&inspection),
        concat!(
            r#"{"version":1,"facts":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"a\"b","value":"c\\d\u000a","observed_ms":0}"#,
            r#"],"failures":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","kind":"refused","message":"tab\u0009and\u0001"}"#,
            r#"]}"#
        )
    );
}

#[test]
fn the_saved_example_is_what_encode_writes() {
    let inspection = Inspection {
        facts: vec![
            fact("git.branch", "feat/\"quoted\"", 1_765_670_400_000),
            EnvironmentFact {
                value: FactValue::Pieces(BTreeMap::from([
                    ("total_bytes".to_string(), FactValue::Number(16.0)),
                    ("used_bytes".to_string(), FactValue::Number(8.5)),
                ])),
                ..fact("machine.memory", "", 1_765_670_400_000)
            },
            EnvironmentFact {
                identity: FactIdentity {
                    subject: Subject::PullRequest {
                        repository: "example-owner/lantern".to_string(),
                        number: 25,
                    },
                    key: "pull_request.checks".to_string(),
                },
                ..fact("", "failure", 1_765_670_400_000)
            },
        ],
        failures: vec![
            failure("git: not a repository\n"),
            InspectionFailure {
                identity: None,
                kind: FailureKind::Unavailable,
                message: "saved facts: disk full".to_string(),
            },
            InspectionFailure {
                identity: Some(FactIdentity {
                    subject: Subject::Machine,
                    key: "machine.memory".to_string(),
                }),
                kind: FailureKind::Unreadable,
                message: "memory_pressure: unreadable answer".to_string(),
            },
            InspectionFailure {
                identity: None,
                kind: FailureKind::Lost,
                message: "journal: session 01a2 lost events 2 to 3".to_string(),
            },
            InspectionFailure {
                kind: FailureKind::Unsaved,
                message: "not saved: disk full".to_string(),
                ..failure("")
            },
        ],
    };

    assert_eq!(
        format!("{}\n", encode(&inspection)),
        include_str!("../../../../contract/environment-facts.json")
    );
}

#[test]
fn a_failure_that_names_no_fact_carries_only_its_kind_and_its_message() {
    let inspection = Inspection {
        facts: vec![],
        failures: vec![InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        }],
    };

    assert_eq!(
        encode(&inspection),
        r#"{"version":1,"facts":[],"failures":[{"kind":"unavailable","message":"saved facts: disk full"}]}"#
    );
}

#[test]
fn an_empty_history_is_a_versioned_object_with_no_saved_facts() {
    assert_eq!(encode_history(&[]), r#"{"version":1,"history":[]}"#);
}

#[test]
fn each_saved_fact_carries_its_identity_its_value_and_how_long_it_held() {
    let held = |value: &str, since_ms: u64, observed_ms: u64| EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: "git.branch".to_string(),
        },
        value: FactValue::Text(value.to_string()),
        since: Some(SystemTime::UNIX_EPOCH + Duration::from_millis(since_ms)),
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(observed_ms),
    };

    assert_eq!(
        encode_history(&[held("main", 1_000, 2_500), held("feat/\"x\"", 3_000, 3_000)]),
        concat!(
            r#"{"version":1,"history":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","#,
            r#""value":"main","since_ms":1000,"observed_ms":2500},"#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","#,
            r#""value":"feat/\"x\"","since_ms":3000,"observed_ms":3000}"#,
            r#"]}"#
        )
    );
}

#[test]
fn the_saved_history_example_is_what_encode_history_writes() {
    let history = [EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: "git.branch".to_string(),
        },
        value: FactValue::Text("feat/\"quoted\"".to_string()),
        since: Some(SystemTime::UNIX_EPOCH + Duration::from_millis(1_765_670_400_000)),
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(1_765_674_000_000),
    }];

    assert_eq!(
        format!("{}\n", encode_history(&history)),
        include_str!("../../../../contract/environment-history.json")
    );
}
