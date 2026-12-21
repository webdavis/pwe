use super::ServiceWarningFactGatherer;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::{Duration, SystemTime};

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

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(100_000)
}

fn machine(key: &str, value: &str, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed,
        since: None,
    }
}

fn gather(facts: Vec<EnvironmentFact>) -> (Vec<EnvironmentFact>, Vec<String>) {
    let gatherer = GathererStub { facts };
    let (facts, failures) = ServiceWarningFactGatherer {
        gatherer: &gatherer,
        current_time: &now,
        warns_about_refresh: true,
    }
    .gather();
    (
        facts,
        failures.iter().map(|failure| failure.to_string()).collect(),
    )
}

#[test]
fn a_stopped_service_is_a_failure_after_the_gathered_ones_and_the_facts_are_kept() {
    let facts = vec![machine("service.state", "stopped", now())];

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
    let facts = vec![machine("service.state", "never_started", now())];

    assert_eq!(
        gather(facts).1,
        [
            "git.branch: not a repository",
            "the background service has never run: pull requests and agent processes are not being refreshed",
        ]
    );
}

#[test]
fn pull_requests_not_refreshed_in_five_minutes_while_the_service_runs_are_a_failure() {
    let running = machine("service.state", "running", now());
    let twelve_minutes_ago = now() - Duration::from_secs(12 * 60);
    for (facts, failure) in [
        (
            vec![
                running.clone(),
                machine("github.refreshed", "ok", twelve_minutes_ago),
            ],
            "pull requests were last refreshed 12m ago",
        ),
        (vec![running], "pull requests have never been refreshed"),
    ] {
        assert_eq!(gather(facts).1, ["git.branch: not a repository", failure],);
    }
}

#[test]
fn nothing_is_added_while_the_service_runs_and_pull_requests_were_refreshed_in_five_minutes() {
    let facts = vec![
        machine("service.state", "running", now()),
        machine(
            "github.refreshed",
            "ok",
            now() - Duration::from_secs(5 * 60),
        ),
    ];

    assert_eq!(gather(facts).1, ["git.branch: not a repository"]);
}

#[test]
fn a_service_state_that_is_not_text_adds_nothing() {
    let facts = vec![EnvironmentFact {
        value: FactValue::Number(1.0),
        ..machine("service.state", "", now())
    }];

    assert_eq!(gather(facts).1, ["git.branch: not a repository"]);
}
