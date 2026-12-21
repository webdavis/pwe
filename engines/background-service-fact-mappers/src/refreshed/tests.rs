use crate::refreshed;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

#[test]
fn pull_requests_were_last_refreshed_when_github_refreshed_was_last_observed() {
    let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500);
    let refreshed_fact = EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: "github.refreshed".to_string(),
        },
        value: FactValue::Text("ok".to_string()),
        observed,
        since: Some(SystemTime::UNIX_EPOCH),
    };

    assert_eq!(refreshed(&[refreshed_fact]), Some(observed));
    assert_eq!(refreshed(&[]), None);
}
