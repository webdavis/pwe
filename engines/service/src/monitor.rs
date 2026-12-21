#[cfg(test)]
mod tests;

use fact_gatherers::FactGatherer;
use std::error::Error;

pub trait InspectionTrigger {
    fn wait(&self) -> bool;
}

pub trait InspectionFailureLog {
    fn record(&self, failures: &[Box<dyn Error>]);
}

pub struct EnvironmentMonitor<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub trigger: &'a dyn InspectionTrigger,
    pub log: &'a dyn InspectionFailureLog,
}

impl EnvironmentMonitor<'_> {
    pub fn run(&self) {
        let mut last: Vec<String> = vec![];
        loop {
            let (_, failures) = self.gatherer.gather();
            let messages: Vec<String> =
                failures.iter().map(|failure| failure.to_string()).collect();
            if messages != last {
                self.log.record(&failures);
                last = messages;
            }
            if !self.trigger.wait() {
                return;
            }
        }
    }
}
