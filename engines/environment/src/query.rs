use crate::{FactIdentity, Inspection};
use std::time::SystemTime;

pub trait EnvironmentQuery {
    fn sole_identity(&self) -> Option<FactIdentity>;
    fn map(&self, answer: &str, observed: SystemTime) -> Inspection;
}
