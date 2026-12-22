use super::LocalEnvironmentInspector;
use crate::{
    EnvironmentFact, EnvironmentHistory, EnvironmentInspector, EnvironmentMemory,
    EnvironmentRecord, FactChange, FactIdentity, FactStore, FactValue, FailureKind,
    InspectionFailure, SaveFailure, SavedFact, SourceFailure, Subject,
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

    fn retrieve_between(
        &self,
        _since: SystemTime,
        _until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }

    fn retrieve_newest(&self, identity: &FactIdentity) -> Result<Option<SavedFact>, SourceFailure> {
        let saved = self.saved.clone()?;
        Ok(saved.into_iter().rfind(|saved| saved.identity == *identity))
    }

    fn retrieve_history(&self, identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure> {
        let saved = self.saved.clone()?;
        Ok(saved
            .into_iter()
            .filter(|saved| saved.identity == *identity)
            .collect())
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

    fn retrieve_between(
        &self,
        _since: SystemTime,
        _until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }

    fn retrieve_newest(
        &self,
        _identity: &FactIdentity,
    ) -> Result<Option<SavedFact>, SourceFailure> {
        Ok(None)
    }

    fn retrieve_history(&self, _identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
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
        since: None,
    }
}

fn held_since(since: SystemTime, fact: EnvironmentFact) -> EnvironmentFact {
    EnvironmentFact {
        since: Some(since),
        ..fact
    }
}

fn make_sut(store: &dyn FactStore) -> LocalEnvironmentInspector<'_> {
    LocalEnvironmentInspector {
        store,
        current_time: &|| at(1_000),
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
        inspection,
        Ok(vec![
            held_since(at(1), fact("git.branch", 950)),
            held_since(at(1), fact("git.head", 990))
        ])
    );
}

#[test]
fn inspect_returns_each_saved_fact_with_when_its_value_began() {
    let store = StoreStub {
        saved: Ok(vec![saved("git.branch", 950)]),
    };
    let sut = make_sut(&store);

    let inspection = sut.inspect();

    assert_eq!(inspection.map(|facts| facts[0].since), Ok(Some(at(1))));
}

fn about(subject: Subject, observed: SystemTime) -> SavedFact {
    SavedFact {
        identity: FactIdentity {
            subject,
            key: "some.key".to_string(),
        },
        value: FactValue::Text("value".to_string()),
        since: at(1),
        observed,
    }
}

fn session() -> Subject {
    Subject::Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
    }
}

fn folder() -> Subject {
    Subject::Folder {
        path: "/work".to_string(),
    }
}

fn pull_request() -> Subject {
    Subject::PullRequest {
        repository: "example-owner/lantern".to_string(),
        number: 25,
    }
}

const TWO_DAYS: u64 = 2 * 24 * 60 * 60;

#[test]
fn inspect_leaves_out_each_saved_fact_older_than_the_policy_allows_for_what_it_is_about() {
    let store = StoreStub {
        saved: Ok(vec![
            about(session(), at(1)),
            about(folder(), at(1)),
            about(pull_request(), at(TWO_DAYS - 6 * 60)),
        ]),
    };
    let sut = LocalEnvironmentInspector {
        store: &store,
        current_time: &|| at(TWO_DAYS),
    };

    let inspection = sut.inspect();

    assert_eq!(
        inspection.map(|facts| {
            facts
                .into_iter()
                .map(|fact| fact.identity.subject)
                .collect::<Vec<_>>()
        }),
        Ok(vec![session()])
    );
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

    assert_eq!(
        inspection,
        Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        })
    );
}

fn branch() -> FactIdentity {
    identity("git.branch")
}

fn observed(value: &str, seconds: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: branch(),
        value: FactValue::Text(value.to_string()),
        observed: at(seconds),
        since: None,
    }
}

fn held(value: &str, since: u64, observed: u64) -> SavedFact {
    SavedFact {
        identity: branch(),
        value: FactValue::Text(value.to_string()),
        since: at(since),
        observed: at(observed),
    }
}

