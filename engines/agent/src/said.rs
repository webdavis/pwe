#[cfg(test)]
mod tests;

use crate::decide::Said;
use crate::{Outcome, Report, Reported, State, Wait};
use std::mem::discriminant;

pub(crate) fn said(reports: &[Report]) -> Option<Said> {
    let mut said: Option<Said> = None;
    let mut ran = None;
    let mut waiting = false;
    let mut open: Vec<&Wait> = vec![];
    for report in reports {
        match &report.event {
            Reported::SessionStart => (ran, waiting) = (Some(State::Idle), false),
            Reported::AgentStart => (ran, waiting) = (Some(State::Working), false),
            Reported::AgentEnd { outcome } => {
                open.clear();
                (ran, waiting) = (Some(ended(outcome)), false);
            }
            Reported::WaitStart(wait) => {
                open.push(wait);
                waiting = true;
            }
            Reported::WaitEnd(ended) => {
                open.retain(|wait| *wait != ended);
                if open.is_empty() {
                    (ran, waiting) = (Some(State::Working), false);
                }
            }
        }
        let shown = match open.last() {
            Some(wait) if waiting => Some(blocked(wait)),
            _ => ran.clone(),
        };
        let Some(state) = shown else {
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
