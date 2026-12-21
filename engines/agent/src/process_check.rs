#[cfg(test)]
mod tests;

use crate::Session;

pub fn needs_process_check(session: &Session) -> bool {
    true
}
