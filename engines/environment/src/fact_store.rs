use crate::{FactChange, SavedFact};
use std::time::SystemTime;

pub trait FactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, String>;
    fn insert(&self, changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>) -> Result<(), String>;
}

pub trait FactHistory {
    fn retrieve(&self, since: SystemTime) -> Result<Vec<SavedFact>, String>;
}
