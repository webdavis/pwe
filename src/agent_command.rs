#[cfg(test)]
mod tests;

use crate::agent_json::agent_json;
use crate::agent_view::agent_view;
use crate::command::{Answer, Command};
use crate::printable::printable;
use agent::Agent;
use std::path::Path;
use std::time::SystemTime;

const USAGE: &str = "  pwe agent list       List the coding agents running on this machine
  pwe agent list --output json
                       Print the coding agents as JSON
";

const EXAMPLES: &str = "  pwe agent list\n  pwe agent list --output json\n";

pub struct AgentCommand<'a> {
    pub list: &'a dyn Fn() -> (Vec<Agent>, Vec<String>),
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
