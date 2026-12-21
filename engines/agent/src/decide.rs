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
    pub process: Process,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Process {
    Unreported,
    Unreadable,
    Running,
    Gone { since: SystemTime },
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
    let (state, since) = state(&session);
    let mut agent = Agent::new(session.harness, session.session, state, since);
    agent.folder = session.folder;
    agent.name = session.name;
    agent.parent = session.parent;
    agent
}

fn state(session: &Session) -> (State, SystemTime) {
    if session.ended {
        return (State::Ended, session.heard);
    }
    if let Process::Gone { since } = session.process {
        return (State::Ended, since);
    }
    if let Some(cut_off) = &session.cut_off {
        return (unknown(&cut_off.reason), cut_off.since);
    }
    if session.process == Process::Unreported {
        return (
            unknown("its harness did not say which process runs it"),
            session.heard,
        );
    }
    if session.process == Process::Unreadable {
        return (
            unknown("pwe cannot understand which process its harness said runs it"),
            session.heard,
        );
    }
    let said_at = session.said.as_ref().map(|said| said.at);
    let missed = session
        .missed
        .iter()
        .filter(|missed| said_at.is_none_or(|said_at| missed.at > said_at))
        .max_by_key(|missed| missed.at);
    match (missed, &session.said) {
        (Some(missed), _) => (unknown(&missed.reason), missed.at),
        (None, Some(said)) => (said.state.clone(), said.since),
        (None, None) => (unknown("no report has said its state"), session.heard),
    }
}

fn unknown(reason: &str) -> State {
    State::Unknown {
        reason: reason.to_string(),
    }
}
