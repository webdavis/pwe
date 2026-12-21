use crate::{FactValue, Subject};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FactIdentity {
    pub subject: Subject,
    pub key: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnvironmentFact {
    pub identity: FactIdentity,
    pub value: FactValue,
    pub observed: SystemTime,
    pub since: Option<SystemTime>,
}
