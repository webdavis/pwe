use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub at: SystemTime,
    pub event: Reported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reported {
    SessionStart,
    AgentStart,
}
