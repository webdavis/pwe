#[cfg(test)]
mod tests;

use crate::severity::{Severity, severity};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amount {
    pub used: f64,
    pub total: f64,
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

impl Amount {
    pub fn share(&self) -> Share {
        share(self.used, self.total)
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
