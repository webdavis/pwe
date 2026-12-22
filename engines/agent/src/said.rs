#[cfg(test)]
mod tests;

use crate::{Outcome, Report, Reported, Said, State, Wait};
use std::mem::discriminant;

pub(crate) fn said(reports: &[Report]) -> Option<Said> {
    let mut said: Option<Said> = None;
    let mut ran = None;
    let mut open: Vec<&Wait> = vec![];
    for report in reports {
        match &report.event {
            Reported::SessionStart => ran = Some(State::Idle),
            Reported::AgentStart => ran = Some(State::Working),
            Reported::AgentEnd { outcome } => {
                open.clear();
                ran = Some(ended(outcome));
            }
            Reported::WaitStart(wait) => open.push(wait),
            Reported::WaitEnd(ended) => {
                open.retain(|wait| *wait != ended);
                ran = Some(State::Working);
            }
        }
        let Some(state) = open.last().map(|wait| blocked(wait)).or(ran.clone()) else {
            continue;
        };
        let state = match (state, &said) {
            (
                State::Error { message: None },
                Some(Said {
                    state: State::Error { message },
                    ..
                }),
            ) => State::Error {
                message: message.clone(),
            },
            (state, _) => state,
        };
        let at = match (&report.event, &said) {
            (Reported::WaitEnd(_), Some(before)) if !open.is_empty() => before.at,
            _ => report.at,
        };
        let since = match &said {
            Some(Said {
                state: before,
                since,
                ..
            }) if discriminant(before) == discriminant(&state) => *since,
            _ => at,
        };
        said = Some(Said { state, at, since });
    }
    said
}

fn ended(outcome: &Outcome) -> State {
    match outcome {
        Outcome::Done => State::Done,
        Outcome::Aborted => State::Idle,
        Outcome::Error { message } => State::Error {
            message: message.clone(),
        },
    }
}

fn blocked(wait: &Wait) -> State {
    State::Blocked {
        reason: wait.reason.clone(),
        tool: wait.tool.clone(),
    }
}
