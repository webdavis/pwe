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
        if !inspection.failures.is_empty() {
            let named: Vec<&FactIdentity> = inspection
                .failures
                .iter()
                .filter_map(|failure| failure.identity.as_ref())
                .collect();
            let remembered: Vec<EnvironmentFact> = self
                .fallback
                .inspect()
                .facts
                .into_iter()
                .filter(|fact| named.contains(&&fact.identity))
                .collect();
            inspection.facts.extend(remembered);
        }
        inspection
    }
}
