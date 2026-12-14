use super::LocalEnvironmentInspector;
use crate::{
    Clock, EnvironmentFact, EnvironmentInspector, FactCachePolicy, FactChange, FactIdentity,
    FactStore, FactValue, FailureKind, InspectionFailure, SavedFact, SourceFailure, Subject,
};
use std::time::{Duration, SystemTime};

struct StoreStub {
    saved: Result<Vec<SavedFact>, SourceFailure>,
}

impl FactStore for StoreStub {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure> {
        self.saved.clone()
    }

    fn insert(
        &self,
        _changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure> {
        Ok(())
    }
}

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        at(1_000)
    }
}

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn identity(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: key.to_string(),
    }
}

fn saved(key: &str, observed: u64) -> SavedFact {
    SavedFact {
        identity: identity(key),
        value: FactValue::Text("value".to_string()),
        since: at(1),
        observed: at(observed),
    }
}

fn fact(key: &str, observed: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: identity(key),
        value: FactValue::Text("value".to_string()),
        observed: at(observed),
    }
}

fn make_sut(store: &StoreStub) -> LocalEnvironmentInspector<'_> {
    LocalEnvironmentInspector {
        store,
        policy: FactCachePolicy {
            max_age: Duration::from_secs(100),
        },
        clock: &FixedClock,
    }
}

#[test]
fn inspect_returns_each_saved_fact_as_observed_when_it_was_last_seen() {
    let store = StoreStub {
        saved: Ok(vec![saved("git.branch", 950), saved("git.head", 990)]),
    };
    let sut = make_sut(&store);

    let inspection = sut.inspect();

    assert_eq!(
        inspection.facts,
        vec![fact("git.branch", 950), fact("git.head", 990)]
    );
    assert_eq!(inspection.failures, vec![]);
}

#[test]
fn inspect_leaves_out_a_saved_fact_older_than_its_policy_allows() {
    let store = StoreStub {
        saved: Ok(vec![saved("too.old", 899), saved("just.fresh", 900)]),
    };
    let sut = make_sut(&store);

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("just.fresh", 900)]);
}

#[test]
fn inspect_reports_a_store_it_could_not_read_as_a_failure_that_names_no_fact() {
    let store = StoreStub {
        saved: Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        }),
    };
    let sut = make_sut(&store);

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![]);
    assert_eq!(
        inspection.failures,
        vec![InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        }]
    );
}
