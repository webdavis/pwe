use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Done,
    Working,
    Blocked {
        reason: Option<String>,
        tool: Option<String>,
    },
    Error {
        message: Option<String>,
    },
}

impl State {
    pub fn word(&self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Done => "done",
            State::Working => "working",
            State::Blocked { .. } => "blocked",
            State::Error { .. } => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Agent {
    pub harness: String,
    pub session: String,
    pub folder: Option<PathBuf>,
    pub state: Option<State>,
    pub since: SystemTime,
    pub name: Option<String>,
    pub parent: Option<String>,
}

impl Agent {
    pub fn new(harness: String, session: String, since: SystemTime) -> Self {
        Self {
            harness,
            session,
            folder: None,
            state: None,
            since,
            name: None,
            parent: None,
        }
    }
}
