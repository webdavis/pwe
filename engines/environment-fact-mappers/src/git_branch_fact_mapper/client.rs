use environment::{CommandRunner, EnvironmentClient, FailureKind, SourceFailure};
use std::io;
use std::path::Path;

const COMMAND: &[&str] = &["git", "branch", "--show-current"];

pub struct GitBranchClient<'a> {
    pub runner: &'a dyn CommandRunner,
    pub folder: Result<&'a Path, &'a io::Error>,
}

impl EnvironmentClient for GitBranchClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        match self.folder {
            Ok(_) => self.runner.run(COMMAND),
            Err(why) => Err(SourceFailure {
                kind: FailureKind::Unavailable,
                message: format!("cannot tell the current folder: {why}"),
            }),
        }
    }
}
