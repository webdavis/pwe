use super::{done, needs_you};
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

#[test]
fn a_wait_older_than_half_an_hour_marks_its_age_alone() {
    let agents = [agent("01a2", waiting(), now() - 31 * MINUTE)];

    let painted = needs_you(&agents, now()).map(|badge| badge.paint());

    assert!(
        painted
            .as_deref()
            .is_some_and(|painted| painted
                .contains("\u{1b}[38;2;189;202;222m· \u{1b}[38;2;255;190;103m31m!")),
        "{painted:?}"
    );
}

#[test]
fn done_counts_the_agents_that_are_done() {
    let agents = [
        agent("01a2", State::Done, now() - 5 * MINUTE),
        agent("01b7", State::Working, now() - 30 * MINUTE),
        agent("01c3", State::Done, now() - 14 * MINUTE),
        agent("01d4", State::Done, now() - 40 * MINUTE),
    ];

    let shown = done(&agents).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" Done 3 "));
}

#[test]
fn done_is_left_out_when_no_agent_is_done() {
    let agents = [agent("01b7", State::Working, now() - 30 * MINUTE)];

    assert!(done(&agents).is_none());
}
