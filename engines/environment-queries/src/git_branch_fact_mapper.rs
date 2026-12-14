#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject,
};
use std::time::SystemTime;

pub const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub struct GitBranchEnvironmentFactMapper {
    pub subject: Subject,
}

impl EnvironmentFactMapper for GitBranchEnvironmentFactMapper {
    fn names(&self) -> Option<FactIdentity> {
        Some(FactIdentity {
            subject: self.subject.clone(),
            key: "git.branch".to_string(),
        })
    }

    fn map(&self, answer: &str, observed: SystemTime) -> Inspection {
        let branch = answer.trim();
        Inspection {
            facts: self
                .names()
                .filter(|_| !branch.is_empty())
                .map(|identity| EnvironmentFact {
                    identity,
                    value: FactValue::Text(branch.to_string()),
                    observed,
                })
                .into_iter()
                .collect(),
            failures: vec![],
        }
    }
}
