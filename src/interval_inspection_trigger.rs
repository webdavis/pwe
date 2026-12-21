use service::InspectionTrigger;
use std::time::Duration;

pub struct IntervalInspectionTrigger {
    pub interval: Duration,
}

impl InspectionTrigger for IntervalInspectionTrigger {
    fn wait(&self) -> bool {
        std::thread::sleep(self.interval);
        true
    }
}
