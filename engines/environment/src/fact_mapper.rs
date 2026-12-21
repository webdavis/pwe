use crate::{EnvironmentFact, FactIdentity, InspectionFailure};
use std::rc::Rc;
use std::time::SystemTime;

pub trait EnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity>;
    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure>;
}

impl<M: EnvironmentFactMapper + ?Sized> EnvironmentFactMapper for &M {
    fn sole_identity(&self) -> Option<FactIdentity> {
        (**self).sole_identity()
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        (**self).map(answer, observed)
    }
}

impl<M: EnvironmentFactMapper + ?Sized> EnvironmentFactMapper for Rc<M> {
    fn sole_identity(&self) -> Option<FactIdentity> {
        (**self).sole_identity()
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        (**self).map(answer, observed)
    }
}
