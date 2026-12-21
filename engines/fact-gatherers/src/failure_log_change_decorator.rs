#[cfg(test)]
mod tests;

use crate::FailureLog;
use std::cell::RefCell;
use std::error::Error;

pub struct FailureLogChangeDecorator<'a> {
    log: &'a dyn FailureLog,
    last: RefCell<Vec<String>>,
}

impl<'a> FailureLogChangeDecorator<'a> {
    pub fn new(log: &'a dyn FailureLog) -> Self {
        Self {
            log,
            last: RefCell::new(vec![]),
        }
    }
}

impl FailureLog for FailureLogChangeDecorator<'_> {
    fn write(&self, failures: &[Box<dyn Error>]) {
        let messages: Vec<String> = failures.iter().map(|failure| failure.to_string()).collect();
        if *self.last.borrow() != messages {
            self.log.write(failures);
            self.last.replace(messages);
        }
    }
}
