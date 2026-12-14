use super::map;
use crate::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn folder() -> Subject {
    Subject::Folder {
        path: "/work/pwe".to_string(),
    }
}

#[test]
fn map_reads_the_branch_git_printed() {
    let facts = map("feat/environment\n", &folder(), now());

    assert_eq!(
        facts,
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: folder(),
                key: "git.branch".to_string(),
            },
            value: FactValue::Text("feat/environment".to_string()),
            observed: now(),
        }])
    );
}

#[test]
fn map_reads_no_branch_when_git_printed_none() {
    assert_eq!(map("\n", &folder(), now()), Ok(vec![]));
}
