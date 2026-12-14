#[cfg(test)]
mod tests;

use crate::{
    Clock, EnvironmentClient, EnvironmentInspector, EnvironmentQuery, Inspection, InspectionFailure,
};

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
    pub query: &'a dyn EnvironmentQuery,
    pub clock: &'a dyn Clock,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        match self.client.fetch() {
            Ok(answer) => self.query.map(&answer, self.clock.now()),
            Err(failure) => Inspection {
                facts: vec![],
                failures: vec![InspectionFailure {
                    identity: self.query.sole_identity(),
                    kind: failure.kind,
                    message: failure.message,
                }],
            },
        }
    }
}
