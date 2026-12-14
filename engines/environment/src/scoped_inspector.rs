#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, Inspection, Subject};

pub struct ScopedEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub scope: fn(&Subject) -> bool,
}

impl EnvironmentInspector for ScopedEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mut inspection = self.inner.inspect();
        inspection
            .facts
            .retain(|fact| (self.scope)(&fact.identity.subject));
        inspection.failures.retain(|failure| {
            failure
                .identity
                .as_ref()
                .is_none_or(|identity| (self.scope)(&identity.subject))
        });
        inspection
    }
}
