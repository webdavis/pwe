use crate::{EnvironmentFact, FactIdentity, FailureKind};

#[derive(Clone, Debug, PartialEq)]
pub struct InspectionFailure {
    pub identity: Option<FactIdentity>,
    pub kind: FailureKind,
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

impl<F: Fn() -> Inspection> EnvironmentInspector for F {
    fn inspect(&self) -> Inspection {
        self()
    }
}
