use crate::failure_line::failure_line;
use environment::InspectionFailure;
use service::InspectionFailureLog;

pub struct StderrInspectionFailureLog;

impl InspectionFailureLog for StderrInspectionFailureLog {
    fn record(&self, failures: &[InspectionFailure]) {
        if failures.is_empty() {
            eprintln!("pwe: recording again without failures");
        }
        for failure in failures {
            eprint!("{}", failure_line(failure));
        }
    }
}
