#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Severity {
    Normal,
    Warning,
}

const WARNING_AT: f64 = 80.0;

pub(crate) fn severity(percent: f64) -> Severity {
    match percent {
        WARNING_AT.. => Severity::Warning,
        _ => Severity::Normal,
    }
}
