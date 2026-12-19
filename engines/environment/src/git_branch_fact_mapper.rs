#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, FactIdentity, Subject};
use std::time::SystemTime;

pub const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub fn map(
    answer: &str,
    subject: &Subject,
    observed: SystemTime,
) -> Result<Vec<EnvironmentFact>, String> {
    let branch = answer.trim();
    if branch.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key: "git.branch".to_string(),
        },
        value: branch.to_string(),
        observed,
    }])
}
