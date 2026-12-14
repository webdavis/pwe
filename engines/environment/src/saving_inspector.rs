#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, FactChange, FactStore, Inspection};

pub struct SavingEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub store: &'a dyn FactStore,
}

impl EnvironmentInspector for SavingEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let inspection = self.inner.inspect();
        let changes: Vec<FactChange> = inspection
            .facts
            .iter()
            .cloned()
            .map(FactChange::Began)
            .collect();
        let _ = self.store.insert(&changes);
        inspection
    }
}
