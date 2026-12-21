#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FactIdentity, FactValue};
use std::collections::BTreeMap;
use std::error::Error;
use std::time::SystemTime;

pub struct FactGathererStatusDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub status: FactIdentity,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for FactGathererStatusDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, failures) = self.gatherer.gather();
        facts.push(EnvironmentFact {
            identity: self.status.clone(),
            value: FactValue::Pieces(BTreeMap::from([(
                "state".to_string(),
                FactValue::Text("readable".to_string()),
            )])),
            observed: (self.current_time)(),
            since: None,
        });
        (facts, failures)
    }
}
