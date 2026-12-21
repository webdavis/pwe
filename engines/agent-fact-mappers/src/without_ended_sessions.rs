#[cfg(test)]
mod tests;

use crate::sessions;
use agent::{State, decide};
use environment::{EnvironmentFact, Subject};

pub fn without_ended_sessions(mut facts: Vec<EnvironmentFact>) -> Vec<EnvironmentFact> {
    let ended: Vec<Subject> = sessions(&facts)
        .into_iter()
        .map(decide)
        .filter(|agent| agent.state == State::Ended)
        .map(|agent| Subject::Session {
            harness: agent.harness,
            session: agent.session,
        })
        .collect();
    facts.retain(|fact| !ended.contains(&fact.identity.subject));
    facts
}
