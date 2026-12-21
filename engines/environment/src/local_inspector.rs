#[cfg(test)]
mod tests;

use crate::{
    EnvironmentFact, EnvironmentHistory, EnvironmentInspector, EnvironmentRecord, FactCachePolicy,
    FactChange, FactIdentity, FactStore, FactValue, FailureKind, Inspection, InspectionFailure,
    SaveFailure, SavedFact,
};
use std::collections::HashMap;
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
                    .map(held)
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

impl LocalEnvironmentInspector<'_> {
    pub fn save(&self, mut inspection: Inspection) -> Inspection {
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

impl EnvironmentRecord for LocalEnvironmentInspector<'_> {
    fn save(&self, facts: &[EnvironmentFact]) -> Result<(), SaveFailure> {
        self.store
            .insert(&|saved| changes(saved, facts))
            .map_err(|failure| SaveFailure {
                message: failure.message,
            })
    }
}

impl EnvironmentHistory for LocalEnvironmentInspector<'_> {
    fn inspect_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.store
            .retrieve_between(since, until)
            .map(|saved| saved.into_iter().map(held).collect())
            .map_err(|failure| InspectionFailure {
                identity: None,
                kind: failure.kind,
                message: failure.message,
            })
    }
}

fn held(saved: SavedFact) -> EnvironmentFact {
    EnvironmentFact {
        identity: saved.identity,
        value: saved.value,
        observed: saved.observed,
        since: Some(saved.since),
    }
}
