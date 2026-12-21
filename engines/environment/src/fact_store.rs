use crate::{FactChange, SavedFact, SourceFailure};
use std::time::SystemTime;

pub trait FactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure>;
    fn insert(
        &self,
        changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure>;
    fn retrieve_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure>;
}

pub trait FactHistory {
    fn retrieve(&self, since: SystemTime) -> Result<Vec<SavedFact>, SourceFailure>;
}
