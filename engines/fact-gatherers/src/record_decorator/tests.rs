use crate::{FactGatherer, FactGathererRecordDecorator};
use environment::{
    EnvironmentFact, EnvironmentRecord, FactIdentity, FactValue, SaveFailure, Subject,
};
use std::cell::RefCell;
use std::error::Error;
use std::time::SystemTime;

struct GathererStub {
    keys: Vec<&'static str>,
    failing: Vec<&'static str>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.keys.iter().map(|key| fact(key)).collect(),
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

struct RecordSpy {
    saved: RefCell<Vec<Vec<EnvironmentFact>>>,
    saving: Result<(), SaveFailure>,
}

impl EnvironmentRecord for RecordSpy {
    fn save(&self, facts: &[EnvironmentFact]) -> Result<(), SaveFailure> {
        self.saved.borrow_mut().push(facts.to_vec());
        self.saving.clone()
    }
}

fn fact(key: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn messages(failures: &[Box<dyn Error>]) -> Vec<String> {
    failures.iter().map(|failure| failure.to_string()).collect()
}

#[test]
fn gather_saves_what_its_gatherer_gathered_and_returns_it() {
    let gatherer = GathererStub {
        keys: vec!["a", "b"],
        failing: vec!["no network"],
    };
    let record = RecordSpy {
        saved: RefCell::new(vec![]),
        saving: Ok(()),
    };
    let sut = FactGathererRecordDecorator {
        gatherer: &gatherer,
        record: &record,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("a"), fact("b")]);
    assert_eq!(messages(&failures), vec!["no network"]);
    assert_eq!(record.saved.into_inner(), vec![vec![fact("a"), fact("b")]]);
}

#[test]
fn gather_still_returns_facts_it_could_not_save_and_adds_that_failure_last() {
    let gatherer = GathererStub {
        keys: vec!["a"],
        failing: vec!["no network"],
    };
    let record = RecordSpy {
        saved: RefCell::new(vec![]),
        saving: Err(SaveFailure {
            message: "disk full".to_string(),
        }),
    };
    let sut = FactGathererRecordDecorator {
        gatherer: &gatherer,
        record: &record,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("a")]);
    assert_eq!(
        messages(&failures),
        vec!["no network", "not saved: disk full"]
    );
}