fn changes_saved(facts: Vec<EnvironmentFact>, saved: Vec<SavedFact>) -> Vec<FactChange> {
    let store = StoreSpy {
        saved: Ok(saved),
        inserted: RefCell::new(vec![]),
        insertion: Ok(()),
    };
    let sut = make_sut(&store);

    let _ = sut.save(&facts);

    store.inserted.borrow().concat()
}

#[test]
fn save_saves_a_fact_it_has_not_saved_before() {
    let changes = changes_saved(vec![observed("main", 10)], vec![]);

    assert_eq!(changes, vec![FactChange::Began(observed("main", 10))]);
}

#[test]
fn save_continues_a_saved_fact_whose_value_it_is_handed_again() {
    let changes = changes_saved(vec![observed("main", 20)], vec![held("main", 5, 10)]);

    assert_eq!(
        changes,
        vec![FactChange::Continued {
            identity: branch(),
            observed: at(20),
        }]
    );
}

#[test]
fn save_saves_a_fact_whose_value_differs_from_the_saved_one() {
    let changes = changes_saved(vec![observed("feat", 20)], vec![held("main", 5, 10)]);

    assert_eq!(changes, vec![FactChange::Began(observed("feat", 20))]);
}

#[test]
fn save_saves_another_value_observed_at_the_same_moment_as_the_saved_one() {
    let changes = changes_saved(vec![observed("feat", 10)], vec![held("main", 5, 10)]);

    assert_eq!(changes, vec![FactChange::Began(observed("feat", 10))]);
}

#[test]
fn save_saves_nothing_for_a_fact_no_newer_than_the_saved_one() {
    for (value, seconds) in [("main", 10), ("old", 3)] {
        let changes = changes_saved(vec![observed(value, seconds)], vec![held("main", 5, 10)]);

        assert_eq!(changes, vec![], "{value} at {seconds}");
    }
}

#[test]
fn save_compares_each_fact_with_the_one_handed_before_it() {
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
fn save_saves_both_of_two_values_observed_at_the_same_moment_in_the_order_handed() {
    let changes = changes_saved(vec![observed("main", 10), observed("feat", 10)], vec![]);

    assert_eq!(
        changes,
        vec![
            FactChange::Began(observed("main", 10)),
            FactChange::Began(observed("feat", 10)),
        ]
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

    fn retrieve_between(
        &self,
        _since: SystemTime,
        _until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }

    fn retrieve_newest(
        &self,
        _identity: &FactIdentity,
    ) -> Result<Option<SavedFact>, SourceFailure> {
        Ok(None)
    }

    fn retrieve_history(&self, _identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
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
        since: None,
    }
}

#[test]
fn a_pull_request_github_stopped_listing_is_left_out_while_one_it_lists_again_stays() {
    let store = StoreFake::default();
    let first = at(1_000 - 5 * 60 - 1);
    let second = at(1_000 - 5 * 60 + 1);
    let sut = make_sut(&store);
    let _ = sut.save(&[open(25, first), open(20, first)]);
    let _ = sut.save(&[open(25, second)]);

    let inspection = sut.inspect();

    assert_eq!(inspection, Ok(vec![held_since(first, open(25, second))]));
}

struct BetweenSpy {
    held: Result<Vec<SavedFact>, SourceFailure>,
    asked: RefCell<Vec<(SystemTime, SystemTime)>>,
}

impl FactStore for BetweenSpy {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }

    fn insert(
        &self,
        _changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure> {
        Ok(())
    }

    fn retrieve_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure> {
        self.asked.borrow_mut().push((since, until));
        self.held.clone()
    }

    fn retrieve_newest(
        &self,
        _identity: &FactIdentity,
    ) -> Result<Option<SavedFact>, SourceFailure> {
        Ok(None)
    }

    fn retrieve_history(&self, _identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure> {
        Ok(vec![])
    }
}

#[test]
fn inspect_between_returns_each_value_its_store_held_between_however_old_with_when_it_began() {
    let store = BetweenSpy {
        held: Ok(vec![held("main", 2, 5), held("feat", 6, 6)]),
        asked: RefCell::new(vec![]),
    };
    let sut = make_sut(&store);

    let history = sut.inspect_between(at(5), at(6));

    assert_eq!(
        history,
        Ok(vec![
            held_since(at(2), observed("main", 5)),
            held_since(at(6), observed("feat", 6))
        ])
    );
    assert_eq!(store.asked.into_inner(), vec![(at(5), at(6))]);
}

#[test]
fn inspect_between_fails_with_what_kept_its_store_from_being_read() {
    let store = BetweenSpy {
        held: Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        }),
        asked: RefCell::new(vec![]),
    };
    let sut = make_sut(&store);

    let history = sut.inspect_between(at(5), at(6));

    assert_eq!(
        history,
        Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        })
    );
}

