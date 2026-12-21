#[cfg(test)]
mod tests;

use crate::{Agent, State};
use std::cmp::Reverse;

pub fn list(mut agents: Vec<Agent>) -> Vec<Agent> {
    agents.sort_by_key(|agent| (need(agent.state.as_ref()), Reverse(agent.since)));
    agents
}

fn need(state: Option<&State>) -> u8 {
    match state {
        Some(State::Blocked { .. }) => 0,
        Some(State::Error { .. }) => 1,
        Some(State::Done) => 2,
        Some(State::Working) => 3,
        Some(State::Idle) => 4,
        None => 5,
    }
}
