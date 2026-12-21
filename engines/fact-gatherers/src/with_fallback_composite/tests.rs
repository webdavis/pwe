use crate::{FactGatherer, FactGathererWithFallbackComposite};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::cell::Cell;
use std::error::Error;
use std::time::SystemTime;

struct GathererSpy {
    keys: Vec<&'static str>,
    failing: Vec<&'static str>,
    asked: Cell<usize>,
}

impl FactGatherer for GathererSpy {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        self.asked.set(self.asked.get() + 1);
        (
            self.keys.iter().map(|key| fact(key)).collect(),
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

fn gathering(keys: &[&'static str], failing: &[&'static str]) -> GathererSpy {
    GathererSpy {
        keys: keys.to_vec(),
        failing: failing.to_vec(),
        asked: Cell::new(0),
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
fn gather_returns_what_its_primary_gathered_without_asking_its_fallback() {
    let primary = gathering(&["fresh"], &[]);
    let fallback = gathering(&["remembered"], &[]);
    let sut = FactGathererWithFallbackComposite {
        primary: &primary,
        fallback: &fallback,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("fresh")]);
    assert_eq!(messages(&failures), Vec::<String>::new());
    assert_eq!(fallback.asked.get(), 0);
}

#[test]
fn gather_adds_what_its_fallback_gathered_when_its_primary_failed_and_keeps_every_failure() {
    let primary = gathering(&["partly"], &["no network"]);
    let fallback = gathering(&["remembered"], &["disk gone"]);
    let sut = FactGathererWithFallbackComposite {
        primary: &primary,
        fallback: &fallback,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("partly"), fact("remembered")]);
    assert_eq!(messages(&failures), vec!["no network", "disk gone"]);
}
