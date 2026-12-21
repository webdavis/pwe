#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::statusbar_view::statusbar_view;
use agent::Agent;
use fact_gatherers::FactGatherer;
use std::time::SystemTime;

const USAGE: &str = "  pwe statusbar [--detail] [--width <columns>]
                       Print one row of usage, waiting agents and this machine for a status bar,
                       with --detail followed by the detail behind it
";

const EXAMPLES: &str = "  pwe statusbar --width 120\n";

const GRID: usize = 196;

pub struct StatusbarCommand<'a> {
    pub list: &'a dyn FactGatherer,
    pub agents: &'a dyn Fn() -> (Vec<Agent>, Vec<String>),
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl Command for StatusbarCommand<'_> {
    fn noun(&self) -> &'static str {
        "statusbar"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        let width = match words {
            [] | ["--detail"] => GRID,
            ["--width", columns] => columns.parse().ok()?,
            _ => return None,
        };
        let (facts, _) = self.list.gather();
        let (agents, _) = (self.agents)();
        let row = statusbar_view(&facts, &agents, (self.current_time)(), width);
        Some(Answer::success(format!("{row}\n")))
    }
}
