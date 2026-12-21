#[cfg(test)]
mod tests;

use crate::{
    Clock, EnvironmentClient, EnvironmentFact, EnvironmentInspector, FactIdentity, Inspection,
    InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub subject: Subject,
    pub key: &'a str,
    pub map: fn(&str, &Subject, SystemTime) -> Result<Vec<EnvironmentFact>, String>,
    pub clock: &'a dyn Clock,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mapped = self
            .client
            .fetch()
            .and_then(|answer| (self.map)(&answer, &self.subject, self.clock.now()));
        match mapped {
            Ok(facts) => Inspection {
                facts,
                failures: vec![],
            },
            Err(message) => Inspection {
                facts: vec![],
                failures: vec![InspectionFailure {
                    identity: Some(FactIdentity {
                        subject: self.subject.clone(),
                        key: self.key.to_string(),
                    }),
                    message,
                }],
            },
        }
    }
}
