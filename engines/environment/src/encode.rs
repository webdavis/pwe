#[cfg(test)]
mod tests;

use crate::Inspection;

pub fn encode(_inspection: &Inspection) -> String {
    r#"{"version":1,"facts":[],"failures":[]}"#.to_string()
}
