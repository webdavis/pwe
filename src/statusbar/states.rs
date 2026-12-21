use super::colours::{Colour, WARNING};
use std::time::{Duration, SystemTime};

const STALE_AFTER: Duration = Duration::from_secs(15 * 60);
const WARNING_AT: f64 = 80.0;

#[derive(Clone, Copy)]
pub struct Mark {
    pub colour: Colour,
    pub sign: &'static str,
}

pub fn is_stale(observed: SystemTime, now: SystemTime) -> bool {
    now.duration_since(observed)
        .is_ok_and(|age| age > STALE_AFTER)
}

pub fn usage_mark(percent: f64) -> Option<Mark> {
    (percent >= WARNING_AT).then_some(Mark {
        colour: WARNING,
        sign: "!",
    })
}
