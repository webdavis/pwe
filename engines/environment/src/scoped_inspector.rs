#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, FactIdentity, Inspection};

pub struct ScopedEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub scope: &'a dyn Fn(&FactIdentity) -> bool,
}

impl EnvironmentInspector for ScopedEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mut inspection = self.inner.inspect();
        inspection.facts.retain(|fact| (self.scope)(&fact.identity));
        inspection.failures.retain(|failure| {
            failure
                .identity
                .as_ref()
                .is_none_or(|identity| (self.scope)(identity))
        });
        inspection
    }
}
