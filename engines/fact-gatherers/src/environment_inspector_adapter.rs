#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, EnvironmentInspector};
use std::error::Error;

pub struct EnvironmentInspectorFactGathererAdapter<'a> {
    pub inspector: &'a dyn EnvironmentInspector,
}

impl FactGatherer for EnvironmentInspectorFactGathererAdapter<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let inspection = self.inspector.inspect();
        let failures = inspection
            .failures
            .into_iter()
            .map(|failure| Box::new(failure) as Box<dyn Error>)
            .collect();
        (inspection.facts, failures)
    }
}
