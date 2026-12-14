use environment::Pause;
use std::time::Duration;

pub struct IntervalPause {
    pub interval: Duration,
}

impl Pause for IntervalPause {
    fn wait(&self) -> bool {
        std::thread::sleep(self.interval);
        true
    }
}
