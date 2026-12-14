#[cfg(test)]
mod tests;

use crate::{Clock, EnvironmentFact, EnvironmentInspector, FactCachePolicy, FactStore, Inspection};

pub struct LocalEnvironmentInspector<'a> {
    pub store: &'a dyn FactStore,
    pub policy: FactCachePolicy,
    pub clock: &'a dyn Clock,
}

impl EnvironmentInspector for LocalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let now = self.clock.now();
        let facts = self
            .store
            .retrieve()
            .unwrap_or_default()
            .into_iter()
            .filter(|saved| self.policy.allows(saved.observed, now))
            .map(|saved| EnvironmentFact {
                identity: saved.identity,
                value: saved.value,
                observed: saved.observed,
            })
            .collect();
        Inspection {
            facts,
            failures: vec![],
        }
    }
}
