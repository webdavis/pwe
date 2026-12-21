use crate::EnvironmentFact;

#[derive(Clone, Debug, PartialEq)]
pub struct SaveFailure {
    pub message: String,
}

pub trait EnvironmentRecord {
    fn save(&self, facts: &[EnvironmentFact]) -> Result<(), SaveFailure>;
}
