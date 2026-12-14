#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, EnvironmentInspector, FactChange, FactStore, Inspection, SavedFact};

pub struct SavingEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub store: &'a dyn FactStore,
}

impl EnvironmentInspector for SavingEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let inspection = self.inner.inspect();
        let saved = self.store.retrieve().unwrap_or_default();
        let _ = self.store.insert(&changes(&saved, &inspection.facts));
        inspection
    }
}

fn changes(saved: &[SavedFact], facts: &[EnvironmentFact]) -> Vec<FactChange> {
    facts
        .iter()
        .filter_map(
            |fact| match saved.iter().find(|saved| saved.identity == fact.identity) {
                Some(saved) if fact.observed <= saved.observed => None,
                Some(saved) if saved.value == fact.value => Some(FactChange::Continued {
                    identity: fact.identity.clone(),
                    observed: fact.observed,
                }),
                _ => Some(FactChange::Began(fact.clone())),
            },
        )
        .collect()
}
