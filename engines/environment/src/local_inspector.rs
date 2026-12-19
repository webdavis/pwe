#[cfg(test)]
mod tests;

use crate::{
    EnvironmentFact, EnvironmentInspector, FactCachePolicy, FactStore, Inspection,
    InspectionFailure,
};
use std::time::SystemTime;

pub struct LocalEnvironmentInspector<'a> {
    pub store: &'a dyn FactStore,
    pub policy: FactCachePolicy,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl EnvironmentInspector for LocalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let now = (self.current_time)();
        match self.store.retrieve() {
            Ok(saved) => Inspection {
                facts: saved
                    .into_iter()
                    .filter(|saved| self.policy.allows(saved.observed, now))
                    .map(|saved| EnvironmentFact {
                        identity: saved.identity,
                        value: saved.value,
                        observed: saved.observed,
                    })
                    .collect(),
                failures: vec![],
            },
            Err(failure) => Inspection {
                facts: vec![],
                failures: vec![InspectionFailure {
                    identity: None,
                    kind: failure.kind,
                    message: failure.message,
                }],
            },
        }
    }
}
