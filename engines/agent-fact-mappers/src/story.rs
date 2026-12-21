#[cfg(test)]
mod tests;

use crate::sessions::{session, since};
use agent::{Agent, decide};
use environment::{EnvironmentFact, Subject};
use std::collections::HashMap;

pub fn story(facts: &[EnvironmentFact], harness_session: &str) -> Vec<Agent> {
    let mut facts: Vec<&EnvironmentFact> = facts
        .iter()
        .filter(|fact| {
            matches!(
                &fact.identity.subject,
                Subject::Session { session, .. } if session == harness_session
            )
        })
        .collect();
    facts.sort_by_key(|fact| since(fact));
    let mut standing = HashMap::new();
    let mut story = vec![];
    for moment in facts.chunk_by(|one, other| since(one) == since(other)) {
        standing.extend(moment.iter().map(|fact| (&fact.identity, *fact)));
        let facts: Vec<&EnvironmentFact> = standing.values().copied().collect();
        if let Some(session) = session(&facts) {
            let mut agent = decide(session);
            if story
                .last()
                .is_none_or(|told: &Agent| told.state != agent.state)
            {
                agent.since = since(moment[0]);
                story.push(agent);
            }
        }
    }
    story
}
