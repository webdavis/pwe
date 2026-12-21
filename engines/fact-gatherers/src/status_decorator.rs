#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FactIdentity, FactValue};
use std::collections::BTreeMap;
use std::error::Error;
use std::time::SystemTime;

pub struct FactGathererStatusDecorator<'a, G: FactGatherer> {
    pub gatherer: G,
    pub status: FactIdentity,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl<G: FactGatherer> FactGatherer for FactGathererStatusDecorator<'_, G> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, failures) = self.gatherer.gather();
        let text = |text: &str| FactValue::Text(text.to_string());
        let mut status = BTreeMap::from([("state".to_string(), text("readable"))]);
        if !failures.is_empty() {
            let reasons: Vec<String> = failures.iter().map(|failure| failure.to_string()).collect();
            status.insert("state".to_string(), text("unreadable"));
            status.insert("reason".to_string(), text(&reasons.join("; ")));
        }
        facts.push(EnvironmentFact {
            identity: self.status.clone(),
            value: FactValue::Pieces(status),
            observed: (self.current_time)(),
            since: None,
        });
        (facts, failures)
    }
}
