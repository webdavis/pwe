use super::list;
use crate::{Agent, State};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn agent(session: &str, state: State, since: SystemTime) -> Agent {
    let mut agent = Agent::new("omp".to_string(), session.to_string(), since);
    agent.state = Some(state);
    agent
}

#[test]
fn a_done_agent_stays_done_however_long_ago_it_finished() {
    let listing = list(
        vec![agent("done", State::Done, ago(30 * 24 * 60 * 60))],
        vec![],
        now(),
    );
    assert_eq!(listing.agents[0].state, Some(State::Done));
}

#[test]
fn agents_are_listed_by_need_and_newest_first_within_a_state() {
    let listing = list(
        vec![
            Agent::new("omp".to_string(), "unknown".to_string(), ago(1)),
            agent("working-older", State::Working, ago(30)),
            agent("working-newer", State::Working, ago(10)),
            agent("done", State::Done, ago(1)),
            agent("idle", State::Idle, ago(1)),
            agent("error", State::Error { message: None }, ago(1)),
            agent(
                "blocked",
                State::Blocked {
                    reason: None,
                    tool: None,
                },
                ago(1),
            ),
        ],
        vec![],
        now(),
    );
    let sessions: Vec<_> = listing.agents.iter().map(|agent| &agent.session).collect();
    assert_eq!(
        sessions,
        [
            "blocked",
            "error",
            "done",
            "working-newer",
            "working-older",
            "idle",
            "unknown",
        ]
    );
}
