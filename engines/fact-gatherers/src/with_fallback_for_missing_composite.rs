#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FactIdentity};
use std::error::Error;

pub struct FactGathererWithFallbackForMissingComposite<'a> {
    pub primary: &'a dyn FactGatherer,
    pub fallback: &'a dyn FactGatherer,
    pub wanted: &'a dyn Fn(&FactIdentity) -> bool,
}

impl FactGatherer for FactGathererWithFallbackForMissingComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, mut failures) = self.primary.gather();
        if !facts.iter().any(|fact| (self.wanted)(&fact.identity)) {
            let (more, more_failures) = self.fallback.gather();
            facts.extend(more);
            failures.extend(more_failures);
        }
        (facts, failures)
    }
}
