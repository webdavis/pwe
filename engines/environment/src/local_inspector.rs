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
        let facts = self
            .store
            .retrieve()
            .unwrap_or_default()
            .into_iter()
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
