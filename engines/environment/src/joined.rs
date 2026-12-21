#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, FactValue};
use std::time::SystemTime;

pub(crate) enum Freshness {
    NothingNew,
    Continued,
    Began,
}

pub(crate) fn freshness(
    saved: Option<(&FactValue, SystemTime)>,
    fresh: &EnvironmentFact,
) -> Freshness {
    match saved {
        Some((_, observed)) if fresh.observed < observed => Freshness::NothingNew,
        Some((value, observed)) if *value == fresh.value && fresh.observed == observed => {
            Freshness::NothingNew
        }
        Some((value, _)) if *value == fresh.value => Freshness::Continued,
        _ => Freshness::Began,
    }
}

pub fn joined(mut saved: Vec<EnvironmentFact>, fresh: &[EnvironmentFact]) -> Vec<EnvironmentFact> {
    for fact in fresh {
        let held = saved.iter().position(|held| held.identity == fact.identity);
        let against = held.map(|held| (&saved[held].value, saved[held].observed));
        match (held, freshness(against, fact)) {
            (_, Freshness::NothingNew) => {}
            (Some(held), Freshness::Continued) => saved[held].observed = fact.observed,
            (Some(held), Freshness::Began) => saved[held] = began(fact),
            (None, _) => saved.push(began(fact)),
        }
    }
    saved
}

fn began(fact: &EnvironmentFact) -> EnvironmentFact {
    EnvironmentFact {
        since: Some(fact.observed),
        ..fact.clone()
    }
}
