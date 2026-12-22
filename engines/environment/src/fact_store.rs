use crate::{FactChange, FactIdentity, SavedFact, SourceFailure};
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
    fn retrieve_newest(&self, identity: &FactIdentity) -> Result<Option<SavedFact>, SourceFailure>;
    fn retrieve_history(&self, identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure>;
}
