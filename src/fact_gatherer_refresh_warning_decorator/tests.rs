use super::FactGathererRefreshWarningDecorator;
use crate::service_warning_view::service_warning_view;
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

fn gather(facts: Vec<EnvironmentFact>) -> Vec<String> {
    let gatherer = GathererStub { facts };
    let (_, failures) = FactGathererRefreshWarningDecorator {
        gatherer: &gatherer,
        current_time: &now,
        words: &service_warning_view,
    }
    .gather();
    failures.iter().map(|failure| failure.to_string()).collect()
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
        assert_eq!(gather(facts), ["git.branch: not a repository", failure]);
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

    assert_eq!(gather(facts), ["git.branch: not a repository"]);
}
