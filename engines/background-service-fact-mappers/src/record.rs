#[cfg(test)]
mod tests;

use crate::refreshed::refresh_record;
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};

const PROCESS_STATE: &str = "service.process_state";

pub fn record() -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: "service.process".to_string(),
    }
}

pub fn reports(identity: &FactIdentity) -> bool {
    *identity == record() || *identity == refresh_record()
}

pub fn unreadable_record() -> InspectionFailure {
    InspectionFailure {
        identity: Some(record()),
        kind: FailureKind::Unreadable,
        message: "unreadable value".to_string(),
    }
}

pub fn process_to_check(kept: &EnvironmentFact) -> Option<(FactIdentity, u64, String)> {
    let FactValue::Pieces(pieces) = &kept.value else {
        return None;
    };
    let (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) =
        (pieces.get("pid"), pieces.get("started"))
    else {
        return None;
    };
    Some((
        FactIdentity {
            subject: Subject::Machine,
            key: PROCESS_STATE.to_string(),
        },
        *pid as u64,
        started.clone(),
    ))
}

pub fn running(checked: &[EnvironmentFact]) -> bool {
    checked.iter().any(|fact| {
        fact.identity.subject == Subject::Machine
            && fact.identity.key == PROCESS_STATE
            && matches!(&fact.value, FactValue::Text(state) if state == "running")
    })
}
