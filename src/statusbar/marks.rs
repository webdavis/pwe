use super::colours::{CRITICAL, Colour, WARNING};
use usage::Severity;

#[derive(Clone, Copy)]
pub struct Mark {
    pub colour: Colour,
    pub sign: &'static str,
}

pub fn usage_mark(severity: Severity) -> Option<Mark> {
    match severity {
        Severity::Critical => Some(Mark {
            colour: CRITICAL,
            sign: "!!",
        }),
        Severity::Warning => Some(Mark {
            colour: WARNING,
            sign: "!",
        }),
        Severity::Normal => None,
    }
}

pub fn wait_mark(overdue: bool) -> Option<Mark> {
    overdue.then_some(Mark {
        colour: WARNING,
        sign: "!",
    })
}
