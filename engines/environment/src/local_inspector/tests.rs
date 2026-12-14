use super::LocalEnvironmentInspector;
use crate::{
    Clock, EnvironmentFact, EnvironmentInspector, FactCachePolicy, FactChange, FactIdentity,
    FactStore, FactValue, FailureKind, Inspection, InspectionFailure, SavedFact,
    SavingEnvironmentInspector, SourceFailure, Subject,
};
use std::cell::RefCell;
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

#[derive(Default)]
struct StoreFake {
    saved: RefCell<Vec<SavedFact>>,
}

impl FactStore for StoreFake {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(self.saved.borrow().clone())
    }

    fn insert(
        &self,
        changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure> {
        let changes = changes(self.saved.borrow().clone());
        let mut saved = self.saved.borrow_mut();
        for change in changes {
            match change {
                FactChange::Began(fact) => {
                    saved.retain(|held| held.identity != fact.identity);
                    saved.push(SavedFact {
                        identity: fact.identity,
                        value: fact.value,
                        since: fact.observed,
                        observed: fact.observed,
                    });
                }
                FactChange::Continued { identity, observed } => saved
                    .iter_mut()
                    .filter(|held| held.identity == identity)
                    .for_each(|held| held.observed = observed),
            }
        }
        Ok(())
    }
}

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
        self.inspection.clone()
    }
}

fn open(number: u64, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::PullRequest {
                repository: "example-owner/lantern".to_string(),
                number,
            },
            key: "pull_request.state".to_string(),
        },
        value: FactValue::Text("open".to_string()),
        observed,
    }
}

fn save(store: &StoreFake, facts: Vec<EnvironmentFact>) {
    let inner = InspectorStub {
        inspection: Inspection {
            facts,
            failures: vec![],
        },
    };
    SavingEnvironmentInspector {
        inner: &inner,
        store,
    }
    .inspect();
}

#[test]
fn a_pull_request_github_stopped_listing_is_left_out_while_one_it_lists_again_stays() {
    let store = StoreFake::default();
    let policy = FactCachePolicy::FIVE_MINUTES;
    let first = at(1_000) - policy.max_age - Duration::from_secs(1);
    let second = at(1_000) - policy.max_age + Duration::from_secs(1);
    save(&store, vec![open(25, first), open(20, first)]);
    save(&store, vec![open(25, second)]);
    let sut = LocalEnvironmentInspector {
        store: &store,
        policy,
        clock: &FixedClock,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![open(25, second)]);
}
