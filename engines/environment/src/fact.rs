use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentFact {
    pub key: String,
    pub value: String,
    pub observed: SystemTime,
}
