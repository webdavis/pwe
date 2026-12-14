#[cfg(test)]
mod tests;

use crate::{EnvironmentInspector, Inspection};

pub struct FallbackEnvironmentInspector<'a> {
    pub primary: &'a dyn EnvironmentInspector,
    pub fallback: &'a dyn EnvironmentInspector,
}

impl EnvironmentInspector for FallbackEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        self.primary.inspect()
    }
}
