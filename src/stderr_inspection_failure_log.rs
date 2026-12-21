use crate::failure_line::failure_line;
use service::InspectionFailureLog;
use std::error::Error;

pub struct StderrInspectionFailureLog;

impl InspectionFailureLog for StderrInspectionFailureLog {
    fn record(&self, failures: &[Box<dyn Error>]) {
        if failures.is_empty() {
            eprintln!("pwe: recording again without failures");
        }
        for failure in failures {
            eprint!("{}", failure_line(failure.as_ref()));
        }
    }
}
