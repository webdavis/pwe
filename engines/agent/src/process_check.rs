#[cfg(test)]
mod tests;

use crate::{Process, Session, State, decide};

pub fn needs_process_check(session: &Session) -> bool {
    session.process != Process::Unreported && decide(session.clone()).state != State::Ended
}
