#[cfg(test)]
mod tests;

use crate::Subject;
use std::time::{Duration, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactCachePolicy {
    pub max_age: Duration,
}

impl FactCachePolicy {
    pub const ONE_DAY: Self = Self {
        max_age: Duration::from_secs(24 * 60 * 60),
    };

    pub const FIVE_MINUTES: Self = Self {
        max_age: Duration::from_secs(5 * 60),
    };

    pub fn allows(subject: &Subject, observed: SystemTime, now: SystemTime) -> bool {
        match subject {
            Subject::PullRequest { .. } => Self::FIVE_MINUTES.allows_age(observed, now),
            Subject::Session { .. } => true,
            _ => Self::ONE_DAY.allows_age(observed, now),
        }
    }

    pub fn allows_age(&self, observed: SystemTime, now: SystemTime) -> bool {
        now.duration_since(observed).unwrap_or_default() <= self.max_age
    }
}
