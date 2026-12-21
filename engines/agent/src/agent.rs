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
    Ended,
    Unknown {
        reason: UnknownReason,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnknownReason {
    NothingSaid,
    ProcessUnreported,
    ProcessUnreadable,
    StateNotKnown { word: String },
    ReportsMissing { first: u64, last: u64 },
    ReportUnusable { detail: String },
    JournalUnreadable { detail: String },
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Agent {
    pub harness: String,
    pub session: String,
    pub folder: Option<PathBuf>,
    pub state: State,
    pub since: SystemTime,
    pub name: Option<String>,
    pub parent: Option<String>,
}

impl Agent {
    pub fn new(harness: String, session: String, state: State, since: SystemTime) -> Self {
        Self {
            harness,
            session,
            folder: None,
            state,
            since,
            name: None,
            parent: None,
        }
    }
}
