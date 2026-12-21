#[cfg(test)]
mod tests;

use crate::{Process, Session};

pub fn needs_process_check(session: &Session) -> bool {
    session.process != Process::Unreported
}
