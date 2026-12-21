use crate::{FactGatherer, FactGathererRefreshedDecorator};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    failing: Vec<&'static str>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            vec![fact("pull_request.state", "open")],
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

fn fact(key: &str, value: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: now(),
        since: None,
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(9)
}

fn make_sut(gatherer: &GathererStub) -> FactGathererRefreshedDecorator<'_, &GathererStub> {
    FactGathererRefreshedDecorator {
        gatherer,
        refreshed: FactIdentity {
            subject: Subject::Machine,
            key: "github.refreshed".to_string(),
        },
        current_time: &now,
    }
}

#[test]
fn gather_adds_that_its_source_was_refreshed_now_after_a_round_without_failures() {
    let gatherer = GathererStub { failing: vec![] };

    let (facts, failures) = make_sut(&gatherer).gather();

    assert_eq!(
        facts,
        vec![
            fact("pull_request.state", "open"),
            fact("github.refreshed", "ok"),
        ]
    );
    assert!(failures.is_empty());
}

#[test]
fn gather_adds_nothing_after_a_round_with_a_failure_and_still_returns_it() {
    let gatherer = GathererStub {
        failing: vec!["gh: no token"],
    };

    let (facts, failures) = make_sut(&gatherer).gather();

    assert_eq!(facts, vec![fact("pull_request.state", "open")]);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["gh: no token"]
    );
}
