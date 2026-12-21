use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, Inspection, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub fn identity(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: key.to_string(),
    }
}

pub fn inspection(
    key: &str,
    pieces: Option<Vec<(&str, f64)>>,
    observed: SystemTime,
    source: &str,
) -> Inspection {
    match pieces {
        Some(pieces) => Inspection {
            facts: vec![EnvironmentFact {
                identity: identity(key),
                value: FactValue::Pieces(
                    pieces
                        .into_iter()
                        .map(|(name, number)| (name.to_string(), FactValue::Number(number)))
                        .collect(),
                ),
                observed,
                since: None,
            }],
            failures: vec![],
        },
        None => Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: Some(identity(key)),
                kind: FailureKind::Unreadable,
                message: format!("{source}: unreadable answer"),
            }],
        },
    }
}
