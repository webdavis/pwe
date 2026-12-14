#[cfg(test)]
mod tests;

use crate::{
    Clock, EnvironmentClient, EnvironmentFactMapper, EnvironmentInspector, Inspection,
    InspectionFailure,
};

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub mapper: &'a dyn EnvironmentFactMapper,
    pub clock: &'a dyn Clock,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        match self.client.fetch() {
            Ok(answer) => self.mapper.map(&answer, self.clock.now()),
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
