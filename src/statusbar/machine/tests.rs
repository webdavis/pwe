use super::{cpu, disk, ram, swap};
use crate::statusbar::plain::plain;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

const GIGABYTE: f64 = 1_073_741_824.0;

fn machine(key: &str, pieces: &[(&str, f64)]) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Pieces(
            pieces
                .iter()
                .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
                .collect(),
        ),
        observed: SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500),
        since: None,
    }
}

#[test]
fn the_ram_badge_shows_the_memory_used_of_the_total_with_its_meter() {
    let facts = [machine(
        "machine.memory",
        &[
            ("total_bytes", 32.0 * GIGABYTE),
            ("used_bytes", 20.0 * GIGABYTE),
        ],
    )];

    let shown = ram(&facts).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" RAM ━━━━━━ 20/32G "));
}

#[test]
fn the_swap_badge_shows_the_swap_used() {
    let facts = [machine(
        "machine.swap",
        &[("total_bytes", 2.0 * GIGABYTE), ("used_bytes", GIGABYTE)],
    )];

    let shown = swap(&facts).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" Swap 1G "));
}

#[test]
fn swap_under_a_gigabyte_reads_in_megabytes() {
    let facts = [machine(
        "machine.swap",
        &[
            ("total_bytes", 2.0 * GIGABYTE),
            ("used_bytes", 300.0 * 1_048_576.0),
        ],
    )];

    let shown = swap(&facts).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" Swap 300M "));
}

#[test]
fn an_unknown_swap_reads_a_muted_question_mark() {
    let painted = swap(&[]).map(|badge| badge.paint());

    assert!(
        painted
            .as_deref()
            .is_some_and(|painted| plain(painted) == " Swap ? "
                && painted.contains("\u{1b}[38;2;171;186;208m?")),
        "{painted:?}"
    );
}

#[test]
fn the_disk_badge_shows_the_share_used_with_its_meter() {
    let facts = [machine(
        "machine.storage",
        &[
            ("total_bytes", 1_000.0 * GIGABYTE),
            ("available_bytes", 380.0 * GIGABYTE),
            ("used_bytes", 620.0 * GIGABYTE),
        ],
    )];

    let shown = disk(&facts).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" Disk ━━━╸━━ 62% used "));
}

#[test]
fn a_disk_used_at_95_percent_or_more_is_marked_as_critical() {
    let facts = [machine(
        "machine.storage",
        &[
            ("total_bytes", 1_000.0 * GIGABYTE),
            ("used_bytes", 960.0 * GIGABYTE),
        ],
    )];

    let painted = disk(&facts).map(|badge| badge.paint());

    assert!(
        painted
            .as_deref()
            .is_some_and(|painted| painted.contains(concat!(
                "\u{1b}[38;2;255;137;156m━━━━━╸\u{1b}[38;2;89;108;134m ",
                "\u{1b}[38;2;255;137;156m\u{1b}[1m96%!!\u{1b}[22m"
            ))),
        "{painted:?}"
    );
}

#[test]
fn the_cpu_badge_shows_the_load_as_a_share_of_the_cores() {
    let facts = [machine(
        "machine.load",
        &[
            ("one_minute", 2.6),
            ("five_minutes", 1.0),
            ("fifteen_minutes", 1.0),
            ("cores", 10.0),
        ],
    )];

    let shown = cpu(&facts).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some(" CPU 26% "));
}
