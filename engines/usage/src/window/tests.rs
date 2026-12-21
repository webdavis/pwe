use crate::{Freshness, Reading, Severity, Window, reading};
use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

fn window(used_percent: f64, read: SystemTime) -> Window {
    Window {
        name: "5h".to_string(),
        used_percent,
        read,
        resets_at: Some(now() + 120 * MINUTE),
    }
}

#[test]
fn a_window_used_under_80_percent_and_read_a_quarter_of_an_hour_ago_is_normal_and_fresh() {
    let reading = reading(&window(79.9, now() - 15 * MINUTE), now());

    assert_eq!(
        reading,
        Reading {
            severity: Severity::Normal,
            freshness: Freshness::Fresh,
        }
    );
}

#[test]
fn a_window_used_at_80_percent_or_more_is_a_warning() {
    let reading = reading(&window(80.0, now() - MINUTE), now());

    assert_eq!(reading.severity, Severity::Warning);
}

#[test]
fn a_window_used_at_95_percent_or_more_is_critical() {
    let reading = reading(&window(95.0, now() - MINUTE), now());

    assert_eq!(reading.severity, Severity::Critical);
}

#[test]
fn a_window_not_read_for_more_than_a_quarter_of_an_hour_is_stale_with_its_age() {
    let read = now() - 15 * MINUTE - Duration::from_secs(1);

    let reading = reading(&window(54.0, read), now());

    assert_eq!(
        reading.freshness,
        Freshness::Stale {
            age: 15 * MINUTE + Duration::from_secs(1)
        }
    );
}

#[test]
fn a_window_whose_reset_time_has_come_is_stale_with_its_age() {
    let reset = Window {
        resets_at: Some(now()),
        ..window(54.0, now() - MINUTE)
    };

    let reading = reading(&reset, now());

    assert_eq!(reading.freshness, Freshness::Stale { age: MINUTE });
}
