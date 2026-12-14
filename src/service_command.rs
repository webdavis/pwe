#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use environment::EnvironmentWatch;

const USAGE: &str = "  pwe service run      Record what your agents report, until stopped\n";

const EXAMPLES: &str = "  pwe service run\n";

pub struct ServiceCommand<'a> {
    pub watch: &'a EnvironmentWatch<'a>,
}

impl Command for ServiceCommand<'_> {
    fn noun(&self) -> &'static str {
        "service"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        if words != ["run"] {
            return None;
        }
        self.watch.run();
        Some(Answer::success(String::new()))
    }
}
