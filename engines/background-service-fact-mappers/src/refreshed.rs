#[cfg(test)]
mod tests;

use environment::{EnvironmentFact, Subject};
use std::time::SystemTime;

pub fn refreshed(facts: &[EnvironmentFact]) -> Option<SystemTime> {
    facts
        .iter()
        .find(|fact| {
            fact.identity.subject == Subject::Machine && fact.identity.key == "github.refreshed"
        })
        .map(|fact| fact.observed)
}
