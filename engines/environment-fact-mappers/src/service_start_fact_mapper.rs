#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct ServiceStartEnvironmentFactMapper {
    pub pid: u64,
}

impl ServiceStartEnvironmentFactMapper {
    pub fn command(pid: &str) -> [&str; 8] {
        [
            "/usr/bin/env",
            "LC_ALL=C",
            "TZ=UTC",
            "/bin/ps",
            "-o",
            "lstart=",
            "-p",
            pid,
        ]
    }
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
        let started = answer.trim();
        if started.is_empty() {
            return Err(InspectionFailure {
                identity: self.sole_identity(),
                kind: FailureKind::Unreadable,
                message: format!("ps: no start time for process {}", self.pid),
            });
        }
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Machine,
                key: "service.process".to_string(),
            },
            value: FactValue::Pieces(
                [
                    ("pid".to_string(), FactValue::Number(self.pid as f64)),
                    ("started".to_string(), FactValue::Text(started.to_string())),
                ]
                .into(),
            ),
            observed,
            since: None,
        }])
    }
}
