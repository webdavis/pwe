use crate::{FactGatherer, FactGathererJoinComposite};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    facts: Vec<EnvironmentFact>,
    failing: Vec<&'static str>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.facts.clone(),
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

fn fact(key: &str, since: Option<u64>, observed: u64) -> EnvironmentFact {
    let at = |seconds| SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text("value".to_string()),
        observed: at(observed),
        since: since.map(at),
    }
}

#[test]
fn gather_returns_the_saved_facts_joined_with_the_fresh_ones() {
    let saved = GathererStub {
        facts: vec![fact("memory.free", Some(5), 10)],
        failing: vec![],
    };
    let fresh = GathererStub {
        facts: vec![fact("memory.free", None, 20), fact("swap.used", None, 20)],
        failing: vec![],
    };
    let sut = FactGathererJoinComposite {
        saved: &saved,
        fresh: &fresh,
    };

    let (facts, _) = sut.gather();

    assert_eq!(
        facts,
        vec![
            fact("memory.free", Some(5), 20),
            fact("swap.used", Some(20), 20)
        ]
    );
}

#[test]
fn gather_returns_the_failures_of_both_the_saved_ones_first() {
    let saved = GathererStub {
        facts: vec![],
        failing: vec!["saved facts: disk full"],
    };
    let fresh = GathererStub {
        facts: vec![],
        failing: vec!["omp-01a2.jsonl: permission denied"],
    };
    let sut = FactGathererJoinComposite {
        saved: &saved,
        fresh: &fresh,
    };

    let (_, failures) = sut.gather();

    let messages: Vec<String> = failures.iter().map(|failure| failure.to_string()).collect();
    assert_eq!(
        messages,
        [
            "saved facts: disk full",
            "omp-01a2.jsonl: permission denied"
        ]
    );
}
