#[cfg(test)]
mod tests;

use background_service::{Record, UnreadableRecord, service};
use background_service_fact_mappers::{
    process_to_check, record, running, service_fact, unreadable_record,
};
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentMemory, ExternalEnvironmentInspector, FactIdentity,
};
use environment_fact_mappers::process_state_fact_mapper::ProcessStateEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceStateFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentMemory,
    pub runner: &'a dyn CommandRunner,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for ServiceStateFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let kept = match self.saved.recall(&record()) {
            Ok(kept) => kept,
            Err(failure) => return (vec![], vec![Box::new(failure)]),
        };
        let record = match kept.as_ref().map(process_to_check) {
            None => Record::Missing,
            Some(None) => Record::Unreadable,
            Some(Some(process)) => {
                let (checked, failures) = self.check(process);
                if !failures.is_empty() {
                    return (vec![], failures);
                }
                Record::Kept {
                    running: running(&checked),
                }
            }
        };
        match service(record) {
            Ok(service) => (vec![service_fact(service, (self.current_time)())], vec![]),
            Err(UnreadableRecord) => (vec![], vec![Box::new(unreadable_record())]),
        }
    }
}

impl ServiceStateFactGatherer<'_> {
    fn check(
        &self,
        process: (FactIdentity, u64, String),
    ) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (client, mapper) = ProcessStateEnvironmentFactMapper::with_client(self.runner);
        mapper.check(vec![process]);
        let inspector = ExternalEnvironmentInspector {
            client: &client,
            mapper: &mapper,
            current_time: self.current_time,
        };
        EnvironmentInspectorFactGathererAdapter {
            inspector: &inspector,
        }
        .gather()
    }
}
