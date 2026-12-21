#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::EnvironmentFact;
use std::error::Error;

pub struct FactGathererComposite<'a> {
    pub gatherers: &'a [&'a dyn FactGatherer],
}

impl FactGatherer for FactGathererComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut all_facts, mut all_failures) = (vec![], vec![]);
        for gatherer in self.gatherers {
            let (facts, failures) = gatherer.gather();
            all_facts.extend(facts);
            all_failures.extend(failures);
        }
        (all_facts, all_failures)
    }
}
