#[cfg(test)]
mod tests;

use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub name: String,
    pub used_percent: f64,
    pub read: SystemTime,
    pub resets_at: Option<SystemTime>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Severity {
    Normal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Freshness {
    Fresh,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub severity: Severity,
    pub freshness: Freshness,
}

pub fn reading(_window: &Window, _now: SystemTime) -> Reading {
    Reading {
        severity: Severity::Normal,
        freshness: Freshness::Fresh,
    }
}
