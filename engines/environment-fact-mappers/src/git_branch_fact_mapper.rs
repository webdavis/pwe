#[cfg(test)]
mod tests;

use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, InspectionFailure, Subject,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub struct GitBranchEnvironmentFactMapper {
    pub subject: Subject,
}

impl GitBranchEnvironmentFactMapper {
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

impl EnvironmentFactMapper for GitBranchEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(FactIdentity {
            subject: self.subject.clone(),
            key: "git.branch".to_string(),
        })
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let branch = answer.trim();
        Ok(self
            .sole_identity()
            .filter(|_| !branch.is_empty())
            .map(|identity| EnvironmentFact {
                identity,
                value: FactValue::Text(branch.to_string()),
                observed,
                since: None,
            })
            .into_iter()
            .collect())
    }
}
