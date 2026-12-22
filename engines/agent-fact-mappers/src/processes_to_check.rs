#[cfg(test)]
mod tests;

use crate::sessions::{by_session, pid_and_start, session};
use agent::needs_process_check;
use environment::{EnvironmentFact, FactIdentity, FailureKind, InspectionFailure};

type ProcessToCheck = (FactIdentity, u64, String);

pub fn processes_to_check(
    facts: &[EnvironmentFact],
) -> (Vec<ProcessToCheck>, Vec<InspectionFailure>) {
    let (mut checked, mut unreadable) = (vec![], vec![]);
    for ((harness, id), facts) in by_session(facts) {
        let Some(reported) = facts
            .iter()
            .find(|fact| fact.identity.key == "session.process")
        else {
            continue;
        };
        if !session(harness, id, &facts).is_some_and(|session| needs_process_check(&session)) {
            continue;
        }
        match pid_and_start(&reported.value) {
            Some((pid, started)) => checked.push((
                FactIdentity {
                    subject: reported.identity.subject.clone(),
                    key: "session.process_state".to_string(),
                },
                pid,
                started,
            )),
            None => unreadable.push(InspectionFailure {
                identity: Some(reported.identity.clone()),
                kind: FailureKind::Unreadable,
                message: format!("{harness} session {id}: unreadable value"),
            }),
        }
    }
    (checked, unreadable)
}
