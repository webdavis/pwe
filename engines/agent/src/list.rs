#[cfg(test)]
mod tests;

use crate::{Agent, Session, State, decide};
use std::cmp::Reverse;

pub fn list(sessions: Vec<Session>) -> Vec<Agent> {
    let mut agents: Vec<Agent> = sessions
        .into_iter()
        .map(decide)
        .filter(|agent| agent.state != State::Ended)
        .collect();
    agents.sort_by_key(|agent| (need(&agent.state), Reverse(agent.since)));
    agents
}

fn need(state: &State) -> u8 {
    match state {
        State::Blocked { .. } => 0,
        State::Error { .. } => 1,
        State::Done => 2,
        State::Working => 3,
        State::Idle => 4,
        State::Ended | State::Unknown { .. } => 5,
    }
}
