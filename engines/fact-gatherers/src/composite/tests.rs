use crate::{FactGatherer, FactGathererComposite};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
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

#[test]
fn gather_returns_what_every_gatherer_gathered_in_order() {
    let first = GathererStub {
        keys: vec!["a", "b"],
        failing: vec!["first failed"],
    };
    let second = GathererStub {
        keys: vec!["c"],
        failing: vec!["second failed", "and again"],
    };
    let sut = FactGathererComposite {
        gatherers: &[&first, &second],
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("a"), fact("b"), fact("c")]);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["first failed", "second failed", "and again"]
    );
}
