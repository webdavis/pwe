#[cfg(test)]
mod tests;

use crate::sessions;
use agent::needs_process_check;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};

pub fn processes_to_check(facts: &[EnvironmentFact]) -> Vec<(FactIdentity, u64, String)> {
    sessions(facts)
        .into_iter()
        .filter(needs_process_check)
        .filter_map(|session| {
            let subject = Subject::Session {
                harness: session.harness,
                session: session.session,
            };
            let reported = facts.iter().find(|fact| {
                fact.identity.subject == subject && fact.identity.key == "session.process"
            })?;
            let FactValue::Pieces(pieces) = &reported.value else {
                return None;
            };
            let (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) =
                (pieces.get("pid"), pieces.get("started"))
            else {
                return None;
            };
            Some((
                FactIdentity {
                    subject,
                    key: "session.process_state".to_string(),
                },
                *pid as u64,
                started.clone(),
            ))
        })
        .collect()
}
