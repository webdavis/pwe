#[cfg(test)]
mod tests;

use crate::sessions;
use agent::needs_process_check;
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};

type ProcessToCheck = (FactIdentity, u64, String);

pub fn processes_to_check(
    facts: &[EnvironmentFact],
) -> (Vec<ProcessToCheck>, Vec<InspectionFailure>) {
    let (mut checked, mut unreadable) = (vec![], vec![]);
    for session in sessions(facts).into_iter().filter(needs_process_check) {
        let Some(reported) = facts.iter().find(|fact| {
            fact.identity.key == "session.process"
                && matches!(
                    &fact.identity.subject,
                    Subject::Session { harness, session: id }
                        if *harness == session.harness && *id == session.session
                )
        }) else {
            continue;
        };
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
                message: format!(
                    "{} session {}: unreadable value",
                    session.harness, session.session
                ),
            }),
        }
    }
    (checked, unreadable)
}

fn pid_and_start(value: &FactValue) -> Option<(u64, String)> {
    let FactValue::Pieces(pieces) = value else {
        return None;
    };
    match (pieces.get("pid"), pieces.get("started")) {
        (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) => {
            Some((*pid as u64, started.clone()))
        }
        _ => None,
    }
}
