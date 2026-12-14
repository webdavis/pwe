#[cfg(test)]
mod tests;

use crate::{CommandRunner, EnvironmentClient};

pub struct CommandEnvironmentClient<'a> {
    pub runner: &'a dyn CommandRunner,
    pub command: &'a [&'a str],
}

impl EnvironmentClient for CommandEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, String> {
        let _ = self.runner.run(self.command);
        Ok(String::new())
    }
}
