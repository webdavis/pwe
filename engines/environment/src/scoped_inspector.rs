#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, EnvironmentInspector, FactIdentity, InspectionFailure};

pub struct ScopedEnvironmentInspector<'a> {
    pub inner: &'a dyn EnvironmentInspector,
    pub scope: &'a dyn Fn(&FactIdentity) -> bool,
}

impl EnvironmentInspector for ScopedEnvironmentInspector<'_> {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        match self.inner.inspect() {
            Ok(mut facts) => {
                facts.retain(|fact| (self.scope)(&fact.identity));
                Ok(facts)
            }
            Err(failure)
                if failure
                    .identity
                    .as_ref()
                    .is_none_or(|identity| (self.scope)(identity)) =>
            {
                Err(failure)
            }
            Err(_) => Ok(vec![]),
        }
    }
}
