#[cfg(test)]
mod tests;

use crate::{Clock, EnvironmentClient, EnvironmentFact, EnvironmentInspector, Inspection};
use std::time::SystemTime;

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub map: fn(&str, SystemTime) -> Result<Vec<EnvironmentFact>, String>,
    pub clock: &'a dyn Clock,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mapped = self
            .client
            .fetch()
            .and_then(|answer| (self.map)(&answer, self.clock.now()));
        match mapped {
            Ok(facts) => Inspection {
                facts,
                failures: vec![],
            },
            Err(failure) => Inspection {
                facts: vec![],
                failures: vec![failure],
            },
        }
    }
}
