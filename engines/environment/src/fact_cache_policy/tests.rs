use super::FactCachePolicy;
use crate::Subject;
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

#[test]
fn a_pull_request_fact_older_than_five_minutes_is_not_allowed_and_one_younger_is() {
    let pull_request = Subject::PullRequest {
        repository: "example-owner/lantern".to_string(),
        number: 25,
    };

    assert!(!FactCachePolicy::allows(
        &pull_request,
        ago(5 * 60 + 1),
        now()
    ));
    assert!(FactCachePolicy::allows(
        &pull_request,
        ago(5 * 60 - 1),
        now()
    ));
}

#[test]
fn a_session_fact_is_allowed_however_old() {
    let session = Subject::Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
    };

    assert!(FactCachePolicy::allows(
        &session,
        SystemTime::UNIX_EPOCH,
        now()
    ));
}

#[test]
fn any_other_fact_is_allowed_for_a_day() {
    let day = 24 * 60 * 60;
    for subject in [
        Subject::Folder {
            path: "/work".to_string(),
        },
        Subject::Machine,
        Subject::Account {
            provider: "github".to_string(),
            account: "example-owner".to_string(),
        },
    ] {
        assert!(
            FactCachePolicy::allows(&subject, ago(day), now()),
            "{subject:?}"
        );
        assert!(
            !FactCachePolicy::allows(&subject, ago(day + 1), now()),
            "{subject:?}"
        );
    }
}
