#[cfg(test)]
mod tests;

use crate::EnvironmentFact;

#[derive(Clone, Debug, PartialEq)]
pub struct SaveFailure {
    pub message: String,
}

pub trait EnvironmentRecord {
    fn save(&self, facts: &[EnvironmentFact]) -> Result<(), SaveFailure>;
}

impl std::fmt::Display for SaveFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "not saved: {}", self.message)
    }
}

impl std::error::Error for SaveFailure {}
