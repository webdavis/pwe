use crate::{FactChange, SavedFact};

pub trait FactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, String>;
    fn insert(&self, changes: &[FactChange]) -> Result<(), String>;
}
