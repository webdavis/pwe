#[cfg(test)]
mod tests;

use super::badge::{Badge, badge, figure, label, secondary};
use super::colours::{FIGURE, NEEDS_YOU, SECONDARY};
use super::states::wait_mark;
use crate::agent_view::age;
use agent::{Agent, State};
use std::time::SystemTime;

pub fn needs_you(agents: &[Agent], now: SystemTime) -> Option<Badge> {
    let waits: Vec<SystemTime> = agents
        .iter()
        .filter(|agent| matches!(agent.state, State::Blocked { .. }))
        .map(|agent| agent.since)
        .collect();
    let oldest = *waits.iter().min()?;
    let mark = wait_mark(now.duration_since(oldest).unwrap_or_default());
    let mut waited = secondary("· ");
    waited.extend(label(
        &format!("{}{}", age(now, oldest), mark.map_or("", |mark| mark.sign)),
        mark.map_or(SECONDARY, |mark| mark.colour),
    ));
    Some(badge(vec![
        label("Needs-you", NEEDS_YOU),
        figure(&waits.len().to_string(), FIGURE),
        waited,
    ]))
}
