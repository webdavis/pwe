#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::printable::printable;
use environment::{EnvironmentInspector, FactHistory, encode, encode_history};
use std::time::SystemTime;

const USAGE: &str = "  pwe env list --output json
                       Print the facts of this environment as JSON
  pwe env history --output json
                       Print every value each fact has held as JSON
";

const EXAMPLES: &str = "  pwe env list --output json\n";

pub struct EnvCommand<'a> {
    pub inspector: &'a dyn EnvironmentInspector,
    pub history: &'a dyn FactHistory,
}

impl Command for EnvCommand<'_> {
    fn noun(&self) -> &'static str {
        "env"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        match words {
            ["list", "--output", "json"] => {}
            ["history", "--output", "json"] => return Some(self.history()),
            ["list"] => {
                return Some(Answer::usage_failure(
                    "pwe: env list has no plain listing yet\nRun: pwe env list --output json\n"
                        .to_string(),
                ));
            }
            _ => return None,
        }
        let inspection = self.inspector.inspect();
        let error: String = inspection
            .failures
            .iter()
            .map(|failure| {
                let message = printable(&failure.message);
                match &failure.identity {
                    Some(identity) => format!("pwe: {}: {message}\n", printable(&identity.key)),
                    None => format!("pwe: {message}\n"),
                }
            })
            .collect();
        Some(Answer {
            output: format!("{}\n", encode(&inspection)),
            exit_code: if error.is_empty() { 0 } else { 1 },
            error,
        })
    }
}

impl EnvCommand<'_> {
    fn history(&self) -> Answer {
        match self.history.retrieve(SystemTime::UNIX_EPOCH) {
            Ok(history) => Answer::success(format!("{}\n", encode_history(&history))),
            Err(error) => Answer::runtime_failure(format!("pwe: {}\n", printable(&error))),
        }
    }
}
