use crate::{EnvironmentFact, FactIdentity};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectionFailure {
    pub identity: Option<FactIdentity>,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inspection {
    pub facts: Vec<EnvironmentFact>,
    pub failures: Vec<InspectionFailure>,
}

pub trait EnvironmentInspector {
    fn inspect(&self) -> Inspection;
}
