#[cfg(test)]
mod tests;

use fact_gatherers::FactGatherer;

pub trait Trigger {
    fn fired(&self) -> bool;
}

pub struct EnvironmentMonitor<'a> {
    pub gatherer: &'a dyn FactGatherer,
    pub trigger: &'a dyn Trigger,
}

impl EnvironmentMonitor<'_> {
    pub fn run(&self) {
        loop {
            self.gatherer.gather();
            if !self.trigger.fired() {
                return;
            }
        }
    }
}
