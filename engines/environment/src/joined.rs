#[cfg(test)]
mod tests;

use crate::EnvironmentFact;

pub fn joined(mut saved: Vec<EnvironmentFact>, fresh: &[EnvironmentFact]) -> Vec<EnvironmentFact> {
    for fact in fresh {
        match saved.iter_mut().find(|held| held.identity == fact.identity) {
            Some(held) if fact.observed <= held.observed => {}
            Some(held) if held.value == fact.value => held.observed = fact.observed,
            Some(held) => *held = began(fact),
            None => saved.push(began(fact)),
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
