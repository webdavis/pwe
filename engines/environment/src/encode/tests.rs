use super::encode;
use crate::{EnvironmentFact, Inspection};
use std::time::{Duration, SystemTime};

fn fact(key: &str, value: &str, observed_ms: u64) -> EnvironmentFact {
    EnvironmentFact {
        key: key.to_string(),
        value: value.to_string(),
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(observed_ms),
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
fn each_fact_carries_its_key_its_value_and_when_it_was_observed() {
    let inspection = Inspection {
        facts: vec![fact("git.branch", "main", 1_500), fact("a", "b", 2)],
        failures: vec![],
    };

    assert_eq!(
        encode(&inspection),
        concat!(
            r#"{"version":1,"facts":["#,
            r#"{"key":"git.branch","value":"main","observed_ms":1500},"#,
            r#"{"key":"a","value":"b","observed_ms":2}"#,
            r#"],"failures":[]}"#
        )
    );
}

#[test]
fn each_failure_is_listed() {
    let inspection = Inspection {
        facts: vec![],
        failures: vec!["git: not found".to_string(), "gh: no token".to_string()],
    };

    assert_eq!(
        encode(&inspection),
        r#"{"version":1,"facts":[],"failures":["git: not found","gh: no token"]}"#
    );
}