#[test]
fn as_a_record_it_saves_the_facts_it_is_handed() {
    let store = StoreSpy {
        saved: Ok(vec![]),
        inserted: RefCell::new(vec![]),
        insertion: Ok(()),
    };
    let sut = make_sut(&store);

    let saved = sut.save(&[observed("main", 10)]);

    assert_eq!(saved, Ok(()));
    assert_eq!(
        store.inserted.into_inner(),
        vec![vec![FactChange::Began(observed("main", 10))]]
    );
}

#[test]
fn as_a_record_it_fails_with_what_kept_its_store_from_saving() {
    let disk_full = SourceFailure {
        kind: FailureKind::Unavailable,
        message: "disk full".to_string(),
    };
    for (saved, insertion) in [
        (Err(disk_full.clone()), Ok(())),
        (Ok(vec![]), Err(disk_full.clone())),
    ] {
        let store = StoreSpy {
            saved,
            inserted: RefCell::new(vec![]),
            insertion,
        };
        let sut = make_sut(&store);

        let saved = sut.save(&[observed("main", 10)]);

        assert_eq!(
            saved,
            Err(SaveFailure {
                message: "disk full".to_string()
            })
        );
    }
}

#[test]
fn recall_returns_the_saved_fact_of_the_identity_it_is_asked_for_with_when_it_began() {
    let store = StoreStub {
        saved: Ok(vec![saved("git.branch", 950), saved("git.head", 990)]),
    };
    let sut = make_sut(&store);

    assert_eq!(
        sut.recall(&identity("git.head")),
        Ok(Some(held_since(at(1), fact("git.head", 990))))
    );
    assert_eq!(sut.recall(&identity("git.tag")), Ok(None));
}

#[test]
fn recall_returns_a_saved_fact_however_old_whatever_it_is_about() {
    let old_session = about(session(), at(1));
    let old_folder = about(folder(), at(1));
    let store = StoreStub {
        saved: Ok(vec![old_session.clone(), old_folder.clone()]),
    };
    let sut = LocalEnvironmentInspector {
        store: &store,
        current_time: &|| at(TWO_DAYS),
    };

    assert_eq!(
        sut.recall(&old_session.identity)
            .map(|fact| fact.map(|fact| fact.identity.subject)),
        Ok(Some(session()))
    );
    assert_eq!(
        sut.recall(&old_folder.identity)
            .map(|fact| fact.map(|fact| fact.identity.subject)),
        Ok(Some(folder()))
    );
}

#[test]
fn recall_fails_with_what_kept_its_store_from_being_read() {
    let store = StoreStub {
        saved: Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        }),
    };
    let sut = make_sut(&store);

    assert_eq!(
        sut.recall(&identity("git.branch")),
        Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        })
    );
}

#[test]
fn inspect_history_returns_every_value_one_fact_held_with_when_each_began() {
    let store = StoreStub {
        saved: Ok(vec![
            held("main", 2, 5),
            saved("git.head", 5),
            held("feat", 6, 6),
        ]),
    };
    let sut = make_sut(&store);

    assert_eq!(
        sut.inspect_history(&branch()),
        Ok(vec![
            held_since(at(2), observed("main", 5)),
            held_since(at(6), observed("feat", 6))
        ])
    );
}

#[test]
fn inspect_history_fails_with_what_kept_its_store_from_being_read() {
    let store = StoreStub {
        saved: Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        }),
    };
    let sut = make_sut(&store);

    assert_eq!(
        sut.inspect_history(&branch()),
        Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: "saved facts: disk gone".to_string(),
        })
    );
}
