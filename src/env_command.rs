#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::failure_line::failure_line;
use crate::history_flags::history_flags;
use environment::EnvironmentHistory;
use environment_json::{encode, encode_history};
use fact_gatherers::FactGatherer;
use std::time::SystemTime;

const USAGE: &str = "  pwe env list --output json
                       Print the facts of this environment as JSON
  pwe env list --fetch-remote --output json
                       Ask GitHub for pull requests now, save them and print the facts as JSON, -r for short
  pwe env history [--since <time>] [--until <time>] --output json
                       Print the values each fact held between two times as JSON
";

const EXAMPLES: &str =
    "  pwe env list --output json\n  pwe env list --fetch-remote --output json\n";

pub struct EnvCommand<'a> {
    pub list: &'a dyn FactGatherer,
    pub list_fetching_remote: &'a dyn FactGatherer,
    pub history: &'a dyn EnvironmentHistory,
    pub current_time: &'a dyn Fn() -> SystemTime,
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
        let list = match words {
            ["list", "--output", "json"] => self.list,
            ["list", "--fetch-remote" | "-r", "--output", "json"]
            | ["list", "--output", "json", "--fetch-remote" | "-r"] => self.list_fetching_remote,
            ["history", range @ ..] => return self.history(range),
            ["list"] | ["list", "--fetch-remote" | "-r"] => {
                return Some(no_plain_listing("list"));
            }
            _ => return None,
        };
        let (facts, failures) = list.gather();
        let error: String = failures
            .iter()
            .map(|failure| failure_line(failure.as_ref()))
            .collect();
        Some(Answer {
            output: format!("{}\n", encode(&facts, &failures)),
            exit_code: if error.is_empty() { 0 } else { 1 },
            error,
        })
    }
}

impl EnvCommand<'_> {
    fn history(&self, flags: &[&str]) -> Option<Answer> {
        let read = match history_flags("env history", flags, (self.current_time)())? {
            Ok(read) => read,
            Err(usage) => return Some(usage),
        };
        if !read.json {
            return Some(no_plain_listing("history"));
        }
        Some(match self.history.inspect_between(read.since, read.until) {
            Ok(history) => Answer::success(format!("{}\n", encode_history(&history))),
            Err(failure) => Answer::runtime_failure(failure_line(&failure)),
        })
    }
}

fn no_plain_listing(verb: &str) -> Answer {
    Answer::usage_failure(format!(
        "pwe: env {verb} has no plain listing yet\nRun: pwe env {verb} --output json\n"
    ))
}
