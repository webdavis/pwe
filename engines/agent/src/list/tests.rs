use super::{IDLE_AFTER, list};
use crate::{Agent, State};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn agent(folder: &str, state: State, since: SystemTime) -> Agent {
    Agent::new(PathBuf::from(folder), state, since)
}

#[test]
fn only_a_done_agent_becomes_idle_once_the_idle_time_has_passed() {
    let long_ago = now() - IDLE_AFTER;
    let just_before = long_ago + Duration::from_secs(1);
    let listing = list(
        vec![
            agent("/done-long-ago", State::Done, long_ago),
            agent("/error-long-ago", State::Error, long_ago),
            agent("/done-just-now", State::Done, just_before),
        ],
        vec![],
        now(),
    );
    let state_of = |folder: &str| {
        listing
            .agents
            .iter()
            .find(|agent| agent.folder.as_path() == std::path::Path::new(folder))
            .map(|agent| agent.state.clone())
    };
    assert_eq!(state_of("/done-long-ago"), Some(State::Idle));
    assert_eq!(state_of("/error-long-ago"), Some(State::Error));
    assert_eq!(state_of("/done-just-now"), Some(State::Done));
    assert_eq!(listing.now, now());
}

#[test]
fn agents_are_listed_by_need_and_newest_first_within_a_state() {
    let listing = list(
        vec![
            agent("/working-older", State::Working, ago(30)),
            agent("/working-newer", State::Working, ago(10)),
            agent("/done", State::Done, ago(1)),
            agent("/idle", State::Idle, ago(1)),
            agent("/error", State::Error, ago(1)),
            agent("/blocked", State::Blocked, ago(1)),
        ],
        vec![],
        now(),
    );
    let folders: Vec<_> = listing
        .agents
        .iter()
        .map(|agent| agent.folder.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        folders,
        [
            "/blocked",
            "/error",
            "/done",
            "/working-newer",
            "/working-older",
            "/idle",
        ]
    );
}
