#[cfg(test)]
mod tests;

use agent_fact_mappers::processes_to_check;
use environment::{EnvironmentFact, EnvironmentInspector};
use environment_fact_mappers::process_state_fact_mapper::ProcessStateEnvironmentFactMapper;
use fact_gatherers::FactGatherer;
use std::error::Error;

pub struct SessionProcessFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentInspector,
    pub processes: &'a ProcessStateEnvironmentFactMapper,
    pub check: &'a dyn FactGatherer,
}

impl FactGatherer for SessionProcessFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let saved = match self.saved.inspect() {
            Ok(saved) => saved,
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let (reported, unreadable) = processes_to_check(&saved);
        let mut failures: Vec<Box<dyn Error>> = unreadable
            .into_iter()
            .map(|failure| Box::new(failure) as Box<dyn Error>)
            .collect();
        if reported.is_empty() {
            return (vec![], failures);
        }
        self.processes.check(reported);
        let (facts, checked) = self.check.gather();
        failures.extend(checked);
        (facts, failures)
    }
}
