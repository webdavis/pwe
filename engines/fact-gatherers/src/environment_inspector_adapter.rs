#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, EnvironmentInspector};
use std::error::Error;

pub struct EnvironmentInspectorFactGathererAdapter<I: EnvironmentInspector> {
    pub inspector: I,
}

impl<I: EnvironmentInspector> FactGatherer for EnvironmentInspectorFactGathererAdapter<I> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        match self.inspector.inspect() {
            Ok(facts) => (facts, vec![]),
            Err(failure) => (vec![], vec![Box::new(failure)]),
        }
    }
}
