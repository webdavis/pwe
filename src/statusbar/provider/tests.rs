use super::{CLAUDE, provider_badge};
use crate::statusbar::plain::plain;
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject, to_milliseconds};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3_600);
const DAY: Duration = Duration::from_secs(86_400);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn quota(account: &str, window: &str, used: f64, resets_in: Duration) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: "anthropic".to_string(),
                account: account.to_string(),
            },
            key: format!("quota.{window}"),
        },
        value: FactValue::Pieces(BTreeMap::from([
            ("used_percent".to_string(), FactValue::Number(used)),
            (
                "resets_at_ms".to_string(),
                FactValue::Number(to_milliseconds(now() + resets_in) as f64),
            ),
        ])),
        observed: now() - MINUTE,
        since: None,
    }
}

#[test]
fn a_provider_badge_shows_each_windows_meter_use_and_time_to_reset() {
    let facts = [
        quota("me@example.com", "5h", 54.0, 2 * HOUR + 10 * MINUTE),
        quota("me@example.com", "7d", 37.0, 4 * DAY + HOUR),
    ];

    let shown = provider_badge(&facts, &CLAUDE, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(
        shown.as_deref(),
        Some("Claude 5h ━━━━━━ 54% 2h  7d ━━━━━━ 37% 4d")
    );
}

#[test]
fn a_provider_badge_reads_the_account_its_quota_was_last_reported_for() {
    let mut earlier_5h = quota("old@example.com", "5h", 10.0, HOUR);
    earlier_5h.observed = now() - 2 * HOUR;
    let mut earlier_7d = quota("old@example.com", "7d", 20.0, DAY);
    earlier_7d.observed = now() - 2 * HOUR;
    let facts = [
        earlier_5h,
        earlier_7d,
        quota("me@example.com", "5h", 54.0, 2 * HOUR + 10 * MINUTE),
    ];

    let shown = provider_badge(&facts, &CLAUDE, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some("Claude 5h ━━━━━━ 54% 2h"));
}

#[test]
fn a_provider_badge_is_left_out_when_nothing_reported_its_quota() {
    assert!(provider_badge(&[], &CLAUDE, now()).is_none());
}

#[test]
fn a_window_not_reported_for_a_quarter_of_an_hour_reads_stale_with_its_age() {
    let mut weekly = quota("me@example.com", "7d", 37.0, 4 * DAY + HOUR);
    weekly.observed = now() - 20 * MINUTE;
    let facts = [
        quota("me@example.com", "5h", 54.0, 2 * HOUR + 10 * MINUTE),
        weekly,
    ];

    let shown = provider_badge(&facts, &CLAUDE, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(
        shown.as_deref(),
        Some("Claude 5h ━━━━━━ 54% 2h  7d stale 20m")
    );
}

#[test]
fn a_stale_windows_label_and_reading_are_muted() {
    let mut weekly = quota("me@example.com", "7d", 37.0, 4 * DAY + HOUR);
    weekly.observed = now() - 20 * MINUTE;
    let facts = [
        quota("me@example.com", "5h", 54.0, 2 * HOUR + 10 * MINUTE),
        weekly,
    ];

    let painted = provider_badge(&facts, &CLAUDE, now()).map(|badge| badge.paint());

    assert!(
        painted.as_deref().is_some_and(|painted| painted
            .contains("\u{1b}[38;2;171;186;208m7d \u{1b}[38;2;171;186;208mstale 20m")),
        "{painted:?}"
    );
}

#[test]
fn a_window_whose_reset_has_passed_reads_stale() {
    let facts = [quota("me@example.com", "5h", 98.0, 5 * MINUTE)];

    let shown =
        provider_badge(&facts, &CLAUDE, now() + 10 * MINUTE).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some("Claude 5h stale 11m"));
}

#[test]
fn a_window_used_at_80_percent_or_more_is_marked_as_a_warning() {
    let facts = [quota("me@example.com", "5h", 85.0, HOUR)];

    let painted = provider_badge(&facts, &CLAUDE, now()).map(|badge| badge.paint());

    assert!(
        painted
            .as_deref()
            .is_some_and(|painted| painted.contains(concat!(
                "\u{1b}[38;2;255;190;103m━━━━━\u{1b}[38;2;89;108;134m━ ",
                "\u{1b}[38;2;255;190;103m\u{1b}[1m85%!\u{1b}[22m"
            ))),
        "{painted:?}"
    );
}

#[test]
fn a_window_used_at_95_percent_or_more_is_marked_as_critical() {
    let facts = [quota("me@example.com", "5h", 96.0, HOUR)];

    let painted = provider_badge(&facts, &CLAUDE, now()).map(|badge| badge.paint());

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
fn the_claude_badge_draws_its_labels_and_strokes_in_claudes_colour() {
    let facts = [quota("me@example.com", "5h", 54.0, HOUR)];

    let painted = provider_badge(&facts, &CLAUDE, now()).map(|badge| badge.paint());

    assert!(
        painted
            .as_deref()
            .is_some_and(|painted| painted.contains(concat!(
                "\u{1b}[38;2;235;159;127mClaude ",
                "\u{1b}[38;2;235;159;127m5h ",
                "\u{1b}[38;2;235;159;127m━━━\u{1b}[38;2;89;108;134m━━━ "
            ))),
        "{painted:?}"
    );
}

#[test]
fn a_window_whose_use_is_not_a_number_is_left_out() {
    let mut weekly = quota("me@example.com", "7d", 37.0, 4 * DAY + HOUR);
    weekly.value = FactValue::Pieces(BTreeMap::from([(
        "used_percent".to_string(),
        FactValue::Text("37".to_string()),
    )]));
    let facts = [
        quota("me@example.com", "5h", 54.0, 2 * HOUR + 10 * MINUTE),
        weekly,
    ];

    let shown = provider_badge(&facts, &CLAUDE, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some("Claude 5h ━━━━━━ 54% 2h"));
}

#[test]
fn a_window_with_no_reset_time_shows_no_time_to_reset() {
    let mut window = quota("me@example.com", "5h", 54.0, HOUR);
    window.value = FactValue::Pieces(BTreeMap::from([(
        "used_percent".to_string(),
        FactValue::Number(54.0),
    )]));

    let shown = provider_badge(&[window], &CLAUDE, now()).map(|badge| plain(&badge.paint()));

    assert_eq!(shown.as_deref(), Some("Claude 5h ━━━━━━ 54%"));
}
