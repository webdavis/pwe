use super::joined;
use crate::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn fact(key: &str, value: &str, since: Option<u64>, observed: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: at(observed),
        since: since.map(at),
    }
}

#[test]
fn joined_keeps_a_saved_fact_no_fresh_fact_names() {
    let saved = vec![fact("git.branch", "main", Some(5), 10)];

    let joined = joined(saved.clone(), &[fact("git.head", "abc", None, 20)]);

    assert_eq!(joined[0], saved[0]);
}
