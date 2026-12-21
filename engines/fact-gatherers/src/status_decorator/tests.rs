use crate::{FactGatherer, FactGathererStatusDecorator};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::collections::BTreeMap;
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    keys: Vec<&'static str>,
    failing: Vec<&'static str>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.keys
                .iter()
                .map(|key| fact(key, FactValue::Text("value".to_string())))
                .collect(),
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

fn fact(key: &str, value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value,
        observed: now(),
        since: None,
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(9)
}

fn pieces(pieces: &[(&str, &str)]) -> FactValue {
    FactValue::Pieces(BTreeMap::from_iter(pieces.iter().map(|(name, value)| {
        (name.to_string(), FactValue::Text(value.to_string()))
    })))
}

fn make_sut(gatherer: &GathererStub) -> FactGathererStatusDecorator<'_, &GathererStub> {
    FactGathererStatusDecorator {
        gatherer,
        status: FactIdentity {
            subject: Subject::Machine,
            key: "source.status".to_string(),
        },
        current_time: &now,
    }
}

#[test]
fn gather_adds_that_its_gatherer_was_readable_now() {
    let gatherer = GathererStub {
        keys: vec!["a"],
        failing: vec![],
    };

    let (facts, failures) = make_sut(&gatherer).gather();

    assert_eq!(
        facts,
        vec![
            fact("a", FactValue::Text("value".to_string())),
            fact("source.status", pieces(&[("state", "readable")])),
        ]
    );
    assert!(failures.is_empty());
}

#[test]
fn gather_adds_that_its_gatherer_was_unreadable_and_why_and_still_returns_its_failures() {
    let gatherer = GathererStub {
        keys: vec!["a"],
        failing: vec!["permission denied", "disk full"],
    };

    let (facts, failures) = make_sut(&gatherer).gather();

    assert_eq!(
        facts,
        vec![
            fact("a", FactValue::Text("value".to_string())),
            fact(
                "source.status",
                pieces(&[
                    ("state", "unreadable"),
                    ("reason", "permission denied; disk full")
                ])
            ),
        ]
    );
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["permission denied", "disk full"]
    );
}
