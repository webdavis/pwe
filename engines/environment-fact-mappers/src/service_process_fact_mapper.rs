#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct ServiceProcessEnvironmentFactMapper {
    pub pid: u64,
    pub started: String,
}

impl EnvironmentFactMapper for ServiceProcessEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        _answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Machine,
                key: "service.state".to_string(),
            },
            value: FactValue::Text("running".to_string()),
            observed,
            since: None,
        }])
    }
}
