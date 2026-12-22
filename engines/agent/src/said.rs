#[cfg(test)]
mod tests;

use crate::{Outcome, Report, Reported, Said, State};

pub(crate) fn said(reports: &[Report]) -> Option<Said> {
    let mut said = None;
    for report in reports {
        let state = match &report.event {
            Reported::SessionStart => State::Idle,
            Reported::AgentStart => State::Working,
            Reported::AgentEnd {
                outcome: Outcome::Done,
            } => State::Done,
            Reported::AgentEnd {
                outcome: Outcome::Aborted,
            } => State::Idle,
            Reported::AgentEnd {
                outcome: Outcome::Error { message },
            } => State::Error {
                message: message.clone(),
            },
        };
        said = Some(Said {
            state,
            at: report.at,
            since: report.at,
        });
    }
    said
}
