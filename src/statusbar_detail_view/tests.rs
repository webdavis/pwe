use super::statusbar_detail_view;
use crate::statusbar::plain::plain;
use crate::statusbar_view::statusbar_view;
use agent::{Agent, State};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn home() -> Option<&'static Path> {
    Some(Path::new("/Users/me"))
}

fn agent(folder: &str, state: State, minutes: u32) -> Agent {
    let mut agent = Agent::new(
        "omp".to_string(),
        folder.to_string(),
        state,
        now() - minutes * MINUTE,
    );
    agent.folder = Some(PathBuf::from(folder));
    agent
}

fn detail_lines(text: &str) -> Vec<String> {
    plain(text).lines().skip(1).map(str::to_string).collect()
}

#[test]
fn the_detail_lists_each_agent_waiting_on_you_oldest_first() {
    let agents = [
        agent(
            "/Users/me/work/pwe",
            State::Blocked {
                reason: Some("approval".to_string()),
                tool: Some("bash".to_string()),
            },
            3,
        ),
        agent(
            "/srv/site",
            State::Blocked {
                reason: None,
                tool: None,
            },
            41,
        ),
    ];

    let shown = statusbar_detail_view(&[], &agents, now(), 120, home());

    assert!(
        plain(&shown).starts_with(&plain(&statusbar_view(&[], &agents, now(), 120))),
        "{shown}"
    );
    assert_eq!(
        detail_lines(&shown),
        [
            "Needs you",
            "  41m  /srv/site  waits for you",
            "   3m  ~/work/pwe  waits for approval of bash",
        ]
    );
}

#[test]
fn the_detail_lists_each_done_agent_newest_first() {
    let agents = [
        agent("/Users/me/work/site", State::Done, 50),
        agent("/Users/me", State::Done, 5),
        agent("/Users/me/work/idle", State::Idle, 1),
    ];

    let shown = statusbar_detail_view(&[], &agents, now(), 120, home());

    assert_eq!(
        detail_lines(&shown),
        ["Done", "   5m  ~  finished", "  50m  ~/work/site  finished",]
    );
}
