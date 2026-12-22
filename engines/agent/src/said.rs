#[cfg(test)]
mod tests;

use crate::{Outcome, Report, Reported, Said, State};
use std::mem::discriminant;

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
        let since = match &said {
            Some(Said {
                state: before,
                since,
                ..
            }) if discriminant(before) == discriminant(&state) => *since,
            _ => report.at,
        };
        said = Some(Said {
            state,
            at: report.at,
            since,
        });
    }
    said
}
