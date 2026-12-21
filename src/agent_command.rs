#[cfg(test)]
mod tests;

use crate::agent_json::{agent_history_json, agent_json};
use crate::agent_view::{agent_history_view, agent_view};
use crate::command::{Answer, Command};
use crate::printable::printable;
use agent::Agent;
use std::path::Path;
use std::time::SystemTime;

const USAGE: &str = "  pwe agent list       List the coding agents running on this machine
  pwe agent list --output json
                       Print the coding agents as JSON
  pwe agent history <session>
                       Tell how one agent's state changed, oldest first
  pwe agent history <session> --output json
                       Print how one agent's state changed as JSON
";

const EXAMPLES: &str = "  pwe agent list\n  pwe agent list --output json\n  pwe agent history 01a2\n  pwe agent history 01a2 --output json\n";

type Told = (Vec<Agent>, Vec<String>);

pub struct AgentCommand<'a> {
    pub list: &'a dyn Fn() -> Told,
    pub history: &'a dyn Fn(&str, SystemTime, SystemTime) -> Told,
    pub current_time: &'a dyn Fn() -> SystemTime,
    pub home: Option<&'a Path>,
}

impl Command for AgentCommand<'_> {
    fn noun(&self) -> &'static str {
        "agent"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        match words {
            ["list"] => {
                let (agents, failures) = (self.list)();
                let output = agent_view(&agents, (self.current_time)(), self.home);
                Some(answer(output, &failures))
            }
            ["list", "--output", "json"] => {
                let (agents, failures) = (self.list)();
                let output = format!("{}\n", agent_json(&agents, &failures));
                Some(answer(output, &failures))
            }
            ["history", session, format @ ..] => {
                let json = match format {
                    [] => false,
                    ["--output", "json"] => true,
                    _ => return None,
                };
                let now = (self.current_time)();
                let (story, mut failures) = (self.history)(session, SystemTime::UNIX_EPOCH, now);
                if story.is_empty() {
                    failures.push(format!("no reports from session {session}"));
                }
                let output = if json {
                    format!("{}\n", agent_history_json(session, &story, &failures))
                } else {
                    agent_history_view(&story, now)
                };
                Some(answer(output, &failures))
            }
            _ => None,
        }
    }
}

fn answer(output: String, failures: &[String]) -> Answer {
    let error: String = failures
        .iter()
        .map(|failure| format!("pwe: {}\n", printable(failure)))
        .collect();
    Answer {
        output,
        exit_code: if error.is_empty() { 0 } else { 1 },
        error,
    }
}
