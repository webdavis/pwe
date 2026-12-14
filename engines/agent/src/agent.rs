use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Finished,
    Working,
    NeedsYou,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Agent {
    pub program: &'static str,
    pub folder: PathBuf,
    pub state: State,
    pub since: SystemTime,
    pub session: Option<String>,
}

impl Agent {
    pub fn new(folder: PathBuf, state: State, since: SystemTime) -> Self {
        Self {
            program: "",
            folder,
            state,
            since,
            session: None,
        }
    }
}
