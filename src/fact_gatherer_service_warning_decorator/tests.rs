use super::FactGathererServiceWarningDecorator;
use crate::service_warning_view::service_warning_view;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

struct GathererStub {
    facts: Vec<EnvironmentFact>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.facts.clone(),
            vec!["git.branch: not a repository".into()],
        )
    }
}

fn machine(key: &str, value: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn gather(facts: Vec<EnvironmentFact>) -> (Vec<EnvironmentFact>, Vec<String>) {
    let gatherer = GathererStub { facts };
    let (facts, failures) = FactGathererServiceWarningDecorator {
        gatherer: &gatherer,
        words: &service_warning_view,
    }
    .gather();
    (
        facts,
        failures.iter().map(|failure| failure.to_string()).collect(),
    )
}

#[test]
fn a_stopped_service_is_a_failure_after_the_gathered_ones_and_the_facts_are_kept() {
    let facts = vec![machine("service.state", "stopped")];

    assert_eq!(
        gather(facts.clone()),
        (
            facts,
            vec![
                "git.branch: not a repository".to_string(),
                "the background service is not running: pull requests and agent processes are not being refreshed".to_string(),
            ]
        )
    );
}

#[test]
fn a_service_that_never_started_is_a_failure() {
    let facts = vec![machine("service.state", "never_started")];

    assert_eq!(
        gather(facts).1,
        [
            "git.branch: not a repository",
            "the background service has never run: pull requests and agent processes are not being refreshed",
        ]
    );
}
