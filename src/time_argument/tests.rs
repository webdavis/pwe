use super::time_argument;
use std::time::{Duration, SystemTime};

#[test]
fn text_that_is_not_a_moment_on_the_calendar_is_not_read() {
    for text in [
        "",
        "soon",
        "2026-12-19",
        "2026-12-19 14:00:00Z",
        "2026-12-19T14:00:00",
        "2026-12-19T14:00:00Zjunk",
        "+026-12-19T14:00:00Z",
        "2026-13-19T14:00:00Z",
        "2026-00-19T14:00:00Z",
        "2026-12-00T14:00:00Z",
        "2026-04-31T14:00:00Z",
        "2026-02-29T14:00:00Z",
        "2026-12-19T24:00:00Z",
        "2026-12-19T14:60:00Z",
        "2026-12-19T14:00:60Z",
        "1969-12-31T23:59:59Z",
    ] {
        assert_eq!(time_argument(text, SystemTime::UNIX_EPOCH), None, "{text}");
    }
}

#[test]
fn the_last_day_of_february_in_a_leap_year_is_read() {
    assert_eq!(
        time_argument("2024-02-29T23:59:59Z", SystemTime::UNIX_EPOCH),
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_709_251_199))
    );
}

#[test]
fn text_that_is_not_a_count_and_a_unit_is_not_read() {
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);

    for text in [
        "5",
        "m",
        "5x",
        "+5m",
        "-5m",
        "5 m",
        "5mm",
        "1.5h",
        "5é",
        "é",
        "99999999999999999999w",
        "18446744073709551615w",
    ] {
        assert_eq!(time_argument(text, now), None, "{text}");
    }
}
