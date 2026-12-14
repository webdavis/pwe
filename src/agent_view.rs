#[cfg(test)]
mod tests;

use crate::command::Answer;
use crate::printable::printable;
use agent::{Agent, Listing, State};
use std::path::Path;
use std::time::SystemTime;

const COLUMNS: usize = 6;

pub fn agent_view(listing: &Listing, home: Option<&Path>) -> Answer {
    let rows: Vec<[String; COLUMNS]> = listing
        .agents
        .iter()
        .map(|agent| row(agent, listing.now, home))
        .collect();
    let error: String = listing
        .failures
        .iter()
        .map(|failure| format!("pwe: {}\n", printable(failure)))
        .collect();
    Answer {
        output: table(&rows),
        exit_code: if error.is_empty() { 0 } else { 1 },
        error,
    }
}

fn row(agent: &Agent, now: SystemTime, home: Option<&Path>) -> [String; COLUMNS] {
    [
        state_word(agent.state.as_ref()).to_string(),
        age(now, agent.since),
        printable(&agent.harness),
        agent
            .folder
            .as_deref()
            .map(|folder| printable(&shown_folder(folder, home)))
            .unwrap_or_default(),
        printable(&agent.session),
        printable(&detail(agent, now)),
    ]
}

fn detail(agent: &Agent, now: SystemTime) -> String {
    let parts: Vec<String> = [
        agent.name.clone(),
        agent
            .parent
            .as_ref()
            .map(|parent| format!("started by {parent}")),
        state_detail(agent, now),
    ]
    .into_iter()
    .flatten()
    .collect();
    parts.join(", ")
}

fn state_detail(agent: &Agent, now: SystemTime) -> Option<String> {
    match &agent.state {
        None => Some(format!("last heard {} ago", age(now, agent.since))),
        Some(State::Blocked {
            reason: Some(reason),
            tool: Some(tool),
        }) => Some(format!("waits for {reason} of {tool}")),
        Some(State::Blocked {
            reason: Some(reason),
            tool: None,
        }) => Some(format!("waits for {reason}")),
        Some(State::Error { message }) => message.clone(),
        Some(_) => None,
    }
}

fn table(rows: &[[String; COLUMNS]]) -> String {
    let widths: Vec<usize> = (0..COLUMNS)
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

fn state_word(state: Option<&State>) -> &'static str {
    match state {
        Some(State::Idle) => "idle",
        Some(State::Done) => "done",
        Some(State::Working) => "working",
        Some(State::Blocked { .. }) => "blocked",
        Some(State::Error { .. }) => "error",
        None => "unknown",
    }
}

fn age(now: SystemTime, since: SystemTime) -> String {
    let seconds = now.duration_since(since).map_or(0, |age| age.as_secs());
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}

fn shown_folder(folder: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(inside) if inside.as_os_str().is_empty() => "~".to_string(),
        Some(inside) => format!("~/{}", inside.display()),
        None => folder.display().to_string(),
    }
}
