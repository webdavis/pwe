use super::needs_you;
use crate::statusbar::plain::plain;
use agent::{Agent, State};
use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn agent(session: &str, state: State, since: SystemTime) -> Agent {
    Agent::new("omp".to_string(), session.to_string(), state, since)
}

fn waiting() -> State {
    State::Blocked {
        reason: None,
        tool: None,
    }
}

#[test]
fn needs_you_counts_the_waiting_agents_and_the_age_of_the_oldest_wait() {
    let agents = [
        agent("01a2", waiting(), now() - 5 * MINUTE),
        agent("01b7", State::Working, now() - 30 * MINUTE),
        agent("01c3", waiting(), now() - 14 * MINUTE),
        agent("01d4", State::Done, now() - 40 * MINUTE),
    ];

    let shown = needs_you(&agents, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" Needs-you 2 · 14m "));
}

#[test]
fn needs_you_is_left_out_when_no_agent_waits() {
    let agents = [agent("01b7", State::Working, now() - 30 * MINUTE)];

    assert!(needs_you(&agents, now()).is_none());
}
