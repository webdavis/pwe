#[cfg(test)]
mod tests;

use agent_fact_mappers::processes_to_check;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentInspector, ExternalEnvironmentInspector,
};
use environment_fact_mappers::process_state_fact_mapper::ProcessStateEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::error::Error;
use std::time::SystemTime;

pub struct SessionProcessFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentInspector,
    pub runner: &'a dyn CommandRunner,
    pub current_time: &'a dyn Fn() -> SystemTime,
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
        let (client, mapper) = ProcessStateEnvironmentFactMapper::with_client(self.runner);
        mapper.check(reported);
        let inspector = ExternalEnvironmentInspector {
            client: &client,
            mapper: &mapper,
            current_time: self.current_time,
        };
        let (facts, checked) = EnvironmentInspectorFactGathererAdapter {
            inspector: &inspector,
        }
        .gather();
        failures.extend(checked);
        (facts, failures)
    }
}
