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
        match self.inspector.inspect() {
            Ok(facts) => (facts, vec![]),
            Err(failure) => (vec![], vec![Box::new(failure)]),
        }
    }
}
