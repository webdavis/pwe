use super::SavingEnvironmentInspector;
use crate::{
    EnvironmentFact, EnvironmentInspector, FactChange, FactIdentity, FactStore, Inspection,
    InspectionFailure, SavedFact, Subject,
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
    saved: Result<Vec<SavedFact>, String>,
    inserted: RefCell<Vec<Vec<FactChange>>>,
    insertion: Result<(), String>,
}

impl FactStore for StoreSpy {
    fn retrieve(&self) -> Result<Vec<SavedFact>, String> {
        self.saved.clone()
    }

    fn insert(&self, changes: &[FactChange]) -> Result<(), String> {
        self.inserted.borrow_mut().push(changes.to_vec());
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
        value: value.to_string(),
        observed: at(seconds),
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
                identity: branch(),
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
