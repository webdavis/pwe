#[cfg(test)]
mod tests;

use crate::EnvironmentFact;

pub fn joined(mut saved: Vec<EnvironmentFact>, fresh: &[EnvironmentFact]) -> Vec<EnvironmentFact> {
    for fact in fresh {
        if let Some(held) = saved.iter_mut().find(|held| held.identity == fact.identity) {
            if fact.observed <= held.observed {
                continue;
            }
            if held.value == fact.value {
                held.observed = fact.observed;
            } else {
                *held = EnvironmentFact {
                    since: Some(fact.observed),
                    ..fact.clone()
                };
            }
        }
    }
    saved
}
