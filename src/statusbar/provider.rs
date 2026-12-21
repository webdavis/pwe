#[cfg(test)]
mod tests;

use super::badge::{Badge, Field, badge, label, muted, secondary, usage};
use super::colours::{self, Colour};
use crate::age::{age, lasted};
use environment::EnvironmentFact;
use std::time::SystemTime;
use usage::{Freshness, current, reading};
use usage_fact_mappers::accounts;

const WINDOWS: [&str; 2] = ["5h", "7d"];
const RESET: &str = "";
const BETWEEN_WINDOWS: Field = Vec::new();

pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub colour: Colour,
}

pub const CLAUDE: Provider = Provider {
    id: "anthropic",
    name: "Claude",
    colour: colours::CLAUDE,
};

pub const CODEX: Provider = Provider {
    id: "openai-codex",
    name: "Codex",
    colour: colours::CODEX,
};

pub fn provider_badge(
    facts: &[EnvironmentFact],
    provider: &Provider,
    now: SystemTime,
) -> Option<Badge> {
    let account = current(accounts(facts, provider.id))?;
    let mut fields = vec![label(provider.name, provider.colour)];
    for name in WINDOWS {
        let Some(window) = account.windows.iter().find(|window| window.name == name) else {
            continue;
        };
        if fields.len() > 1 {
            fields.push(BETWEEN_WINDOWS);
        }
        let reading = reading(window, now);
        if let Freshness::Stale { age } = reading.freshness {
            fields.push(muted(name));
            fields.push(muted(&format!("stale {}", lasted(age))));
            continue;
        }
        fields.push(label(name, provider.colour));
        fields.extend(usage(
            window.used_percent,
            reading.severity,
            provider.colour,
        ));
        if let Some(resets_at) = window.resets_at {
            fields.push(secondary(&format!("{RESET}{}", age(resets_at, now))));
        }
    }
    Some(badge(fields))
}
