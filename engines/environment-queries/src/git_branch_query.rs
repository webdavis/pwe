#[cfg(test)]
mod tests;

use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentQuery, FactIdentity,
    FactValue, Inspection, Subject,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub struct GitBranchEnvironmentQuery {
    pub subject: Subject,
}

impl GitBranchEnvironmentQuery {
    pub fn with_client(
        runner: &dyn CommandRunner,
        subject: Subject,
    ) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self { subject },
        )
    }
}

impl EnvironmentQuery for GitBranchEnvironmentQuery {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(FactIdentity {
            subject: self.subject.clone(),
            key: "git.branch".to_string(),
        })
    }

    fn map(&self, answer: &str, observed: SystemTime) -> Inspection {
        let branch = answer.trim();
        Inspection {
            facts: self
                .sole_identity()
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
