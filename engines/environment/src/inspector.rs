#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, FactIdentity, FailureKind};

#[derive(Clone, Debug, PartialEq)]
pub struct InspectionFailure {
    pub identity: Option<FactIdentity>,
    pub kind: FailureKind,
    pub message: String,
}

pub trait EnvironmentInspector {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure>;
}

impl<I: EnvironmentInspector + ?Sized> EnvironmentInspector for &I {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        (**self).inspect()
    }
}

impl std::fmt::Display for InspectionFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.identity {
            Some(identity) => write!(formatter, "{}: {}", identity.key, self.message),
            None => write!(formatter, "{}", self.message),
        }
    }
}

impl std::error::Error for InspectionFailure {}
