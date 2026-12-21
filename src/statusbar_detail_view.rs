#[cfg(test)]
mod tests;

use crate::age::{age, lasted};
use crate::printable::printable;
use crate::shown_folder::shown_folder;
use crate::state_detail::state_detail;
use crate::statusbar::badge::foreground;
use crate::statusbar::colours::{Colour, DONE, FIGURE, NEEDS_YOU, RAM, SECONDARY, UNAVAILABLE};
use crate::statusbar::fit::{cells, fit};
use crate::statusbar::machine::amount;
use crate::statusbar::marks::{usage_mark, wait_mark};
use crate::statusbar::provider::{CLAUDE, CODEX, Provider};
use crate::statusbar_view::statusbar_view;
use agent::{Agent, State};
use environment::EnvironmentFact;
use std::path::Path;
use std::time::SystemTime;
use usage::{Amount, Freshness, Severity, Window, current, overdue, reading};
use usage_fact_mappers::{accounts, machine};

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
            item(
                width,
                &age(now, agent.since),
                wait_mark(overdue(agent.since, now)).map_or(FIGURE, |mark| mark.colour),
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
    let Some(account) = current(accounts(facts, provider.id)) else {
        return Vec::new();
    };
    let mut windows = account.windows;
    windows.sort_by(|one, other| one.name.cmp(&other.name));
    let room = width.saturating_sub(cells(provider.name) + 2);
    let [name] = fit([&printable(&account.name)], room);
    section(
        format!(
            "{}  {}",
            paint(provider.name, provider.colour),
            paint(&name, SECONDARY)
        ),
        windows.iter().map(|quota| window(quota, now, width)),
    )
}

fn window(quota: &Window, now: SystemTime, width: usize) -> String {
    let name = printable(&quota.name.replace('.', " "));
    let percent = format!("{}%", quota.used_percent.round());
    let reading = reading(quota, now);
    if let Freshness::Stale { age } = reading.freshness {
        let read = format!("stale, last read {} ago", lasted(age));
        return item(width, &percent, UNAVAILABLE, &name, &read);
    }
    percent_item(
        width,
        quota.used_percent,
        reading.severity,
        &name,
        &quota
            .resets_at
            .map(|resets_at| format!("resets in {}", age(resets_at, now)))
            .unwrap_or_default(),
    )
}

fn this_machine(facts: &[EnvironmentFact], width: usize) -> Vec<String> {
    let machine = machine(facts);
    let used = |name: &str, bytes: Option<Amount>| {
        let bytes = bytes?;
        let total = bytes.total?;
        let share = bytes.share()?;
        let words = format!("{} of {} used", amount(bytes.used), amount(total));
        Some(percent_item(
            width,
            share.percent,
            share.severity,
            name,
            &words,
        ))
    };
    let load = machine.load.map(|load| {
        let share = load.share();
        let words = format!("{} on {} cores", load.one_minute, load.cores);
        percent_item(width, share.percent, share.severity, "load", &words)
    });
    section(
        paint("Machine", RAM),
        [
            used("memory", machine.memory),
            used("swap", machine.swap),
            used("disk", machine.storage),
            load,
        ]
        .into_iter()
        .flatten(),
    )
}

fn percent_item(width: usize, percent: f64, severity: Severity, name: &str, words: &str) -> String {
    item(
        width,
        &format!("{}%", percent.round()),
        usage_mark(severity).map_or(FIGURE, |mark| mark.colour),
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
