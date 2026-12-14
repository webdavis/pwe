use environment::Pause;
use std::time::Duration;

pub struct IntervalPause {
    pub interval: Duration,
}

impl IntervalPause {
    pub const EVERY_SECOND: Self = Self {
        interval: Duration::from_secs(1),
    };

    pub const EVERY_MINUTE: Self = Self {
        interval: Duration::from_secs(60),
    };
}

impl Pause for IntervalPause {
    fn wait(&self) -> bool {
        std::thread::sleep(self.interval);
        true
    }
}
