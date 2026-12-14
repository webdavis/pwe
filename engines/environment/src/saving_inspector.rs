#[cfg(test)]
mod tests;

use crate::{
    EnvironmentFact, EnvironmentInspector, FactChange, FactIdentity, FactStore, FactValue,
    FailureKind, Inspection, InspectionFailure, SavedFact,
};
use std::collections::HashMap;
use std::time::SystemTime;

pub struct SavingEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub store: &'a dyn FactStore,
}

impl EnvironmentInspector for SavingEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mut inspection = self.inner.inspect();
        let saving = self
            .store
            .insert(&|saved| changes(saved, &inspection.facts));
        if let Err(failure) = saving {
            let mut unsaved: Vec<FactIdentity> = vec![];
            for fact in &inspection.facts {
                if !unsaved.contains(&fact.identity) {
                    unsaved.push(fact.identity.clone());
                }
            }
            inspection
                .failures
                .extend(unsaved.into_iter().map(|identity| InspectionFailure {
                    identity: Some(identity),
                    kind: FailureKind::Unsaved,
                    message: format!("not saved: {}", failure.message),
                }));
        }
        inspection
    }
}

fn changes(saved: Vec<SavedFact>, facts: &[EnvironmentFact]) -> Vec<FactChange> {
    let mut newest: HashMap<FactIdentity, (FactValue, SystemTime)> = saved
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
