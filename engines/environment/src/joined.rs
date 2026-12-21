#[cfg(test)]
mod tests;

use crate::EnvironmentFact;

pub fn joined(saved: Vec<EnvironmentFact>, _fresh: &[EnvironmentFact]) -> Vec<EnvironmentFact> {
    saved
}
