use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactIdentity {
    pub key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentFact {
    pub identity: FactIdentity,
    pub value: String,
    pub observed: SystemTime,
}
