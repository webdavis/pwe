#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, EnvironmentRecord};
use std::error::Error;

pub struct FactGathererRecordDecorator<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub record: &'a dyn EnvironmentRecord,
}

impl FactGatherer for FactGathererRecordDecorator<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (facts, failures) = self.gatherer.gather();
        let _ = self.record.save(&facts);
        (facts, failures)
    }
}
