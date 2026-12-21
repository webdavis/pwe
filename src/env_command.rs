#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::failure_line::failure_line;
use crate::printable::printable;
use crate::time_argument::time_argument;
use environment::EnvironmentHistory;
use environment_json::{encode, encode_history};
use fact_gatherers::FactGatherer;
use std::time::SystemTime;

const USAGE: &str = "  pwe env list --output json
                       Print the facts of this environment as JSON
  pwe env history [--since <time>] [--until <time>] --output json
                       Print the values each fact held between two times as JSON
";

const EXAMPLES: &str = "  pwe env list --output json\n";

pub struct EnvCommand<'a> {
    pub gatherer: &'a dyn FactGatherer,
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
        match words {
            ["list", "--output", "json"] => {}
            ["history", range @ ..] => return self.history(range),
            ["list"] => return Some(no_plain_listing("list")),
            _ => return None,
        }
        let (facts, failures) = self.gatherer.gather();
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
    fn history(&self, range: &[&str]) -> Option<Answer> {
        let now = (self.current_time)();
        let (mut since, mut until, mut json) = (SystemTime::UNIX_EPOCH, now, false);
        for flag in range.chunks(2) {
            let (edge, time) = match flag {
                ["--since", time] => (&mut since, time),
                ["--until", time] => (&mut until, time),
                ["--output", "json"] => {
                    json = true;
                    continue;
                }
                _ => return None,
            };
            match time_argument(time, now) {
                Some(read) => *edge = read,
                None => return Some(not_a_time(time)),
            }
        }
        if !json {
            return Some(no_plain_listing("history"));
        }
        if since > until {
            return Some(Answer::usage_failure(
                "pwe: env history --since is later than --until\n".to_string(),
            ));
        }
        Some(match self.history.inspect_between(since, until) {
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

fn not_a_time(text: &str) -> Answer {
    Answer::usage_failure(format!(
        concat!(
            "pwe: env history cannot read \"{}\" as a time\n",
            "Write an exact time like 2026-12-19T14:00:00Z, ",
            "or how long ago like 30s, 10m, 3h, 2d or 1w\n"
        ),
        printable(text)
    ))
}
