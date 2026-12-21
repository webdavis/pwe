#[cfg(test)]
mod tests;

use environment::{
    CommandRunner, EnvironmentFact, EnvironmentMemory, FactIdentity, FactValue, Subject,
};
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::SystemTime;

pub struct ServiceStateFactGatherer<'a> {
    pub saved: &'a dyn EnvironmentMemory,
    pub runner: &'a dyn CommandRunner,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl FactGatherer for ServiceStateFactGatherer<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            vec![EnvironmentFact {
                identity: FactIdentity {
                    subject: Subject::Machine,
                    key: "service.state".to_string(),
                },
                value: FactValue::Text("never_started".to_string()),
                observed: (self.current_time)(),
                since: None,
            }],
            vec![],
        )
    }
}
