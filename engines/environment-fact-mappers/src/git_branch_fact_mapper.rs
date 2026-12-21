mod client;
#[cfg(test)]
mod tests;

pub use client::GitBranchClient;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue,
    InspectionFailure, Subject,
};
use std::io;
use std::path::Path;
use std::time::SystemTime;

pub struct GitBranchEnvironmentFactMapper {
    pub subject: Option<Subject>,
}

impl GitBranchEnvironmentFactMapper {
    pub fn with_client<'a>(
        runner: &'a dyn CommandRunner,
        folder: Result<&'a Path, &'a io::Error>,
    ) -> (GitBranchClient<'a>, Self) {
        let subject = folder.ok().map(|folder| Subject::Folder {
            path: folder.to_string_lossy().into_owned(),
        });
        (GitBranchClient { runner, folder }, Self { subject })
    }
}

impl EnvironmentFactMapper for GitBranchEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        self.subject.clone().map(|subject| FactIdentity {
            subject,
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
