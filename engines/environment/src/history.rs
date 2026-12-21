use crate::{EnvironmentFact, InspectionFailure};
use std::time::SystemTime;

pub trait EnvironmentHistory {
    fn inspect_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure>;
}
