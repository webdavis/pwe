use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Done,
    Working,
    Blocked,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Agent {
    pub harness: String,
    pub session: String,
    pub folder: PathBuf,
    pub state: State,
    pub since: SystemTime,
}

impl Agent {
    pub fn new(
        harness: String,
        session: String,
        folder: PathBuf,
        state: State,
        since: SystemTime,
    ) -> Self {
        Self {
            harness,
            session,
            folder,
            state,
            since,
        }
    }
}
