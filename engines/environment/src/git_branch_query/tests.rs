use super::map;
use crate::{EnvironmentFact, FactIdentity};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

#[test]
fn map_reads_the_branch_git_printed() {
    let facts = map("feat/environment\n", now());

    assert_eq!(
        facts,
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                key: "git.branch".to_string()
            },
            value: "feat/environment".to_string(),
            observed: now(),
        }])
    );
}

#[test]
fn map_reads_no_branch_when_git_printed_none() {
    assert_eq!(map("\n", now()), Ok(vec![]));
}
