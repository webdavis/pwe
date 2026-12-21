#[cfg(test)]
mod tests;

use crate::Subject;
use std::time::{Duration, SystemTime};

pub enum FactCachePolicy {}

impl FactCachePolicy {
    const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);

    const FIVE_MINUTES: Duration = Duration::from_secs(5 * 60);

    pub fn allows(subject: &Subject, observed: SystemTime, now: SystemTime) -> bool {
        let max_age = match subject {
            Subject::PullRequest { .. } => Self::FIVE_MINUTES,
            Subject::Session { .. } => return true,
            _ => Self::ONE_DAY,
        };
        now.duration_since(observed).unwrap_or_default() <= max_age
    }
}
