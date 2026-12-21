#[cfg(test)]
mod tests;

use crate::age::age;
use crate::printable::printable;
use crate::shown_folder::shown_folder;
use crate::state_detail::state_detail;
use crate::statusbar::badge::foreground;
use crate::statusbar::colours::{Colour, DONE, FIGURE, NEEDS_YOU, RAM, SECONDARY, UNAVAILABLE};
use crate::statusbar::fit::{cells, fit};
use crate::statusbar::machine::{amount, machine};
use crate::statusbar::pieces::number;
use crate::statusbar::provider::{CLAUDE, CODEX, Provider, account};
use crate::statusbar::states::{is_stale, usage_mark, wait_mark};
use crate::statusbar_view::statusbar_view;
use agent::{Agent, State};
use environment::{EnvironmentFact, Subject, from_milliseconds};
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
    lines.extend(waiting(agents, now, width, home));
    lines.extend(done(agents, now, width, home));
    lines.extend(providers(facts, now, width));
    lines.extend(this_machine(facts, width));
    lines.join("\n")
}

fn waiting(agents: &[Agent], now: SystemTime, width: usize, home: Option<&Path>) -> Vec<String> {
    let mut waiting: Vec<&Agent> = agents
        .iter()
        .filter(|agent| matches!(agent.state, State::Blocked { .. }))
        .collect();
    waiting.sort_by_key(|agent| agent.since);
    section(
        paint("Needs you", NEEDS_YOU),
        waiting.into_iter().map(|agent| {
            let what = state_detail(&agent.state).unwrap_or_else(|| "waits for you".to_string());
            let waited = now.duration_since(agent.since).unwrap_or_default();
            item(
                width,
                &age(now, agent.since),
                wait_mark(waited).map_or(FIGURE, |mark| mark.colour),
                &folder(agent, home),
                &printable(&what),
            )
        }),
    )
}

fn done(agents: &[Agent], now: SystemTime, width: usize, home: Option<&Path>) -> Vec<String> {
    let mut done: Vec<&Agent> = agents
        .iter()
        .filter(|agent| agent.state == State::Done)
        .collect();
    done.sort_by_key(|agent| std::cmp::Reverse(agent.since));
    section(
        paint("Done", DONE),
        done.into_iter().map(|agent| {
            item(
                width,
                &age(now, agent.since),
                FIGURE,
                &folder(agent, home),
                "finished",
            )
        }),
    )
}

fn providers(facts: &[EnvironmentFact], now: SystemTime, width: usize) -> Vec<String> {
    [CLAUDE, CODEX]
        .iter()
        .flat_map(|provider| provider_lines(facts, provider, now, width))
        .collect()
}

fn provider_lines(
    facts: &[EnvironmentFact],
    provider: &Provider,
    now: SystemTime,
    width: usize,
) -> Vec<String> {
    let Some(subject @ Subject::Account { account: name, .. }) = account(facts, provider) else {
        return Vec::new();
    };
    let mut windows: Vec<(&EnvironmentFact, f64)> = facts
        .iter()
        .filter(|fact| &fact.identity.subject == subject && fact.identity.key.starts_with("quota."))
        .filter_map(|fact| Some((fact, number(fact, "used_percent")?)))
        .collect();
    windows.sort_by(|(one, _), (other, _)| one.identity.key.cmp(&other.identity.key));
    let room = width.saturating_sub(cells(provider.name) + 2);
    let [name] = fit([&printable(name)], room);
    section(
        format!(
            "{}  {}",
            paint(provider.name, provider.colour),
            paint(&name, SECONDARY)
        ),
        windows
            .into_iter()
            .map(|(quota, used)| window(quota, used, now, width)),
    )
}

fn window(quota: &EnvironmentFact, used: f64, now: SystemTime, width: usize) -> String {
    let name = printable(&quota.identity.key["quota.".len()..].replace('.', " "));
    let resets_at =
        number(quota, "resets_at_ms").map(|resets_at| from_milliseconds(resets_at as u64));
    let percent = format!("{}%", used.round());
    if is_stale(quota.observed, now) || resets_at.is_some_and(|resets_at| resets_at <= now) {
        let read = format!("stale, last read {} ago", age(now, quota.observed));
        return item(width, &percent, UNAVAILABLE, &name, &read);
    }
    percent_item(
        width,
        used,
        &name,
        &resets_at
            .map(|resets_at| format!("resets in {}", age(resets_at, now)))
            .unwrap_or_default(),
    )
}

fn this_machine(facts: &[EnvironmentFact], width: usize) -> Vec<String> {
    let share = |name: &str, key: &str| {
        let fact = machine(facts, key)?;
        let used = number(fact, "used_bytes")?;
        let total = number(fact, "total_bytes")?;
        let words = format!("{} of {} used", amount(used), amount(total));
        Some(percent_item(width, used / total * 100.0, name, &words))
    };
    let load = || {
        let load = machine(facts, "machine.load")?;
        let one_minute = number(load, "one_minute")?;
        let cores = number(load, "cores")?;
        let words = format!("{one_minute} on {cores} cores");
        Some(percent_item(
            width,
            one_minute / cores * 100.0,
            "load",
            &words,
        ))
    };
    section(
        paint("Machine", RAM),
        [
            share("memory", "machine.memory"),
            share("swap", "machine.swap"),
            share("disk", "machine.storage"),
            load(),
        ]
        .into_iter()
        .flatten(),
    )
}

fn percent_item(width: usize, percent: f64, name: &str, words: &str) -> String {
    item(
        width,
        &format!("{}%", percent.round()),
        usage_mark(percent).map_or(FIGURE, |mark| mark.colour),
        name,
        words,
    )
}

fn folder(agent: &Agent, home: Option<&Path>) -> String {
    agent
        .folder
        .as_deref()
        .map(|folder| printable(&shown_folder(folder, home)))
        .unwrap_or_else(|| printable(&agent.session))
}

fn item(width: usize, figure: &str, colour: Colour, name: &str, words: &str) -> String {
    let figure = format!("{figure:>3}");
    let gap = match words.is_empty() {
        true => 0,
        false => 2,
    };
    let room = width.saturating_sub(2 + cells(&figure) + 2 + gap);
    let [name, words] = fit([name, words], room);
    let mut line = format!("  {}  {}", paint(&figure, colour), paint(&name, FIGURE));
    if !words.is_empty() {
        line = format!("{line}  {}", paint(&words, SECONDARY));
    }
    line
}

fn section(heading: String, items: impl Iterator<Item = String>) -> Vec<String> {
    let items: Vec<String> = items.collect();
    if items.is_empty() {
        return items;
    }
    let mut lines = vec![heading];
    lines.extend(items);
    lines
}

fn paint(text: &str, colour: Colour) -> String {
    format!("{}{text}{RESET}", foreground(colour))
}
