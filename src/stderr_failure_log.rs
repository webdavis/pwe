#[cfg(test)]
mod tests;

use crate::failure_line::failure_line;
use fact_gatherers::FailureLog;
use std::error::Error;

pub struct StderrFailureLog;

impl FailureLog for StderrFailureLog {
    fn write(&self, failures: &[Box<dyn Error>]) {
        if failures.is_empty() {
            eprintln!("pwe: recording again without failures");
        }
        for failure in failures {
            eprint!("{}", failure_line(failure.as_ref()));
        }
    }
}
