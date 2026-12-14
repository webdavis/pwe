#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, Inspection};

pub struct CompositeEnvironmentInspector<'a> {
    pub inspectors: &'a [&'a dyn EnvironmentInspector],
}

impl EnvironmentInspector for CompositeEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        Inspection {
            facts: self
                .inspectors
                .iter()
                .flat_map(|inspector| inspector.inspect().facts)
                .collect(),
            failures: vec![],
        }
    }
}
