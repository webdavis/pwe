use super::SavingEnvironmentInspector;
use crate::{
    EnvironmentFact, EnvironmentInspector, FactChange, FactIdentity, FactStore, FactValue,
    FailureKind, Inspection, InspectionFailure, SavedFact, SourceFailure, Subject,
};
use std::cell::RefCell;
use std::time::{Duration, SystemTime};

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
        self.inspection.clone()
    }
}

struct StoreSpy {
    saved: Result<Vec<SavedFact>, SourceFailure>,
    inserted: RefCell<Vec<Vec<FactChange>>>,
    insertion: Result<(), SourceFailure>,
}

impl FactStore for StoreSpy {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }

    fn insert(
        &self,
        changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure> {
        self.inserted
            .borrow_mut()
            .push(changes(self.saved.clone()?));
        self.insertion.clone()
    }
}

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn branch() -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: "git.branch".to_string(),
    }
}

fn observed(value: &str, seconds: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: branch(),
        value: FactValue::Text(value.to_string()),
        observed: at(seconds),
    }
}

fn saved(value: &str, since: u64, observed: u64) -> SavedFact {
    SavedFact {
        identity: branch(),
        value: FactValue::Text(value.to_string()),
        since: at(since),
        observed: at(observed),
    }
}

fn finding(facts: Vec<EnvironmentFact>) -> InspectorStub {
    InspectorStub {
        inspection: Inspection {
            facts,
            failures: vec![],
        },
    }
}

fn store_holding(saved: Vec<SavedFact>) -> StoreSpy {
    StoreSpy {
        saved: Ok(saved),
        inserted: RefCell::new(vec![]),
        insertion: Ok(()),
    }
}

#[test]
fn inspect_returns_what_its_inspector_found() {
    let inner = InspectorStub {
        inspection: Inspection {
            facts: vec![observed("main", 10)],
            failures: vec![InspectionFailure {
                identity: Some(branch()),
                kind: FailureKind::Refused,
                message: "gh: no token".to_string(),
            }],
        },
    };
    let store = store_holding(vec![]);
    let sut = SavingEnvironmentInspector {
        inner: &inner,
        store: &store,
    };

    assert_eq!(sut.inspect(), inner.inspection);
}

fn changes_saved(facts: Vec<EnvironmentFact>, saved: Vec<SavedFact>) -> Vec<FactChange> {
    let inner = finding(facts);
    let store = store_holding(saved);
    let sut = SavingEnvironmentInspector {
        inner: &inner,
        store: &store,
    };

    sut.inspect();

    store.inserted.borrow().concat()
}

#[test]
fn inspect_saves_a_fact_it_has_not_saved_before() {
    let changes = changes_saved(vec![observed("main", 10)], vec![]);

    assert_eq!(changes, vec![FactChange::Began(observed("main", 10))]);
}

#[test]
fn inspect_continues_a_saved_fact_whose_value_it_finds_again() {
    let changes = changes_saved(vec![observed("main", 20)], vec![saved("main", 5, 10)]);

    assert_eq!(
        changes,
        vec![FactChange::Continued {
            identity: branch(),
            observed: at(20),
        }]
    );
}

#[test]
fn inspect_saves_a_fact_whose_value_differs_from_the_saved_one() {
    let changes = changes_saved(vec![observed("feat", 20)], vec![saved("main", 5, 10)]);

    assert_eq!(changes, vec![FactChange::Began(observed("feat", 20))]);
}

#[test]
fn inspect_saves_nothing_for_a_fact_no_newer_than_the_saved_one() {
    for (value, seconds) in [("main", 10), ("feat", 10), ("old", 3)] {
        let changes = changes_saved(vec![observed(value, seconds)], vec![saved("main", 5, 10)]);

        assert_eq!(changes, vec![], "{value} at {seconds}");
    }
}

#[test]
fn inspect_compares_each_fact_with_the_one_found_before_it() {
    let changes = changes_saved(
        vec![
            observed("main", 10),
            observed("main", 20),
            observed("feat", 30),
            observed("feat", 30),
        ],
        vec![],
    );

    assert_eq!(
        changes,
        vec![
            FactChange::Began(observed("main", 10)),
            FactChange::Continued {
                identity: branch(),
                observed: at(20),
            },
            FactChange::Began(observed("feat", 30)),
        ]
    );
}

#[test]
fn inspect_reports_each_fact_its_store_could_not_save_and_still_returns_it() {
    let disk_full = SourceFailure {
        kind: FailureKind::Unavailable,
        message: "disk full".to_string(),
    };
    for (saved, insertion) in [
        (Err(disk_full.clone()), Ok(())),
        (Ok(vec![]), Err(disk_full.clone())),
    ] {
        let inner = finding(vec![observed("main", 10), observed("main", 20)]);
        let store = StoreSpy {
            saved,
            inserted: RefCell::new(vec![]),
            insertion,
        };
        let sut = SavingEnvironmentInspector {
            inner: &inner,
            store: &store,
        };

        let inspection = sut.inspect();

        assert_eq!(inspection.facts, inner.inspection.facts);
        assert_eq!(
            inspection.failures,
            vec![InspectionFailure {
                identity: Some(branch()),
                kind: FailureKind::Unsaved,
                message: "not saved: disk full".to_string(),
            }]
        );
    }
}
