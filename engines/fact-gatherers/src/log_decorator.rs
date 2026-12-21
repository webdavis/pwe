#[cfg(test)]
mod tests;

use crate::{FactGatherer, FailureLog};
use environment::EnvironmentFact;
use std::error::Error;

pub struct FactGathererLogDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub log: &'a dyn FailureLog,
}

impl FactGatherer for FactGathererLogDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, failures) = self.gatherer.gather();
        self.log.write(&failures);
        (facts, failures)
    }
}
