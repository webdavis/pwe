use super::HarnessEventEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, InspectionFailure, Subject,
    joined,
};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

fn map(lines: &str) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
    HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl")
        .unwrap()
        .map(lines, SystemTime::UNIX_EPOCH)
}

fn line(sequence: u64, at_ms: u64, session: &str, rest: &str) -> String {
    format!(
        r#"{{"version":1,"sequence":{sequence},"at_ms":{at_ms},"harness":"omp","session":"{session}",{rest}}}"#
    ) + "\n"
}

fn fact(session: &str, key: &str, value: FactValue, at_ms: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: session.to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(at_ms),
        since: None,
    }
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

#[test]
fn it_names_no_one_fact() {
    assert_eq!(
        HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl")
            .unwrap()
            .sole_identity(),
        None
    );
}

#[test]
fn a_fact_is_about_the_session_of_the_harness_the_line_names() {
    let inspection = map(
        r#"{"version":1,"sequence":1,"at_ms":6000,"harness":"claude","session":"c9","event":"agent_start"}"#,
    );

    assert_eq!(
        inspection,
        Ok(["agent.state", "agent.report"]
            .map(|key| EnvironmentFact {
                identity: FactIdentity {
                    subject: Subject::Session {
                        harness: "claude".to_string(),
                        session: "c9".to_string(),
                    },
                    key: key.to_string(),
                },
                value: match key {
                    "agent.state" => text("working"),
                    _ => report_of(1, &[("event", "agent_start")]),
                },
                observed: SystemTime::UNIX_EPOCH + Duration::from_millis(6_000),
                since: None,
            })
            .to_vec())
    );
}

fn report_of(number: u64, named: &[(&str, &str)]) -> FactValue {
    let mut reported: BTreeMap<String, FactValue> = named
        .iter()
        .map(|(name, piece)| (name.to_string(), text(piece)))
        .collect();
    reported.insert("report".to_string(), FactValue::Number(number as f64));
    FactValue::Pieces(reported)
}

fn report(number: u64, named: &[(&str, &str)], at_ms: u64) -> EnvironmentFact {
    fact("01a2", "agent.report", report_of(number, named), at_ms)
}

fn unusable(session: &str, kind: &str, detail: &str, at_ms: u64) -> EnvironmentFact {
    fact(
        session,
        "journal.unusable_report",
        FactValue::Pieces(BTreeMap::from([
            ("kind".to_string(), text(kind)),
            ("detail".to_string(), text(detail)),
        ])),
        at_ms,
    )
}

