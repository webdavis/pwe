#[cfg(test)]
mod tests;

use crate::{
    EnvironmentFact, EnvironmentInspector, FactChange, FactIdentity, FactStore, Inspection,
    SavedFact,
};
use std::collections::HashMap;
use std::time::SystemTime;

pub struct SavingEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub store: &'a dyn FactStore,
}

impl EnvironmentInspector for SavingEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let inspection = self.inner.inspect();
        let saved = self.store.retrieve().unwrap_or_default();
        let _ = self.store.insert(&changes(saved, &inspection.facts));
        inspection
    }
}

fn changes(saved: Vec<SavedFact>, facts: &[EnvironmentFact]) -> Vec<FactChange> {
    let mut newest: HashMap<FactIdentity, (String, SystemTime)> = saved
        .into_iter()
        .map(|saved| (saved.identity, (saved.value, saved.observed)))
        .collect();
    let mut changes = vec![];
    for fact in facts {
        match newest.get(&fact.identity) {
            Some((_, observed)) if fact.observed <= *observed => continue,
            Some((value, _)) if *value == fact.value => changes.push(FactChange::Continued {
                identity: fact.identity.clone(),
                observed: fact.observed,
            }),
            _ => changes.push(FactChange::Began(fact.clone())),
        }
        newest.insert(fact.identity.clone(), (fact.value.clone(), fact.observed));
    }
    changes
}
