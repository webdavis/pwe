use crate::{FactChange, SavedFact};

pub trait FactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, String>;
    fn insert(&self, changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>) -> Result<(), String>;
}
