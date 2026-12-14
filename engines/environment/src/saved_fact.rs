use crate::{EnvironmentFact, FactIdentity, FactValue};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedFact {
    pub identity: FactIdentity,
    pub value: FactValue,
    pub since: SystemTime,
    pub observed: SystemTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactChange {
    Began(EnvironmentFact),
    Continued {
        identity: FactIdentity,
        observed: SystemTime,
    },
}
