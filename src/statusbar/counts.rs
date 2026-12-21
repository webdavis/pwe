#[cfg(test)]
mod tests;

use super::badge::{Badge, badge, figure, label, secondary};
use super::colours::{FIGURE, NEEDS_YOU};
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
    Some(badge(vec![
        label("Needs-you", NEEDS_YOU),
        figure(&waits.len().to_string(), FIGURE),
        secondary(&format!("· {}", age(now, oldest))),
    ]))
}
