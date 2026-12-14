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
