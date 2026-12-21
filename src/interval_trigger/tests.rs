use super::IntervalTrigger;
use service::Trigger;
use std::time::{Duration, Instant};

#[test]
fn fires_once_its_interval_has_passed() {
    let interval = Duration::from_millis(20);
    let started = Instant::now();

    let fired = IntervalTrigger { interval }.fired();

    assert!(fired);
    assert!(started.elapsed() >= interval, "{:?}", started.elapsed());
}
