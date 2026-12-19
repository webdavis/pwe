use service::InspectionTrigger;
use std::time::Duration;

pub struct IntervalInspectionTrigger {
    pub interval: Duration,
}

impl IntervalInspectionTrigger {
    pub const EVERY_SECOND: Self = Self {
        interval: Duration::from_secs(1),
    };

    pub const EVERY_FIFTEEN_SECONDS: Self = Self {
        interval: Duration::from_secs(15),
    };
}

impl InspectionTrigger for IntervalInspectionTrigger {
    fn wait(&self) -> bool {
        std::thread::sleep(self.interval);
        true
    }
}
