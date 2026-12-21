#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::EnvironmentFact;
use std::error::Error;

pub struct FactGathererWithFallbackComposite<'a> {
    pub primary: &'a dyn FactGatherer,
    pub fallback: &'a dyn FactGatherer,
}

impl FactGatherer for FactGathererWithFallbackComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut facts, mut failures) = self.primary.gather();
        if !failures.is_empty() {
            let (remembered, more) = self.fallback.gather();
            facts.extend(remembered);
            failures.extend(more);
        }
        (facts, failures)
    }
}
