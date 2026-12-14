#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, EnvironmentInspector, FactIdentity, Inspection};

pub struct FallbackEnvironmentInspector<'a> {
    pub primary: &'a dyn EnvironmentInspector,
    pub fallback: &'a dyn EnvironmentInspector,
}

impl EnvironmentInspector for FallbackEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mut inspection = self.primary.inspect();
        if inspection.failures.is_empty() {
            return inspection;
        }
        let remembered = self.fallback.inspect();
        let named: Vec<&FactIdentity> = inspection
            .failures
            .iter()
            .filter_map(|failure| failure.identity.as_ref())
            .collect();
        let facts: Vec<EnvironmentFact> = remembered
            .facts
            .into_iter()
            .filter(|fact| named.contains(&&fact.identity))
            .collect();
        inspection.facts.extend(facts);
        inspection.failures.extend(remembered.failures);
        inspection
    }
}
