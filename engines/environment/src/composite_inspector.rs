#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, Inspection};

pub struct CompositeEnvironmentInspector<'a> {
    pub inspectors: &'a [&'a dyn EnvironmentInspector],
}

impl EnvironmentInspector for CompositeEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let mut all = Inspection::default();
        for inspector in self.inspectors {
            let inspection = inspector.inspect();
            all.facts.extend(inspection.facts);
            all.failures.extend(inspection.failures);
        }
        all
    }
}
