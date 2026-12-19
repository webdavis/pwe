#[cfg(test)]
mod tests;

use environment::{EnvironmentInspector, InspectionFailure};

pub trait Pause {
    fn wait(&self) -> bool;
}

pub trait WatchLog {
    fn record(&self, failures: &[InspectionFailure]);
}

pub struct EnvironmentWatch<'a> {
    pub inspector: &'a dyn EnvironmentInspector,
    pub pause: &'a dyn Pause,
    pub log: &'a dyn WatchLog,
}

impl EnvironmentWatch<'_> {
    pub fn run(&self) {
        let mut last = vec![];
        loop {
            let failures = self.inspector.inspect().failures;
            if failures != last {
                self.log.record(&failures);
                last = failures;
            }
            if !self.pause.wait() {
                return;
            }
        }
    }
}
