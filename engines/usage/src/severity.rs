#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Severity {
    Normal,
    Warning,
    Critical,
}

const WARNING_AT: f64 = 80.0;
const CRITICAL_AT: f64 = 95.0;

pub(crate) fn severity(percent: f64) -> Severity {
    match percent {
        CRITICAL_AT.. => Severity::Critical,
        WARNING_AT.. => Severity::Warning,
        _ => Severity::Normal,
    }
}
