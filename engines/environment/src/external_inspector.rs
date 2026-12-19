#[cfg(test)]
mod tests;

use crate::{
    EnvironmentClient, EnvironmentFactMapper, EnvironmentInspector, Inspection, InspectionFailure,
};
use std::time::SystemTime;

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub mapper: &'a dyn EnvironmentFactMapper,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        match self.client.fetch() {
            Ok(answer) => self.mapper.map(&answer, (self.current_time)()),
            Err(failure) => Inspection {
                facts: vec![],
                failures: vec![InspectionFailure {
                    identity: self.mapper.sole_identity(),
                    kind: failure.kind,
                    message: failure.message,
                }],
            },
        }
    }
}
