#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, FactStore, Inspection};

pub struct SavingEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub store: &'a dyn FactStore,
}

impl EnvironmentInspector for SavingEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        self.inner.inspect()
    }
}
