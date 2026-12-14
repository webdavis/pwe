use crate::printable::printable;
use environment::InspectionFailure;

pub fn failure_line(failure: &InspectionFailure) -> String {
    let message = printable(&failure.message);
    match &failure.identity {
        Some(identity) => format!("pwe: {}: {message}\n", printable(&identity.key)),
        None => format!("pwe: {message}\n"),
    }
}
