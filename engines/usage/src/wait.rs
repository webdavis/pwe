#[cfg(test)]
mod tests;

use std::time::{Duration, SystemTime};

const OVERDUE_AFTER: Duration = Duration::from_secs(30 * 60);

pub fn overdue(since: SystemTime, now: SystemTime) -> bool {
    now.duration_since(since)
        .is_ok_and(|waited| waited > OVERDUE_AFTER)
}
