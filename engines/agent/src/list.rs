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
    agents.sort_by_key(|agent| (need(&agent.state), Reverse(agent.since)));
    Listing {
        agents,
        failures,
        now,
    }
}

fn need(state: &State) -> u8 {
    match state {
        State::Blocked => 0,
        State::Error => 1,
        State::Done => 2,
        State::Working => 3,
        State::Idle => 4,
    }
}
