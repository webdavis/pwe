use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub fn identity(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: key.to_string(),
    }
}

pub fn fact_or_failure(
    key: &str,
    pieces: Option<Vec<(&str, f64)>>,
    observed: SystemTime,
    source: &str,
) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
    match pieces {
        Some(pieces) => Ok(vec![EnvironmentFact {
            identity: identity(key),
            value: FactValue::Pieces(
                pieces
                    .into_iter()
                    .map(|(name, number)| (name.to_string(), FactValue::Number(number)))
                    .collect(),
            ),
            observed,
            since: None,
        }]),
        None => Err(InspectionFailure {
            identity: Some(identity(key)),
            kind: FailureKind::Unreadable,
            message: format!("{source}: unreadable answer"),
        }),
    }
}
