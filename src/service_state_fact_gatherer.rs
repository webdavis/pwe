#[cfg(test)]
mod tests;

use background_service::{Record, UnreadableRecord, service};
use background_service_fact_mappers::{
    process_to_check, record, running, service_fact, unreadable_record,
};
use environment::{EnvironmentFact, EnvironmentMemory};
use environment_fact_mappers::process_state_fact_mapper::ProcessStateEnvironmentFactMapper;
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceStateFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentMemory,
    pub processes: &'a ProcessStateEnvironmentFactMapper,
    pub check: &'a dyn FactGatherer,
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
                self.processes.check(vec![process]);
                let (checked, failures) = self.check.gather();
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
