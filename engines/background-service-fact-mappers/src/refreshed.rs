#[cfg(test)]
mod tests;

use environment::{EnvironmentFact, FactIdentity, Subject};
use std::time::SystemTime;

pub fn refresh_record() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "github.refreshed".to_string(),
    }
}

pub fn refreshed(facts: &[EnvironmentFact]) -> Option<SystemTime> {
    let record = refresh_record();
    facts
        .iter()
        .find(|fact| fact.identity == record)
        .map(|fact| fact.observed)
}
