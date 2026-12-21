#[cfg(test)]
mod tests;

use crate::{
    EnvironmentClient, EnvironmentFact, EnvironmentFactMapper, EnvironmentInspector,
    InspectionFailure,
};
use std::time::SystemTime;

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub mapper: &'a dyn EnvironmentFactMapper,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        match self.client.fetch() {
            Ok(answer) => self.mapper.map(&answer, (self.current_time)()),
            Err(failure) => Err(InspectionFailure {
                identity: self.mapper.sole_identity(),
                kind: failure.kind,
                message: failure.message,
            }),
        }
    }
}
