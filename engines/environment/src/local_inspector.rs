#[cfg(test)]
mod tests;

use crate::joined::{Freshness, freshness};
use crate::{
    EnvironmentFact, EnvironmentHistory, EnvironmentInspector, EnvironmentMemory,
    EnvironmentRecord, FactCachePolicy, FactChange, FactIdentity, FactStore, FactValue,
    InspectionFailure, SaveFailure, SavedFact,
};
use std::collections::HashMap;
use std::time::SystemTime;

pub struct LocalEnvironmentInspector<'a> {
    pub store: &'a dyn FactStore,
    pub current_time: &'a dyn Fn() -> SystemTime,
}

impl EnvironmentInspector for LocalEnvironmentInspector<'_> {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let now = (self.current_time)();
        match self.store.retrieve() {
            Ok(saved) => Ok(saved
                .into_iter()
                .filter(|saved| {
                    FactCachePolicy::allows(&saved.identity.subject, saved.observed, now)
                })
                .map(held)
                .collect()),
            Err(failure) => Err(InspectionFailure {
                identity: None,
                kind: failure.kind,
                message: failure.message,
            }),
        }
    }
}

fn changes(saved: Vec<SavedFact>, facts: &[EnvironmentFact]) -> Vec<FactChange> {
    let mut newest: HashMap<FactIdentity, (FactValue, SystemTime)> = saved
        .into_iter()
        .map(|saved| (saved.identity, (saved.value, saved.observed)))
        .collect();
    let mut changes = vec![];
    for fact in facts {
        let against = newest
            .get(&fact.identity)
            .map(|(value, observed)| (value, *observed));
        match freshness(against, fact) {
            Freshness::NothingNew => continue,
            Freshness::Continued => changes.push(FactChange::Continued {
                identity: fact.identity.clone(),
                observed: fact.observed,
            }),
            Freshness::Began => changes.push(FactChange::Began(fact.clone())),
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

    fn inspect_history(
        &self,
        identity: &FactIdentity,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.store
            .retrieve_history(identity)
            .map(|saved| saved.into_iter().map(held).collect())
            .map_err(|failure| InspectionFailure {
                identity: None,
                kind: failure.kind,
                message: failure.message,
            })
    }
}

impl EnvironmentMemory for LocalEnvironmentInspector<'_> {
    fn recall(
        &self,
        identity: &FactIdentity,
    ) -> Result<Option<EnvironmentFact>, InspectionFailure> {
        self.store
            .retrieve_newest(identity)
            .map(|newest| newest.map(held))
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
