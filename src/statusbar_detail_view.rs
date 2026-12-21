#[cfg(test)]
mod tests;

use crate::agent_view::{age, shown_folder, state_detail};
use crate::printable::printable;
use crate::statusbar::badge::foreground;
use crate::statusbar::colours::{Colour, DONE, FIGURE, NEEDS_YOU, SECONDARY, UNAVAILABLE};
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
    lines.extend(waiting(agents, now, home));
    lines.extend(done(agents, now, home));
    lines.extend(providers(facts, now));
    lines.join("\n")
}

fn waiting(agents: &[Agent], now: SystemTime, home: Option<&Path>) -> Vec<String> {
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
                &age(now, agent.since),
                wait_mark(waited).map_or(FIGURE, |mark| mark.colour),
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
        paint("Done", DONE),
        done.into_iter().map(|agent| {
            item(
                &age(now, agent.since),
                FIGURE,
                &folder(agent, home),
                "finished",
            )
        }),
    )
}

fn providers(facts: &[EnvironmentFact], now: SystemTime) -> Vec<String> {
    [CLAUDE, CODEX]
        .iter()
        .flat_map(|provider| provider_lines(facts, provider, now))
        .collect()
}

fn provider_lines(facts: &[EnvironmentFact], provider: &Provider, now: SystemTime) -> Vec<String> {
    let Some(subject @ Subject::Account { account: name, .. }) = account(facts, provider) else {
        return Vec::new();
    };
    let mut windows: Vec<(&EnvironmentFact, f64)> = facts
        .iter()
        .filter(|fact| &fact.identity.subject == subject && fact.identity.key.starts_with("quota."))
        .filter_map(|fact| Some((fact, number(fact, "used_percent")?)))
        .collect();
    windows.sort_by(|(one, _), (other, _)| one.identity.key.cmp(&other.identity.key));
    section(
        format!(
            "{}  {}",
            paint(provider.name, provider.colour),
            paint(&printable(name), SECONDARY)
        ),
        windows
            .into_iter()
            .map(|(quota, used)| window(quota, used, now)),
    )
}

fn window(quota: &EnvironmentFact, used: f64, now: SystemTime) -> String {
    let name = printable(&quota.identity.key["quota.".len()..].replace('.', " "));
    let resets_at =
        number(quota, "resets_at_ms").map(|resets_at| from_milliseconds(resets_at as u64));
    let percent = format!("{}%", used.round());
    if is_stale(quota.observed, now) || resets_at.is_some_and(|resets_at| resets_at <= now) {
        let read = format!("stale, last read {} ago", age(now, quota.observed));
        return item(&percent, UNAVAILABLE, &name, &read);
    }
    item(
        &percent,
        usage_mark(used).map_or(FIGURE, |mark| mark.colour),
        &name,
        &resets_at
            .map(|resets_at| format!("resets in {}", age(resets_at, now)))
            .unwrap_or_default(),
    )
}

fn folder(agent: &Agent, home: Option<&Path>) -> String {
    agent
        .folder
        .as_deref()
        .map(|folder| printable(&shown_folder(folder, home)))
        .unwrap_or_else(|| printable(&agent.session))
}

fn item(figure: &str, colour: Colour, name: &str, words: &str) -> String {
    let mut line = format!(
        "  {}  {}",
        paint(&format!("{figure:>3}"), colour),
        paint(name, FIGURE)
    );
    if !words.is_empty() {
        line = format!("{line}  {}", paint(words, SECONDARY));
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
