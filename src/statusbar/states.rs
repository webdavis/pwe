use std::time::{Duration, SystemTime};

const STALE_AFTER: Duration = Duration::from_secs(15 * 60);

pub fn is_stale(observed: SystemTime, now: SystemTime) -> bool {
    now.duration_since(observed)
        .is_ok_and(|age| age > STALE_AFTER)
}
