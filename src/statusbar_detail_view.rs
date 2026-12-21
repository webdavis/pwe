#[cfg(test)]
mod tests;

use crate::agent_view::{age, shown_folder, state_detail};
use crate::printable::printable;
use crate::statusbar::badge::foreground;
use crate::statusbar::colours::{Colour, DONE, FIGURE, NEEDS_YOU, SECONDARY};
use crate::statusbar_view::statusbar_view;
use agent::{Agent, State};
use environment::EnvironmentFact;
use std::path::Path;
use std::time::SystemTime;

const RESET: &str = "\u{1b}[0m";

pub fn statusbar_detail_view(
    facts: &[EnvironmentFact],
    agents: &[Agent],
    now: SystemTime,
    width: usize,
    home: Option<&Path>,
) -> String {
    let mut lines = vec![statusbar_view(facts, agents, now, width)];
    lines.extend(waiting(agents, now, home));
    lines.extend(done(agents, now, home));
    lines.join("\n")
}

fn waiting(agents: &[Agent], now: SystemTime, home: Option<&Path>) -> Vec<String> {
    let mut waiting: Vec<&Agent> = agents
        .iter()
        .filter(|agent| matches!(agent.state, State::Blocked { .. }))
        .collect();
    waiting.sort_by_key(|agent| agent.since);
    section(
        "Needs you",
        NEEDS_YOU,
        waiting.into_iter().map(|agent| {
            let what = state_detail(&agent.state).unwrap_or_else(|| "waits for you".to_string());
            item(
                &age(now, agent.since),
                &folder(agent, home),
                &printable(&what),
            )
        }),
    )
}

fn done(agents: &[Agent], now: SystemTime, home: Option<&Path>) -> Vec<String> {
    let mut done: Vec<&Agent> = agents
        .iter()
        .filter(|agent| agent.state == State::Done)
        .collect();
    done.sort_by_key(|agent| std::cmp::Reverse(agent.since));
    section(
        "Done",
        DONE,
        done.into_iter()
            .map(|agent| item(&age(now, agent.since), &folder(agent, home), "finished")),
    )
}

fn folder(agent: &Agent, home: Option<&Path>) -> String {
    agent
        .folder
        .as_deref()
        .map(|folder| printable(&shown_folder(folder, home)))
        .unwrap_or_else(|| printable(&agent.session))
}

fn item(figure: &str, name: &str, words: &str) -> String {
    format!(
        "  {}  {}  {}",
        paint(&format!("{figure:>3}"), FIGURE),
        paint(name, FIGURE),
        paint(words, SECONDARY)
    )
}

fn section(heading: &str, colour: Colour, items: impl Iterator<Item = String>) -> Vec<String> {
    let items: Vec<String> = items.collect();
    if items.is_empty() {
        return items;
    }
    let mut lines = vec![paint(heading, colour)];
    lines.extend(items);
    lines
}

fn paint(text: &str, colour: Colour) -> String {
    format!("{}{text}{RESET}", foreground(colour))
}
