#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, InspectionFailure};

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
        loop {
            self.inspector.inspect();
            if !self.pause.wait() {
                return;
            }
        }
    }
}
