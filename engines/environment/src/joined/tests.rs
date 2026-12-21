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

#[test]
fn joined_keeps_when_a_value_began_and_takes_the_newer_observation_of_the_same_value() {
    let joined = joined(
        vec![fact("git.branch", "main", Some(5), 10)],
        &[fact("git.branch", "main", None, 20)],
    );

    assert_eq!(joined, vec![fact("git.branch", "main", Some(5), 20)]);
}

#[test]
fn joined_takes_a_newer_other_value_as_begun_when_it_was_observed() {
    let joined = joined(
        vec![fact("git.branch", "main", Some(5), 10)],
        &[fact("git.branch", "feat", None, 20)],
    );

    assert_eq!(joined, vec![fact("git.branch", "feat", Some(20), 20)]);
}

#[test]
fn joined_changes_nothing_for_a_fresh_fact_no_newer_than_the_saved_one() {
    let saved = vec![fact("git.branch", "main", Some(5), 10)];
    for (value, seconds) in [("main", 10), ("old", 3)] {
        let joined = joined(saved.clone(), &[fact("git.branch", value, None, seconds)]);

        assert_eq!(joined, saved, "{value} at {seconds}");
    }
}

#[test]
fn joined_takes_the_later_of_two_values_observed_at_the_same_moment() {
    let joined = joined(
        vec![],
        &[
            fact("agent.state", "working", None, 20),
            fact("agent.state", "blocked", None, 20),
        ],
    );

    assert_eq!(joined, vec![fact("agent.state", "blocked", Some(20), 20)]);
}

#[test]
fn joined_takes_a_fact_only_fresh_as_begun_when_it_was_first_observed_after_the_saved_ones() {
    let joined = joined(
        vec![fact("git.branch", "main", Some(5), 10)],
        &[
            fact("git.head", "abc", None, 20),
            fact("git.head", "abc", None, 30),
        ],
    );

    assert_eq!(
        joined,
        vec![
            fact("git.branch", "main", Some(5), 10),
            fact("git.head", "abc", Some(20), 30),
        ]
    );
}
