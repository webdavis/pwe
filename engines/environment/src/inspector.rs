use crate::{EnvironmentFact, FactIdentity};

#[derive(Clone, Debug, PartialEq)]
pub struct InspectionFailure {
    pub identity: Option<FactIdentity>,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inspection {
    pub facts: Vec<EnvironmentFact>,
    pub failures: Vec<InspectionFailure>,
}

pub trait EnvironmentInspector {
    fn inspect(&self) -> Inspection;
}
