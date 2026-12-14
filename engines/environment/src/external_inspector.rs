#[cfg(test)]
mod tests;

use crate::{EnvironmentClient, EnvironmentInspector, Inspection};

pub struct ExternalEnvironmentInspector<'a> {
    pub client: &'a dyn EnvironmentClient,
}

impl EnvironmentInspector for ExternalEnvironmentInspector<'_> {
    fn inspect(&self) -> Inspection {
        let _ = self.client.fetch();
        Inspection::default()
    }
}