#[test]
fn a_line_without_a_harness_is_an_unusable_report_and_the_other_lines_are_still_read() {
    let lines = r#"{"version":1,"sequence":1,"at_ms":6000,"session":"01a2","event":"agent_start"}"#
        .to_string()
        + "\n"
        + &line(1, 6_100, "01a2", r#""event":"agent_end","outcome":"done""#);

    let inspection = map(&lines);

    assert_eq!(
        inspection,
        Ok(vec![
            unusable(
                "01a2",
                "unreadable_line",
                r#"unreadable line: {"version":1,"sequence":1,"at_ms":6000,"session":"01a2","event":"agent_start"}"#,
                6_100
            ),
            fact("01a2", "agent.state", text("done"), 6_100),
            report(1, &[("event", "agent_end"), ("outcome", "done")], 6_100),
        ])
    );
}

#[test]
fn a_report_in_a_version_it_does_not_know_is_a_fact_on_its_session_at_the_time_of_the_report() {
    let lines = r#"{"version":2,"sequence":1,"at_ms":6100,"harness":"omp","session":"01a2","event":"agent_end"}"#
        .to_string()
        + "\n";

    let inspection = map(&lines);

    assert_eq!(
        inspection,
        Ok(vec![unusable(
            "01a2",
            "unknown_version",
            "unknown version 2",
            6_100
        )])
    );
}

#[test]
fn a_report_the_harness_could_not_make_is_a_fact_naming_the_report_and_the_error() {
    let inspection = map(&line(
        1,
        6_000,
        "01a2",
        r#""event":"report_failed","failed_event":"tool_execution_start","error":"no tool call id""#,
    ));

    assert_eq!(
        inspection,
        Ok(vec![unusable(
            "01a2",
            "report_failed",
            r#"omp session 01a2 could not report "tool_execution_start": "no tool call id""#,
            6_000
        )])
    );
}

#[test]
fn a_start_time_the_harness_could_not_read_is_a_fact_naming_it_and_the_error() {
    let inspection = map(&line(
        1,
        6_000,
        "01a2",
        r#""event":"report_failed","failed_event":"session_start_process","error":"ps exited 1: no such process""#,
    ));

    assert_eq!(
        inspection,
        Ok(vec![unusable(
            "01a2",
            "report_failed",
            r#"omp session 01a2 could not report "session_start_process": "ps exited 1: no such process""#,
            6_000
        )])
    );
}

fn hole(session: &str, first: u64, last: u64, at_ms: u64) -> EnvironmentFact {
    fact(
        session,
        "journal.hole",
        FactValue::Pieces(BTreeMap::from([
            ("first".to_string(), FactValue::Number(first as f64)),
            ("last".to_string(), FactValue::Number(last as f64)),
            ("revealed_ms".to_string(), FactValue::Number(at_ms as f64)),
        ])),
        at_ms,
    )
}

#[test]
fn reports_missing_from_a_session_are_a_fact_on_it_from_when_the_next_report_revealed_them() {
    let lines = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(4, 6_100, "01a2", r#""event":"agent_end","outcome":"done""#)
        + &line(5, 6_200, "01a2", r#""event":"agent_start""#);

    let inspection = map(&lines);

    assert_eq!(
        inspection,
        Ok(vec![
            fact("01a2", "agent.state", text("working"), 6_000),
            report(1, &[("event", "agent_start")], 6_000),
            hole("01a2", 2, 3, 6_100),
            fact("01a2", "agent.state", text("done"), 6_100),
            report(4, &[("event", "agent_end"), ("outcome", "done")], 6_100),
            fact("01a2", "agent.state", text("working"), 6_200),
            report(5, &[("event", "agent_start")], 6_200),
        ])
    );
}

#[test]
fn reports_missing_between_two_reads_are_a_fact_too() {
    let mapper = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    let _ = mapper.map(
        &line(1, 6_000, "01a2", r#""event":"agent_start""#),
        SystemTime::UNIX_EPOCH,
    );

    let inspection = mapper.map(
        &line(3, 6_100, "01a2", r#""event":"agent_end","outcome":"done""#),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(
        inspection.map(|facts| facts[0].clone()),
        Ok(hole("01a2", 2, 2, 6_100))
    );
}

#[test]
fn what_harnesses_report_is_about_sessions_and_accounts() {
    let reports = HarnessEventEnvironmentFactMapper::reports;

    assert!(reports(&Subject::Account {
        provider: "anthropic".to_string(),
        account: "me@example.com".to_string(),
    }));
    assert!(reports(&Subject::Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
    }));
    assert!(!reports(&Subject::Folder {
        path: "/work".to_string(),
    }));
    assert!(!reports(&Subject::Machine));
}

#[test]
fn an_agent_waiting_on_the_user_twice_at_once_is_blocked_until_both_waits_end() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_1","tool":"bash""#,
    ) + &line(
        2,
        6_100,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_2","tool":"bash""#,
    ) + &line(
        3,
        6_200,
        "01a2",
        r#""event":"user_wait_end","reason":"approval","call":"toolu_1","tool":"bash""#,
    ) + &line(
        4,
        6_300,
        "01a2",
        r#""event":"user_wait_end","reason":"approval","call":"toolu_2","tool":"bash""#,
    );

    assert_eq!(
        map(&lines).unwrap().last(),
        Some(&fact("01a2", "agent.state", text("working"), 6_300))
    );
}

#[test]
fn when_the_newest_of_two_waits_ends_the_agent_is_waiting_for_the_other() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_1","tool":"bash""#,
    ) + &line(
        2,
        6_100,
        "01a2",
        r#""event":"user_wait_start","reason":"question","call":"toolu_2","tool":"ask""#,
    ) + &line(
        3,
        6_200,
        "01a2",
        r#""event":"user_wait_end","reason":"question","call":"toolu_2","tool":"ask""#,
    );

    assert_eq!(
        map(&lines).unwrap().last(),
        Some(&fact(
            "01a2",
            "agent.wait",
            FactValue::Pieces(
                [
                    ("call", "toolu_1"),
                    ("reason", "approval"),
                    ("tool", "bash")
                ]
                .map(|(name, piece)| (name.to_string(), text(piece)))
                .into()
            ),
            6_200
        ))
    );
}

