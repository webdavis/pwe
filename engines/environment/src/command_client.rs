#[cfg(test)]
mod tests;

use crate::{CommandRunner, EnvironmentClient, SourceFailure};

pub struct CommandEnvironmentClient<'a> {
    pub runner: &'a dyn CommandRunner,
    pub command: &'a [&'a str],
}

impl EnvironmentClient for CommandEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        self.runner.run(self.command)
    }
}
