#[cfg(test)]
mod tests;

use fact_gatherers::FactGatherer;

pub trait InspectionTrigger {
    fn wait(&self) -> bool;
}

pub struct EnvironmentMonitor<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub trigger: &'a dyn InspectionTrigger,
}

impl EnvironmentMonitor<'_> {
    pub fn run(&self) {
        loop {
            self.gatherer.gather();
            if !self.trigger.wait() {
                return;
            }
        }
    }
}
