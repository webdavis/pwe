#[cfg(test)]
mod tests;

use crate::printable::printable;
use agent::{Agent, State};
use std::path::Path;
use std::time::SystemTime;

const COLUMNS: usize = 6;

pub fn agent_view(agents: &[Agent], now: SystemTime, home: Option<&Path>) -> String {
    let rows: Vec<[String; COLUMNS]> = agents.iter().map(|agent| row(agent, now, home)).collect();
    table(&rows)
}

pub fn agent_history_view(story: &[Agent], now: SystemTime) -> String {
    let rows: Vec<[String; 3]> = story
        .iter()
        .map(|entry| {
            [
                state_word(&entry.state).to_string(),
                age(now, entry.since),
                printable(&state_detail(&entry.state).unwrap_or_default()),
            ]
        })
        .collect();
    table(&rows)
}

fn row(agent: &Agent, now: SystemTime, home: Option<&Path>) -> [String; COLUMNS] {
    [
        state_word(&agent.state).to_string(),
        age(now, agent.since),
        printable(&agent.harness),
        agent
            .folder
            .as_deref()
            .map(|folder| printable(&shown_folder(folder, home)))
            .unwrap_or_default(),
        printable(&agent.session),
        printable(&detail(agent)),
    ]
}

fn detail(agent: &Agent) -> String {
    let parts: Vec<String> = [
        agent.name.clone(),
        agent
            .parent
            .as_ref()
            .map(|parent| format!("started by {parent}")),
        state_detail(&agent.state),
    ]
    .into_iter()
    .flatten()
    .collect();
    parts.join(", ")
}

pub fn state_detail(state: &State) -> Option<String> {
    match state {
        State::Unknown { reason } => Some(reason.clone()),
        State::Blocked {
            reason: Some(reason),
            tool: Some(tool),
        } => Some(format!("waits for {reason} of {tool}")),
        State::Blocked {
            reason: Some(reason),
            tool: None,
        } => Some(format!("waits for {reason}")),
        State::Error { message } => message.clone(),
        _ => None,
    }
}

fn table<const N: usize>(rows: &[[String; N]]) -> String {
    let widths: Vec<usize> = (0..N)
        .map(|column| {
            rows.iter()
                .map(|row| row[column].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| {
            let line: Vec<String> = row
                .iter()
                .zip(&widths)
                .map(|(cell, width)| format!("{cell:<width$}"))
                .collect();
            format!("{}\n", line.join("  ").trim_end())
        })
        .collect()
}

fn state_word(state: &State) -> &'static str {
    match state {
        State::Idle => "idle",
        State::Done => "done",
        State::Working => "working",
        State::Blocked { .. } => "blocked",
        State::Error { .. } => "error",
        State::Ended => "ended",
        State::Unknown { .. } => "unknown",
    }
}

pub fn age(now: SystemTime, since: SystemTime) -> String {
    let seconds = now.duration_since(since).map_or(0, |age| age.as_secs());
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}

pub fn shown_folder(folder: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(inside) if inside.as_os_str().is_empty() => "~".to_string(),
        Some(inside) => format!("~/{}", inside.display()),
        None => folder.display().to_string(),
    }
}
