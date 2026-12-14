#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::printable::printable;
use environment::{EnvironmentInspector, encode};

const USAGE: &str = "  pwe env list --output json\n                       Print the facts of this environment as JSON\n";

const EXAMPLES: &str = "  pwe env list --output json\n";

pub struct EnvCommand<'a> {
    pub inspector: &'a dyn EnvironmentInspector,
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
                let key = failure
                    .identity
                    .as_ref()
                    .map(|identity| identity.key.as_str())
                    .unwrap_or_default();
                format!("pwe: {}: {}\n", printable(key), printable(&failure.message))
            })
            .collect();
        Some(Answer {
            output: format!("{}\n", encode(&inspection)),
            exit_code: if error.is_empty() { 0 } else { 1 },
            error,
        })
    }
}
