#[cfg(test)]
mod tests;

use crate::{
    EnvironmentClient, EnvironmentFact, EnvironmentFactMapper, EnvironmentInspector,
    InspectionFailure,
};
use std::time::SystemTime;

pub struct ExternalEnvironmentInspector<'a, C: EnvironmentClient, M: EnvironmentFactMapper> {
    pub client: C,
    pub mapper: M,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl<C: EnvironmentClient, M: EnvironmentFactMapper> EnvironmentInspector
    for ExternalEnvironmentInspector<'_, C, M>
{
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
