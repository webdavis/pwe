#[cfg(test)]
mod tests;

use service::Trigger;
use std::time::Duration;

pub struct IntervalTrigger {
    pub interval: Duration,
}

impl Trigger for IntervalTrigger {
    fn fired(&self) -> bool {
        std::thread::sleep(self.interval);
        true
    }
}
