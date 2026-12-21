#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct SessionProcessEnvironmentFactMapper {
    pub reported: Vec<(Subject, u64, String)>,
}

impl EnvironmentFactMapper for SessionProcessEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        _answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        Ok(self
            .reported
            .iter()
            .map(|(subject, _, _)| EnvironmentFact {
                identity: FactIdentity {
                    subject: subject.clone(),
                    key: "session.process_state".to_string(),
                },
                value: FactValue::Text("running".to_string()),
                observed,
                since: None,
            })
            .collect())
    }
}
