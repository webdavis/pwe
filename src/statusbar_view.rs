#[cfg(test)]
mod tests;

use crate::statusbar::badge::Badge;
use crate::statusbar::counts::{done, needs_you};
use crate::statusbar::layout::{Shown, row};
use crate::statusbar::machine::{cpu, disk, ram, swap};
use crate::statusbar::provider::{CLAUDE, CODEX, provider_badge};
use agent::Agent;
use environment::EnvironmentFact;
use std::time::SystemTime;

pub fn statusbar_view(
    facts: &[EnvironmentFact],
    agents: &[Agent],
    now: SystemTime,
    width: usize,
) -> String {
    let left = [
        (provider_badge(facts, &CLAUDE, now), 7),
        (provider_badge(facts, &CODEX, now), 6),
        (needs_you(agents, now), 8),
        (done(agents), 5),
    ];
    let right = [
        (ram(facts), 3),
        (swap(facts), 1),
        (disk(facts), 4),
        (cpu(facts), 2),
    ];
    row(shown(left), shown(right), width)
}

fn shown<const N: usize>(badges: [(Option<Badge>, u8); N]) -> Vec<Shown> {
    badges
        .into_iter()
        .filter_map(|(badge, value)| {
            Some(Shown {
                badge: badge?,
                value,
            })
        })
        .collect()
}
