#[cfg(test)]
mod tests;

use crate::{Agent, State};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub harness: String,
    pub session: String,
    pub folder: Option<PathBuf>,
    pub name: Option<String>,
    pub parent: Option<String>,
    pub ended: bool,
    pub said: Option<Said>,
    pub missed: Vec<Missed>,
    pub cut_off: Option<CutOff>,
    pub heard: SystemTime,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub state: State,
    pub at: SystemTime,
    pub since: SystemTime,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Missed {
    pub at: SystemTime,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CutOff {
    pub since: SystemTime,
    pub reason: String,
}

pub fn decide(session: Session) -> Agent {
    let (state, since) = match session.said {
        Some(said) => (said.state, said.since),
        None => (
            State::Unknown {
                reason: "no report has said its state".to_string(),
            },
            session.heard,
        ),
    };
    let mut agent = Agent::new(session.harness, session.session, state, since);
    agent.folder = session.folder;
    agent.name = session.name;
    agent.parent = session.parent;
    agent
}
