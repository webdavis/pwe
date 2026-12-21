#[cfg(test)]
mod tests;

use super::badge::{Badge, Field, badge, figure, label, meter_line, muted, secondary};
use super::colours::{self, Colour, FIGURE};
use super::states::{is_stale, usage_mark};
use crate::agent_view::age;
use environment::{EnvironmentFact, FactValue, Subject, from_milliseconds};
use std::time::SystemTime;

const WINDOWS: [&str; 2] = ["5h", "7d"];
const RESET: &str = "";
const BETWEEN_WINDOWS: Field = Vec::new();

pub struct Provider {
    id: &'static str,
    name: &'static str,
    colour: Colour,
}

pub const CLAUDE: Provider = Provider {
    id: "anthropic",
    name: "Claude",
    colour: colours::CLAUDE,
};

pub fn provider_badge(
    facts: &[EnvironmentFact],
    provider: &Provider,
    now: SystemTime,
) -> Option<Badge> {
    let reported = |fact: &&EnvironmentFact| {
        fact.identity.key.starts_with("quota.")
            && matches!(
                &fact.identity.subject,
                Subject::Account { provider: id, .. } if id == provider.id
            )
    };
    let account = &facts
        .iter()
        .filter(reported)
        .max_by_key(|fact| fact.observed)?
        .identity
        .subject;
    let mut fields = vec![label(provider.name, provider.colour)];
    for window in WINDOWS {
        let key = format!("quota.{window}");
        let Some(quota) = facts
            .iter()
            .find(|fact| &fact.identity.subject == account && fact.identity.key == key)
        else {
            continue;
        };
        let Some(used) = number(quota, "used_percent") else {
            continue;
        };
        if fields.len() > 1 {
            fields.push(BETWEEN_WINDOWS);
        }
        let resets_at =
            number(quota, "resets_at_ms").map(|resets_at| from_milliseconds(resets_at as u64));
        if is_stale(quota.observed, now) || resets_at.is_some_and(|resets_at| resets_at <= now) {
            fields.push(muted(window));
            fields.push(muted(&format!("stale {}", age(now, quota.observed))));
            continue;
        }
        fields.push(label(window, provider.colour));
        let mark = usage_mark(used);
        let stroke = mark.map_or(provider.colour, |mark| mark.colour);
        let ink = mark.map_or(FIGURE, |mark| mark.colour);
        let sign = mark.map_or("", |mark| mark.sign);
        fields.push(meter_line(used, stroke));
        fields.push(figure(&format!("{}%{sign}", used.round()), ink));
        if let Some(resets_at) = resets_at {
            fields.push(secondary(&format!("{RESET}{}", age(resets_at, now))));
        }
    }
    Some(badge(fields))
}

fn number(fact: &EnvironmentFact, piece: &str) -> Option<f64> {
    match &fact.value {
        FactValue::Pieces(pieces) => match pieces.get(piece)? {
            FactValue::Number(number) => Some(*number),
            _ => None,
        },
        _ => None,
    }
}
