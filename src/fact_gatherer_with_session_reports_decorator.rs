#[cfg(test)]
mod tests;

use environment::{EnvironmentFact, EnvironmentHistory, FactIdentity};
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct FactGathererWithSessionReportsDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub history: &'a dyn EnvironmentHistory,
    pub reports: &'a dyn Fn(&FactIdentity) -> bool,
}

impl FactGatherer for FactGathererWithSessionReportsDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, mut failures) = self.gatherer.gather();
        let reported: Vec<FactIdentity> = facts
            .iter()
            .filter(|fact| (self.reports)(&fact.identity))
            .map(|fact| fact.identity.clone())
            .collect();
        for identity in reported {
            match self.history.inspect_history(&identity) {
                Ok(history) => facts.extend(history),
                Err(failure) => failures.push(Box::new(failure)),
            }
        }
        (facts, failures)
    }
}
