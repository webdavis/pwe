#[cfg(test)]
mod tests;

use environment::{EnvironmentInspector, InspectionFailure};

pub trait InspectionTrigger {
    fn wait(&self) -> bool;
}

pub trait InspectionFailureLog {
    fn record(&self, failures: &[InspectionFailure]);
}

pub struct EnvironmentMonitor<'a> {
    pub inspector: &'a dyn EnvironmentInspector,
    pub trigger: &'a dyn InspectionTrigger,
    pub log: &'a dyn InspectionFailureLog,
}

impl EnvironmentMonitor<'_> {
    pub fn run(&self) {
        let mut last = vec![];
        loop {
            let failures = self.inspector.inspect().failures;
            if failures != last {
                self.log.record(&failures);
                last = failures;
            }
            if !self.trigger.wait() {
                return;
            }
        }
    }
}
