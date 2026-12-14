#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::SystemTime;

pub const KEY: &str = "git.branch";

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
            key: KEY.to_string(),
        },
        value: FactValue::Text(branch.to_string()),
        observed,
    }])
}
