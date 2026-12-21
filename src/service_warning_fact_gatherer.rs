#[cfg(test)]
mod tests;

use crate::agent_view::age;
use environment::{EnvironmentFact, FactValue, Subject};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::{Duration, SystemTime};

const PULL_REQUESTS_REFRESHED_WITHIN: Duration = Duration::from_secs(5 * 60);

pub struct ServiceWarningFactGatherer<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub current_time: &'a dyn Fn() -> SystemTime,
    pub warns_about_refresh: bool,
}

impl FactGatherer for ServiceWarningFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, mut failures) = self.gatherer.gather();
        let machine = |key: &str| {
            facts
                .iter()
                .find(|fact| fact.identity.subject == Subject::Machine && fact.identity.key == key)
        };
        let service = machine("service.state").and_then(|fact| match &fact.value {
            FactValue::Text(state) => Some(state.as_str()),
            _ => None,
        });
        match service {
            Some("stopped") => failures.push(
                "the background service is not running: pull requests and agent processes are not being refreshed"
                    .into(),
            ),
            Some("never_started") => failures.push(
                "the background service has never run: pull requests and agent processes are not being refreshed"
                    .into(),
            ),
            Some("running") if self.warns_about_refresh => {
                let now = (self.current_time)();
                match machine("github.refreshed") {
                    None => failures.push("pull requests have never been refreshed".into()),
                    Some(refreshed)
                        if now.duration_since(refreshed.observed).unwrap_or_default()
                            > PULL_REQUESTS_REFRESHED_WITHIN =>
                    {
                        failures.push(
                            format!(
                                "pull requests were last refreshed {} ago",
                                age(now, refreshed.observed)
                            )
                            .into(),
                        )
                    }
                    Some(_) => {}
                }
            }
            _ => {}
        }
        (facts, failures)
    }
}
