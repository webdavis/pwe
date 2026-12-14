#[cfg(test)]
mod tests;

use crate::{Agent, State};
use std::cmp::Reverse;
use std::time::{Duration, SystemTime};

const IDLE_AFTER: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, PartialEq)]
pub struct Listing {
    pub agents: Vec<Agent>,
    pub failures: Vec<String>,
    pub now: SystemTime,
}

pub fn list(mut agents: Vec<Agent>, failures: Vec<String>, now: SystemTime) -> Listing {
    for agent in &mut agents {
        if has_gone_idle(agent, now) {
            agent.state = State::Idle;
        }
    }
    agents.sort_by_key(|agent| (need(&agent.state), Reverse(agent.since)));
    Listing {
        agents,
        failures,
        now,
    }
}

fn has_gone_idle(agent: &Agent, now: SystemTime) -> bool {
    matches!(agent.state, State::Finished | State::Stopped)
        && now
            .duration_since(agent.since)
            .is_ok_and(|age| age >= IDLE_AFTER)
}

fn need(state: &State) -> u8 {
    match state {
        State::NeedsYou { .. } => 0,
        State::Failed => 1,
        State::Finished => 2,
        State::Stopped => 3,
        State::Retrying => 4,
        State::Working => 5,
        State::Busy => 6,
        State::Idle => 7,
        State::Ended => 8,
    }
}
