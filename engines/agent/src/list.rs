#[cfg(test)]
mod tests;

use crate::{Agent, State};
use std::cmp::Reverse;

pub fn list(mut agents: Vec<Agent>) -> Vec<Agent> {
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
