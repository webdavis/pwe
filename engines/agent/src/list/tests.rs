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

fn needs_you(kind: Option<&str>, text: Option<&str>) -> State {
    State::NeedsYou {
        kind: kind.map(str::to_string),
        text: text.map(str::to_string),
    }
}

#[test]
fn only_a_finished_or_stopped_agent_becomes_idle_once_the_idle_time_has_passed() {
    let long_ago = now() - IDLE_AFTER;
    let just_before = long_ago + Duration::from_secs(1);
    let listing = list(
        vec![
            agent("/finished-long-ago", State::Finished, long_ago),
            agent("/stopped-long-ago", State::Stopped, long_ago),
            agent("/failed-long-ago", State::Failed, long_ago),
            agent("/finished-just-now", State::Finished, just_before),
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
    assert_eq!(state_of("/finished-long-ago"), Some(State::Idle));
    assert_eq!(state_of("/stopped-long-ago"), Some(State::Idle));
    assert_eq!(state_of("/failed-long-ago"), Some(State::Failed));
    assert_eq!(state_of("/finished-just-now"), Some(State::Finished));
    assert_eq!(listing.now, now());
}

#[test]
fn agents_are_listed_by_need_and_newest_first_within_a_state() {
    let listing = list(
        vec![
            agent("/ended", State::Ended, ago(1)),
            agent("/working-older", State::Working, ago(30)),
            agent("/busy", State::Busy, ago(1)),
            agent("/retrying", State::Retrying, ago(1)),
            agent("/stopped", State::Stopped, ago(1)),
            agent("/working-newer", State::Working, ago(10)),
            agent("/finished", State::Finished, ago(1)),
            agent("/idle", State::Idle, ago(1)),
            agent("/failed", State::Failed, ago(1)),
            agent("/needs-you", needs_you(None, None), ago(1)),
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
            "/needs-you",
            "/failed",
            "/finished",
            "/stopped",
            "/retrying",
            "/working-newer",
            "/working-older",
            "/busy",
            "/idle",
            "/ended",
        ]
    );
}
