use crate::printable::printable;
use std::error::Error;

pub fn failure_line(failure: &dyn Error) -> String {
    format!("pwe: {}\n", printable(&failure.to_string()))
}
