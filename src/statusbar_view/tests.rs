use super::statusbar_view;
use crate::statusbar::plain::plain;
use agent::{Agent, State};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject, to_milliseconds};
use std::time::{Duration, SystemTime};

const GIGABYTE: f64 = 1_073_741_824.0;
const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn fact(subject: Subject, key: &str, pieces: &[(&str, f64)]) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject,
            key: key.to_string(),
        },
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
                .collect(),
        ),
        observed: now() - MINUTE,
        since: None,
    }
}

fn account(provider: &str) -> Subject {
    Subject::Account {
        provider: provider.to_string(),
        account: "me@example.com".to_string(),
    }
}

fn resets_in(hours: u64) -> f64 {
    to_milliseconds(now() + Duration::from_secs(hours * 3_600 + 60)) as f64
}

#[test]
fn the_statusbar_shows_the_providers_and_counts_left_and_the_machine_right() {
    let facts = [
        fact(
            account("anthropic"),
            "quota.5h",
            &[("used_percent", 54.0), ("resets_at_ms", resets_in(2))],
        ),
        fact(
            account("openai-codex"),
            "quota.5h",
            &[("used_percent", 42.0), ("resets_at_ms", resets_in(3))],
        ),
        fact(
            Subject::Machine,
            "machine.memory",
            &[
                ("total_bytes", 32.0 * GIGABYTE),
                ("used_bytes", 20.0 * GIGABYTE),
            ],
        ),
        fact(
            Subject::Machine,
            "machine.swap",
            &[("used_bytes", GIGABYTE)],
        ),
        fact(
            Subject::Machine,
            "machine.storage",
            &[
                ("total_bytes", 100.0 * GIGABYTE),
                ("used_bytes", 62.0 * GIGABYTE),
            ],
        ),
        fact(
            Subject::Machine,
            "machine.load",
            &[("one_minute", 2.6), ("cores", 10.0)],
        ),
    ];
    let agents = [
        Agent::new(
            "omp".to_string(),
            "01a2".to_string(),
            State::Blocked {
                reason: None,
                tool: None,
            },
            now() - 14 * MINUTE,
        ),
        Agent::new(
            "omp".to_string(),
            "01b7".to_string(),
            State::Done,
            now() - 5 * MINUTE,
        ),
    ];
    let left = concat!(
        " Claude 5h ━━━━━━ 54% 2h  ",
        " Codex 5h ━━╸━━━ 42% 3h  ",
        " Needs-you 1 · 14m  ",
        " Done 1 "
    );
    let right = concat!(
        " RAM ━━━━━━ 20/32G  ",
        " Swap 1G  ",
        " Disk ━━━╸━━ 62% used  ",
        " CPU 26% "
    );
    let thread = "─".repeat(196 - left.chars().count() - right.chars().count() - 2);

    assert_eq!(
        plain(&statusbar_view(&facts, &agents, now(), 196)),
        format!("{left} {thread} {right}")
    );
}

#[test]
fn the_codex_badge_draws_its_label_in_codexs_colour() {
    let facts = [fact(
        account("openai-codex"),
        "quota.5h",
        &[("used_percent", 42.0), ("resets_at_ms", resets_in(3))],
    )];

    let painted = statusbar_view(&facts, &[], now(), 196);

    assert!(
        painted.contains("\u{1b}[38;2;25;195;125mCodex "),
        "{painted:?}"
    );
}
