#[cfg(test)]
mod tests;

use crate::severity::{Severity, severity};
use std::time::{Duration, SystemTime};

const STALE_AFTER: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub name: String,
    pub used_percent: f64,
    pub read: SystemTime,
    pub resets_at: Option<SystemTime>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Freshness {
    Fresh,
    Stale { age: Duration },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub severity: Severity,
    pub freshness: Freshness,
}

pub fn reading(window: &Window, now: SystemTime) -> Reading {
    let age = now.duration_since(window.read).unwrap_or_default();
    Reading {
        severity: severity(window.used_percent),
        freshness: match age > STALE_AFTER
            || window.resets_at.is_some_and(|resets_at| resets_at <= now)
        {
            true => Freshness::Stale { age },
            false => Freshness::Fresh,
        },
    }
}
