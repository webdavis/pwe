#[cfg(test)]
mod tests;

use crate::EnvironmentFact;
use std::time::SystemTime;

pub const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub fn map(answer: &str, observed: SystemTime) -> Result<Vec<EnvironmentFact>, String> {
    Ok(vec![EnvironmentFact {
        key: "git.branch".to_string(),
        value: answer.trim().to_string(),
        observed,
    }])
}
