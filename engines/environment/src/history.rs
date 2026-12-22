use crate::{EnvironmentFact, FactIdentity, InspectionFailure};
use std::time::SystemTime;

pub trait EnvironmentHistory {
    fn inspect_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure>;
    fn inspect_history(
        &self,
        identity: &FactIdentity,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure>;
}
