use super::statusbar_detail_view;
use crate::statusbar::plain::plain;
use crate::statusbar_view::statusbar_view;
use agent::{Agent, State};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject, to_milliseconds};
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

fn quota(key: &str, pieces: &[(&str, f64)], minutes_ago: u32) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: "anthropic".to_string(),
                account: "me@example.com".to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
                .collect(),
        ),
        observed: now() - minutes_ago * MINUTE,
        since: None,
    }
}

fn resets_in(hours: u64) -> f64 {
    to_milliseconds(now() + Duration::from_secs(hours * 3_600 + 60)) as f64
}

#[test]
fn the_detail_shows_each_providers_account_and_every_window_it_has() {
    let facts = [
        quota(
            "quota.5h",
            &[("used_percent", 54.0), ("resets_at_ms", resets_in(2))],
            1,
        ),
        quota(
            "quota.7d",
            &[("used_percent", 37.4), ("resets_at_ms", resets_in(96))],
            1,
        ),
        quota(
            "quota.7d.opus",
            &[("used_percent", 81.0), ("resets_at_ms", resets_in(96))],
            1,
        ),
    ];

    let shown = statusbar_detail_view(&facts, &[], now(), 120, home());

    assert_eq!(
        detail_lines(&shown),
        [
            "Claude  me@example.com",
            "  54%  5h  resets in 2h",
            "  37%  7d  resets in 4d",
            "  81%  7d opus  resets in 4d",
        ]
    );
}

#[test]
fn a_stale_window_in_the_detail_says_stale_and_how_old() {
    let facts = [
        quota(
            "quota.5h",
            &[("used_percent", 54.0), ("resets_at_ms", resets_in(2))],
            20,
        ),
        quota(
            "quota.7d",
            &[("used_percent", 37.0), ("resets_at_ms", 0.0)],
            1,
        ),
    ];

    let shown = statusbar_detail_view(&facts, &[], now(), 120, home());

    assert_eq!(
        detail_lines(&shown),
        [
            "Claude  me@example.com",
            "  54%  5h  stale, last read 20m ago",
            "  37%  7d  stale, last read 1m ago",
        ]
    );
}

fn machine(key: &str, pieces: &[(&str, f64)]) -> EnvironmentFact {
    let mut fact = quota(key, pieces, 1);
    fact.identity.subject = Subject::Machine;
    fact
}

#[test]
fn the_detail_shows_the_machines_memory_swap_disk_and_load() {
    let gigabyte = 1_073_741_824.0;
    let facts = [
        machine(
            "machine.memory",
            &[
                ("total_bytes", 32.0 * gigabyte),
                ("used_bytes", 20.0 * gigabyte),
            ],
        ),
        machine(
            "machine.swap",
            &[
                ("total_bytes", 2.0 * gigabyte),
                ("used_bytes", 300.0 * 1_048_576.0),
            ],
        ),
        machine(
            "machine.storage",
            &[
                ("total_bytes", 1000.0 * gigabyte),
                ("used_bytes", 476.0 * gigabyte),
            ],
        ),
        machine("machine.load", &[("one_minute", 2.6), ("cores", 10.0)]),
    ];

    let shown = statusbar_detail_view(&facts, &[], now(), 200, home());

    assert_eq!(
        detail_lines(&shown),
        [
            "Machine",
            "  63%  memory  20G of 32G used",
            "  15%  swap  300M of 2G used",
            "  48%  disk  476G of 1000G used",
            "  26%  load  2.6 on 10 cores",
        ]
    );
}

#[test]
fn a_detail_line_too_wide_for_the_width_has_its_folder_cut_ending_in_an_ellipsis() {
    let agents = [agent(
        "/srv/a-very-long-folder-name-for-the-project",
        State::Blocked {
            reason: None,
            tool: None,
        },
        3,
    )];

    let shown = statusbar_detail_view(&[], &agents, now(), 40, home());

    assert_eq!(
        detail_lines(&shown),
        ["Needs you", "   3m  /srv/a-very-long-…  waits for you"]
    );
}

#[test]
fn the_longest_free_text_of_a_detail_line_is_cut_first_and_the_words_before_the_folder_on_a_tie() {
    let agents = [agent(
        "/srv/one-long-folder-name",
        State::Blocked {
            reason: Some("approval".to_string()),
            tool: Some("a-tool-with-a-long-name".to_string()),
        },
        3,
    )];

    let shown = statusbar_detail_view(&[], &agents, now(), 40, home());

    assert_eq!(
        detail_lines(&shown),
        ["Needs you", "   3m  /srv/one-long-f…  waits for appr…"]
    );
}

#[test]
fn a_providers_account_too_wide_for_the_width_is_cut_in_its_heading() {
    let mut window = quota(
        "quota.5h",
        &[("used_percent", 54.0), ("resets_at_ms", resets_in(2))],
        1,
    );
    window.identity.subject = Subject::Account {
        provider: "anthropic".to_string(),
        account: "a-very-long-account-name@example.com".to_string(),
    };

    let shown = statusbar_detail_view(&[window], &[], now(), 30, home());

    assert_eq!(
        detail_lines(&shown),
        ["Claude  a-very-long-account-n…", "  54%  5h  resets in 2h"]
    );
}

#[test]
fn a_cut_detail_line_closes_every_colour_it_opens() {
    let agents = [agent(
        "/srv/a-very-long-folder-name-for-the-project",
        State::Done,
        3,
    )];

    let shown = statusbar_detail_view(&[], &agents, now(), 30, home());
    let line = shown.lines().last().unwrap_or_default();

    assert!(line.contains("…\u{1b}[0m"), "{line:?}");
    assert_eq!(
        line.matches("\u{1b}[38;2;").count(),
        line.matches("\u{1b}[0m").count(),
        "{line:?}"
    );
}

#[test]
fn a_providers_account_with_no_room_beside_its_name_is_cut_to_an_ellipsis() {
    let window = quota(
        "quota.5h",
        &[("used_percent", 54.0), ("resets_at_ms", resets_in(2))],
        1,
    );

    let shown = statusbar_detail_view(&[window], &[], now(), 8, home());

    assert_eq!(detail_lines(&shown)[0], "Claude  …");
}

#[test]
fn an_agent_whose_folder_was_not_reported_is_shown_by_its_session() {
    let agents = [Agent::new(
        "omp".to_string(),
        "01a2".to_string(),
        State::Done,
        now() - 3 * MINUTE,
    )];

    let shown = statusbar_detail_view(&[], &agents, now(), 120, home());

    assert_eq!(detail_lines(&shown), ["Done", "   3m  01a2  finished"]);
}
