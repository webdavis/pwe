#[cfg(test)]
mod tests;

use crate::{Agent, State};
use std::cmp::Reverse;
use std::time::SystemTime;

#[derive(Debug, PartialEq)]
pub struct Listing {
    pub agents: Vec<Agent>,
    pub failures: Vec<String>,
    pub now: SystemTime,
}

pub fn list(mut agents: Vec<Agent>, failures: Vec<String>, now: SystemTime) -> Listing {
    agents.sort_by_key(|agent| (need(agent.state.as_ref()), Reverse(agent.since)));
    Listing {
        agents,
        failures,
        now,
    }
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
