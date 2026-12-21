use std::error::Error;

pub trait FailureLog {
    fn write(&self, failures: &[Box<dyn Error>]);
}
