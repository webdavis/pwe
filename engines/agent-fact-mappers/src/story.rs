#[cfg(test)]
mod tests;

use crate::sessions::session;
use agent::{Agent, decide};
use environment::{EnvironmentFact, Subject};

pub fn story(facts: &[EnvironmentFact], harness_session: &str) -> Vec<Agent> {
    let facts: Vec<&EnvironmentFact> = facts
        .iter()
        .filter(|fact| {
            matches!(
                &fact.identity.subject,
                Subject::Session { session, .. } if session == harness_session
            )
        })
        .collect();
    session(&facts).map(decide).into_iter().collect()
}
