use crate::{EnvironmentFact, FactIdentity, InspectionFailure};

pub trait EnvironmentMemory {
    fn recall(&self, identity: &FactIdentity)
    -> Result<Option<EnvironmentFact>, InspectionFailure>;
}