#[test]
fn a_wait_left_open_when_the_agent_ended_does_not_keep_its_next_run_blocked() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_1","tool":"bash""#,
    ) + &line(
        2,
        6_100,
        "01a2",
        r#""event":"agent_end","outcome":"aborted""#,
    ) + &line(3, 6_200, "01a2", r#""event":"agent_start""#)
        + &line(
            4,
            6_300,
            "01a2",
            r#""event":"user_wait_start","reason":"plan_review""#,
        )
        + &line(
            5,
            6_400,
            "01a2",
            r#""event":"user_wait_end","reason":"plan_review""#,
        );

    assert_eq!(
        map(&lines).unwrap().last(),
        Some(&fact("01a2", "agent.state", text("working"), 6_400))
    );
}

#[test]
fn a_session_whose_first_report_is_not_numbered_1_is_missing_the_reports_before_it() {
    let inspection = map(&line(3, 6_000, "01a2", r#""event":"agent_start""#));

    assert_eq!(
        inspection,
        Ok(vec![
            hole("01a2", 1, 2, 6_000),
            fact("01a2", "agent.state", text("working"), 6_000),
            report(3, &[("event", "agent_start")], 6_000),
        ])
    );
}

#[test]
fn a_number_no_higher_than_the_last_means_the_count_began_again_at_1() {
    let began_again = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(2, 6_100, "01a2", r#""event":"agent_start""#)
        + &line(1, 6_200, "01a2", r#""event":"agent_start""#)
        + &line(2, 6_300, "01a2", r#""event":"agent_start""#);
    let began_again_without_its_first = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(2, 6_100, "01a2", r#""event":"agent_start""#)
        + &line(2, 6_200, "01a2", r#""event":"agent_start""#);

    let holes = |lines: &str| -> Vec<EnvironmentFact> {
        map(lines)
            .into_iter()
            .flatten()
            .filter(|fact| fact.identity.key == "journal.hole")
            .collect()
    };

    assert_eq!(holes(&began_again), vec![]);
    assert_eq!(
        holes(&began_again_without_its_first),
        vec![hole("01a2", 1, 1, 6_200)]
    );
}

#[test]
fn a_report_of_an_event_it_does_not_know_is_an_unusable_report_naming_the_event() {
    let inspection = map(&line(1, 6_000, "01a2", r#""event":"mode_change""#));

    assert_eq!(
        inspection,
        Ok(vec![unusable(
            "01a2",
            "unknown_event",
            "unknown event \"mode_change\"",
            6_000
        )])
    );
}

#[test]
fn a_line_it_cannot_read_is_an_unusable_report_on_its_journals_session_just_after_the_report_before()
 {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    let lines = line(1, 6_000, "01a2", r#""event":"agent_start""#) + "{\"version\":1,\"sequ\n";

    let inspection = sut.map(&lines, SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Ok(vec![
            fact("01a2", "agent.state", text("working"), 6_000),
            report(1, &[("event", "agent_start")], 6_000),
            unusable(
                "01a2",
                "unreadable_line",
                r#"unreadable line: {"version":1,"sequ"#,
                6_001
            ),
        ])
    );
}

#[test]
fn a_line_it_cannot_read_before_any_report_takes_the_time_of_the_report_after_it() {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    let lines =
        "{\"version\":1,\"sequ\n".to_string() + &line(1, 6_000, "01a2", r#""event":"agent_start""#);

    let inspection = sut.map(&lines, SystemTime::UNIX_EPOCH);

    assert_eq!(
        inspection,
        Ok(vec![
            unusable(
                "01a2",
                "unreadable_line",
                r#"unreadable line: {"version":1,"sequ"#,
                6_000
            ),
            fact("01a2", "agent.state", text("working"), 6_000),
            report(1, &[("event", "agent_start")], 6_000),
        ])
    );
}

#[test]
fn a_line_it_cannot_read_with_no_report_around_it_takes_the_time_it_was_read() {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();

    let inspection = sut.map(
        "{\"version\":1,\"sequ\n",
        SystemTime::UNIX_EPOCH + Duration::from_millis(9_000),
    );

    assert_eq!(
        inspection,
        Ok(vec![unusable(
            "01a2",
            "unreadable_line",
            r#"unreadable line: {"version":1,"sequ"#,
            9_000
        )])
    );
}

#[test]
fn it_says_the_number_of_the_last_report_it_read_from_its_journal() {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    let before = sut.last_report();
    let _ = sut.map(
        &(line(1, 6_000, "01a2", r#""event":"agent_start""#)
            + &line(2, 6_100, "01a2", r#""event":"agent_start""#)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(before, None);
    assert_eq!(sut.last_report(), Some(2));
}

#[test]
fn told_the_last_report_already_read_it_expects_the_one_after_it() {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    sut.continue_after(Some(1));

    let inspection = sut.map(
        &line(3, 6_100, "01a2", r#""event":"agent_start""#),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(inspection.unwrap()[0], hole("01a2", 2, 2, 6_100));
}

#[test]
fn told_no_report_was_read_it_forgets_the_last_one() {
    let sut = HarnessEventEnvironmentFactMapper::of_journal("omp-01a2.jsonl").unwrap();
    let _ = sut.map(
        &line(1, 6_000, "01a2", r#""event":"agent_start""#),
        SystemTime::UNIX_EPOCH,
    );

    sut.continue_after(None);

    assert_eq!(sut.last_report(), None);
}

#[test]
fn a_file_not_named_for_a_session_has_no_mapper_and_is_a_failure_naming_it() {
    let failure = HarnessEventEnvironmentFactMapper::of_journal("/journal/notes.txt")
        .err()
        .map(|failure| failure.to_string());

    assert_eq!(
        failure.as_deref(),
        Some("/journal/notes.txt: not named for a session")
    );
}

#[test]
fn a_hole_says_when_it_was_revealed_so_the_same_numbers_missing_twice_are_two_values() {
    let lines = line(2, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(2, 7_000, "01a2", r#""event":"agent_start""#);

    let holes: Vec<EnvironmentFact> = map(&lines)
        .unwrap()
        .into_iter()
        .filter(|fact| fact.identity.key == "journal.hole")
        .collect();

    assert_eq!(
        holes,
        vec![hole("01a2", 1, 1, 6_000), hole("01a2", 1, 1, 7_000)]
    );
    assert_ne!(holes[0].value, holes[1].value);
}

fn newest(lines: &str, key: &str) -> Option<FactValue> {
    joined(vec![], &map(lines).unwrap())
        .into_iter()
        .find(|fact| fact.identity.key == key)
        .map(|fact| fact.value)
}

#[test]
fn a_session_that_ends_in_the_millisecond_it_starts_is_ended() {
    let lines = line(1, 6_000, "01a2", r#""event":"session_start""#)
        + &line(2, 6_000, "01a2", r#""event":"session_shutdown""#);

    assert_eq!(newest(&lines, "session.state"), Some(text("ended")));
}

#[test]
fn the_later_of_two_waits_begun_in_one_millisecond_is_the_wait() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_1","tool":"bash""#,
    ) + &line(
        2,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"question","call":"toolu_2","tool":"ask""#,
    );

    assert_eq!(
        newest(&lines, "agent.wait"),
        Some(FactValue::Pieces(
            [("call", "toolu_2"), ("reason", "question"), ("tool", "ask")]
                .map(|(name, piece)| (name.to_string(), text(piece)))
                .into()
        ))
    );
}

#[test]
fn the_later_of_two_errors_in_one_millisecond_is_the_error() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"agent_end","outcome":"error","error":"rate limited""#,
    ) + &line(
        2,
        6_000,
        "01a2",
        r#""event":"agent_end","outcome":"error","error":"overloaded""#,
    );

    assert_eq!(newest(&lines, "agent.error"), Some(text("overloaded")));
}

#[test]
fn the_later_of_two_holes_revealed_in_one_millisecond_is_the_hole() {
    let lines = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(3, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(5, 6_000, "01a2", r#""event":"agent_start""#);

    assert_eq!(
        newest(&lines, "journal.hole"),
        Some(hole("01a2", 4, 4, 6_000).value)
    );
}

#[test]
fn the_later_of_two_unusable_reports_in_one_millisecond_is_the_unusable_report() {
    let lines = line(1, 6_000, "01a2", r#""event":"mode_change""#)
        + &line(2, 6_000, "01a2", r#""event":"model_change""#);

    assert_eq!(
        newest(&lines, "journal.unusable_report"),
        Some(
            unusable(
                "01a2",
                "unknown_event",
                "unknown event \"model_change\"",
                6_000
            )
            .value
        )
    );
}

#[test]
fn the_later_of_two_unusable_usage_reports_in_one_millisecond_is_the_unusable_usage_report() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"report_failed","failed_event":"usage","error":"timed out""#,
    ) + &line(
        2,
        6_000,
        "01a2",
        r#""event":"report_failed","failed_event":"usage","error":"signed out""#,
    );

    assert_eq!(
        newest(&lines, "journal.unusable_usage_report"),
        Some(
            unusable(
                "01a2",
                "report_failed",
                r#"omp session 01a2 could not report "usage": "signed out""#,
                6_000
            )
            .value
        )
    );
}
