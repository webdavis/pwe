use crate::{FactIdentity, Inspection};
use std::time::SystemTime;

pub trait EnvironmentFactMapper {
    fn names(&self) -> Option<FactIdentity>;
    fn map(&self, answer: &str, observed: SystemTime) -> Inspection;
}
