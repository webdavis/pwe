use super::list;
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
    Agent::new(
        "omp".to_string(),
        "01a2".to_string(),
        PathBuf::from(folder),
        state,
        since,
    )
}

#[test]
fn a_done_agent_stays_done_however_long_ago_it_finished() {
    let listing = list(
        vec![agent("/done", State::Done, ago(30 * 24 * 60 * 60))],
        vec![],
        now(),
    );
    assert_eq!(listing.agents[0].state, State::Done);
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
