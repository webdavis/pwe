#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::statusbar_detail_view::statusbar_detail_view;
use crate::statusbar_view::statusbar_view;
use agent::Agent;
use fact_gatherers::FactGatherer;
use std::path::Path;
use std::time::SystemTime;

const USAGE: &str = "  pwe statusbar [--detail] [--width <columns>]
                       Print one row of usage, waiting agents and this machine for a status bar,
                       with --detail followed by the detail behind it
";

const EXAMPLES: &str = "  pwe statusbar --width 120
  pwe statusbar --detail --width 120
";

const GRID: usize = 196;

pub struct StatusbarCommand<'a> {
    pub list: &'a dyn FactGatherer,
    pub agents: &'a dyn Fn() -> (Vec<Agent>, Vec<String>),
    pub current_time: &'a dyn Fn() -> SystemTime,
    pub home: Option<&'a Path>,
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
        let (detail, width) = match words {
            [] => (false, GRID),
            ["--width", columns] => (false, columns.parse().ok()?),
            ["--detail"] => (true, GRID),
            ["--detail", "--width", columns] => (true, columns.parse().ok()?),
            _ => return None,
        };
        let (facts, _) = self.list.gather();
        let (agents, _) = (self.agents)();
        let now = (self.current_time)();
        let shown = match detail {
            true => statusbar_detail_view(&facts, &agents, now, width, self.home),
            false => statusbar_view(&facts, &agents, now, width),
        };
        Some(Answer::success(format!("{shown}\n")))
    }
}
