#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct ServiceStartEnvironmentFactMapper {
    pub pid: u64,
}

impl EnvironmentFactMapper for ServiceStartEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(FactIdentity {
            subject: Subject::Machine,
            key: "service.process".to_string(),
        })
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Machine,
                key: "service.process".to_string(),
            },
            value: FactValue::Pieces(
                [
                    ("pid".to_string(), FactValue::Number(self.pid as f64)),
                    (
                        "started".to_string(),
                        FactValue::Text(answer.trim().to_string()),
                    ),
                ]
                .into(),
            ),
            observed,
            since: None,
        }])
    }
}
