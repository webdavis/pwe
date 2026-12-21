use crate::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject,
};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

fn map(lines: &str) -> Inspection {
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

fn pieces(named: &[(&str, &str)]) -> FactValue {
    FactValue::Pieces(
        named
            .iter()
            .map(|(name, piece)| (name.to_string(), text(piece)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn unusable(kind: &str, detail: &str, at_ms: u64) -> EnvironmentFact {
    fact(
        "01a2",
        "journal.unusable_usage_report",
        FactValue::Pieces(BTreeMap::from([
            ("kind".to_string(), text(kind)),
            ("detail".to_string(), text(detail)),
        ])),
        at_ms,
    )
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

fn account_fact(key: &str, value: FactValue, at_ms: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Account {
                provider: "anthropic".to_string(),
                account: "me@example.com".to_string(),
            },
            key: key.to_string(),
        },
        value,
        observed: SystemTime::UNIX_EPOCH + Duration::from_millis(at_ms),
        since: None,
    }
}

fn numbers(named: &[(&str, f64)]) -> FactValue {
    FactValue::Pieces(
        named
            .iter()
            .map(|(name, number)| (name.to_string(), FactValue::Number(*number)))
            .collect::<BTreeMap<_, _>>(),
    )
}

const USAGE: &str = concat!(
    r#""event":"usage","provider":"anthropic","account":"me@example.com","plan":"Max 20x","#,
    r#""windows":[{"id":"5h","used_percent":42,"duration_ms":18000000,"resets_at_ms":9000},"#,
    r#"{"id":"7d","tier":"fable","used_percent":5.5,"duration_ms":604800000}]"#
);

#[test]
fn a_usage_report_is_the_plan_and_each_window_of_an_account_with_a_provider() {
    let inspection = map(&line(1, 7_000, "01a2", USAGE));

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![
                account_fact("quota.plan", text("Max 20x"), 7_000),
                account_fact(
                    "quota.5h",
                    numbers(&[
                        ("used_percent", 42.0),
                        ("duration_ms", 18_000_000.0),
                        ("resets_at_ms", 9_000.0),
                    ]),
                    7_000
                ),
                account_fact(
                    "quota.7d.fable",
                    numbers(&[("used_percent", 5.5), ("duration_ms", 604_800_000.0)]),
                    7_000
                ),
            ],
            failures: vec![],
        }
    );
}

#[test]
fn a_usage_report_for_the_account_a_session_uses_says_so_about_the_session() {
    let inspection = map(&line(
        1,
        7_000,
        "01a2",
        r#""event":"usage","provider":"anthropic","account":"me@example.com","in_use":true,"windows":[]"#,
    ));

    assert_eq!(
        inspection.facts,
        vec![fact(
            "01a2",
            "agent.account",
            pieces(&[("account", "me@example.com"), ("provider", "anthropic")]),
            7_000
        )]
    );
}

#[test]
fn a_usage_report_it_cannot_read_is_an_unusable_usage_report() {
    for rest in [
        r#""event":"usage","account":"me@example.com","windows":[]"#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com""#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com","windows":[{"id":"5h"}]"#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com","windows":[{"used_percent":1}]"#,
    ] {
        let inspection = map(&line(1, 7_000, "01a2", rest));

        assert_eq!(
            inspection.facts,
            vec![unusable(
                "unreadable_usage",
                "unreadable usage report",
                7_000
            )],
            "{rest}"
        );
        assert_eq!(inspection.failures, vec![], "{rest}");
    }
}

#[test]
fn the_saved_example_usage_reports_map_to_the_saved_example_facts() {
    let inspection = map(include_str!(
        "../../../../../contract/omp-usage-events.jsonl"
    ));

    assert_eq!(
        format!(
            "{}\n",
            environment_json::encode(
                &inspection.facts,
                &inspection
                    .failures
                    .into_iter()
                    .map(|failure| Box::new(failure) as Box<dyn std::error::Error>)
                    .collect::<Vec<_>>()
            )
        ),
        include_str!("../../../../../contract/omp-usage-facts.json")
    );
}

#[test]
fn a_usage_report_the_harness_could_not_make_is_an_unusable_usage_report() {
    let inspection = map(&line(
        1,
        7_000,
        "01a2",
        r#""event":"report_failed","failed_event":"usage","error":"no account""#,
    ));

    assert_eq!(
        inspection.facts,
        vec![unusable(
            "report_failed",
            r#"omp session 01a2 could not report "usage": "no account""#,
            7_000
        )]
    );
}
