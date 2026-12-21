use crate::{FactGatherer, FactGathererWithFallbackForMissingComposite};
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

fn wanted(identity: &FactIdentity) -> bool {
    identity.key == "wanted"
}

#[test]
fn gather_keeps_what_its_primary_gathered_without_asking_its_fallback_when_it_gathered_a_wanted_fact()
 {
    let primary = gathering(&["other", "wanted"], &["other failed"]);
    let fallback = gathering(&["wanted"], &[]);
    let sut = FactGathererWithFallbackForMissingComposite {
        primary: &primary,
        fallback: &fallback,
        wanted: &wanted,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("other"), fact("wanted")]);
    assert_eq!(messages(&failures), vec!["other failed"]);
    assert_eq!(fallback.asked.get(), 0);
}

#[test]
fn gather_adds_what_its_fallback_gathered_when_its_primary_gathered_no_wanted_fact_even_without_failing()
 {
    let primary = gathering(&["other"], &[]);
    let fallback = gathering(&["wanted"], &["fallback failed"]);
    let sut = FactGathererWithFallbackForMissingComposite {
        primary: &primary,
        fallback: &fallback,
        wanted: &wanted,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("other"), fact("wanted")]);
    assert_eq!(messages(&failures), vec!["fallback failed"]);
}
