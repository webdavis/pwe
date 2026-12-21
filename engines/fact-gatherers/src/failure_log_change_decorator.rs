#[cfg(test)]
mod tests;

use crate::FailureLog;
use std::error::Error;

pub struct FailureLogChangeDecorator<'a> {
    log: &'a dyn FailureLog,
}

impl<'a> FailureLogChangeDecorator<'a> {
    pub fn new(log: &'a dyn FailureLog) -> Self {
        Self { log }
    }
}

impl FailureLog for FailureLogChangeDecorator<'_> {
    fn write(&self, failures: &[Box<dyn Error>]) {
        self.log.write(failures);
    }
}
