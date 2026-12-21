#[cfg(test)]
mod tests;

use crate::severity::{Severity, severity};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amount {
    pub used: f64,
    pub total: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub percent: f64,
    pub severity: Severity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    pub one_minute: f64,
    pub cores: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    pub memory: Option<Amount>,
    pub swap: Option<Amount>,
    pub storage: Option<Amount>,
    pub load: Option<Load>,
}

impl Amount {
    pub fn share(&self) -> Option<Share> {
        Some(share(self.used, self.total?))
    }
}

impl Load {
    pub fn share(&self) -> Share {
        share(self.one_minute, self.cores)
    }
}

fn share(part: f64, whole: f64) -> Share {
    let percent = part / whole * 100.0;
    Share {
        percent,
        severity: severity(percent),
    }
}
