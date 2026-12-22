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
    AgentEnd { outcome: Outcome },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Aborted,
    Error { message: Option<String> },
}
