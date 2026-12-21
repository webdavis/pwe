#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, joined};
use std::error::Error;

pub struct FactGathererJoinComposite<'a> {
    pub saved: &'a dyn FactGatherer,
    pub fresh: &'a dyn FactGatherer,
}

impl FactGatherer for FactGathererJoinComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (saved, _) = self.saved.gather();
        let (fresh, _) = self.fresh.gather();
        (joined(saved, &fresh), vec![])
    }
}
