#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FactIdentity, FactValue};
use std::error::Error;
use std::time::SystemTime;

pub struct FactGathererRefreshedDecorator<'a, G: FactGatherer> {
    pub gatherer: G,
    pub refreshed: FactIdentity,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl<G: FactGatherer> FactGatherer for FactGathererRefreshedDecorator<'_, G> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, failures) = self.gatherer.gather();
        if failures.is_empty() {
            facts.push(EnvironmentFact {
                identity: self.refreshed.clone(),
                value: FactValue::Text("ok".to_string()),
                observed: (self.current_time)(),
                since: None,
            });
        }
        (facts, failures)
    }
}
