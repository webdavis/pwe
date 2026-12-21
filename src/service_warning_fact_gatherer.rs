#[cfg(test)]
mod tests;

use environment::{EnvironmentFact, FactValue, Subject};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceWarningFactGatherer<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for ServiceWarningFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, mut failures) = self.gatherer.gather();
        let service = facts.iter().find_map(|fact| match &fact.value {
            FactValue::Text(state)
                if fact.identity.subject == Subject::Machine
                    && fact.identity.key == "service.state" =>
            {
                Some(state.as_str())
            }
            _ => None,
        });
        if service == Some("stopped") {
            failures.push(
                "the background service is not running: pull requests and agent processes are not being refreshed"
                    .into(),
            );
        }
        (facts, failures)
    }
}
