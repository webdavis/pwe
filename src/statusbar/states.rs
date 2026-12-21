use super::colours::{CRITICAL, Colour, WARNING};
use std::time::{Duration, SystemTime};

const STALE_AFTER: Duration = Duration::from_secs(15 * 60);
const WARNING_AT: f64 = 80.0;
const CRITICAL_AT: f64 = 95.0;
const OVERDUE_AFTER: Duration = Duration::from_secs(30 * 60);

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
    match percent {
        CRITICAL_AT.. => Some(Mark {
            colour: CRITICAL,
            sign: "!!",
        }),
        WARNING_AT.. => Some(Mark {
            colour: WARNING,
            sign: "!",
        }),
        _ => None,
    }
}

pub fn wait_mark(waited: Duration) -> Option<Mark> {
    (waited > OVERDUE_AFTER).then_some(Mark {
        colour: WARNING,
        sign: "!",
    })
}
