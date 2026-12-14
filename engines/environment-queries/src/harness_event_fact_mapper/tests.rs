use super::HarnessEventFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, InspectionFailure,
    Subject,
};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

fn map(lines: &str) -> Inspection {
    HarnessEventFactMapper::default().map(lines, SystemTime::UNIX_EPOCH)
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

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        message: message.to_string(),
    }
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

#[test]
fn a_session_that_started_is_live_with_an_idle_agent_in_its_folder_when_the_harness_saw_it() {
    let inspection = map(&line(
        1,
        5_000,
        "01a2",
        r#""event":"session_start","folder":"/work""#,
    ));

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![
                fact("01a2", "session.state", text("live"), 5_000),
                fact("01a2", "agent.state", text("idle"), 5_000),
                fact("01a2", "agent.folder", text("/work"), 5_000),
            ],
            failures: vec![],
        }
    );
}

#[test]
fn it_names_no_one_fact() {
    assert_eq!(HarnessEventFactMapper::default().names(), None);
}

#[test]
fn a_fact_is_about_the_session_of_the_harness_the_line_names() {
    let inspection = map(
        r#"{"version":1,"sequence":1,"at_ms":6000,"harness":"claude","session":"c9","event":"agent_start"}"#,
    );

    assert_eq!(
        inspection.facts,
        vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Session {
                    harness: "claude".to_string(),
                    session: "c9".to_string(),
                },
                key: "agent.state".to_string(),
            },
            value: text("working"),
            observed: SystemTime::UNIX_EPOCH + Duration::from_millis(6_000),
        }]
    );
}

#[test]
fn a_line_without_a_harness_is_reported_and_the_other_lines_are_still_read() {
    let lines = r#"{"version":1,"sequence":1,"at_ms":6000,"session":"01a2","event":"agent_start"}"#
        .to_string()
        + "\n"
        + &line(2, 6_100, "01a2", r#""event":"agent_end""#);

    let inspection = map(&lines);

    assert_eq!(
        inspection.facts,
        vec![fact("01a2", "agent.state", text("done"), 6_100)]
    );
    assert_eq!(
        inspection.failures,
        vec![failure(
            r#"journal: unreadable line: {"version":1,"sequence":1,"at_ms":6000,"session":"01a2","event":"agent_start"}"#
        )]
    );
}

#[test]
fn a_subagent_that_started_carries_its_name_and_the_session_that_started_it() {
    let inspection = map(&line(
        1,
        5_000,
        "01b7",
        r#""event":"session_start","folder":"/work","agent":"EnvFixes","parent":"01a2""#,
    ));

    assert_eq!(
        inspection.facts[3..],
        [
            fact("01b7", "agent.name", text("EnvFixes"), 5_000),
            fact("01b7", "agent.parent", text("01a2"), 5_000),
        ]
    );
}

#[test]
fn an_agent_is_working_while_it_runs_done_when_it_stops_and_its_session_ended_at_shutdown() {
    let lines = line(2, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(3, 7_000, "01a2", r#""event":"agent_end""#)
        + &line(4, 8_000, "01a2", r#""event":"session_shutdown""#);

    assert_eq!(
        map(&lines).facts,
        vec![
            fact("01a2", "agent.state", text("working"), 6_000),
            fact("01a2", "agent.state", text("done"), 7_000),
            fact("01a2", "session.state", text("ended"), 8_000),
        ]
    );
}

#[test]
fn a_tool_call_is_running_from_its_start_and_finished_or_failed_at_its_end() {
    let lines = line(
        2,
        6_000,
        "01a2",
        r#""event":"tool_execution_start","call":"toolu_1","tool":"bash","command":"git status""#,
    ) + &line(
        3,
        6_500,
        "01a2",
        r#""event":"tool_execution_end","call":"toolu_1","tool":"bash","failed":false"#,
    ) + &line(
        4,
        6_600,
        "01a2",
        r#""event":"tool_execution_start","call":"toolu_2","tool":"read""#,
    ) + &line(
        5,
        6_700,
        "01a2",
        r#""event":"tool_execution_end","call":"toolu_2","tool":"read","failed":true"#,
    );

    assert_eq!(
        map(&lines).facts,
        vec![
            fact(
                "01a2",
                "agent.tool_call",
                pieces(&[
                    ("call", "toolu_1"),
                    ("command", "git status"),
                    ("state", "running"),
                    ("tool", "bash"),
                ]),
                6_000
            ),
            fact(
                "01a2",
                "agent.tool_call",
                pieces(&[("call", "toolu_1"), ("state", "finished"), ("tool", "bash")]),
                6_500
            ),
            fact(
                "01a2",
                "agent.tool_call",
                pieces(&[("call", "toolu_2"), ("state", "running"), ("tool", "read")]),
                6_600
            ),
            fact(
                "01a2",
                "agent.tool_call",
                pieces(&[("call", "toolu_2"), ("state", "failed"), ("tool", "read")]),
                6_700
            ),
        ]
    );
}

#[test]
fn a_line_it_cannot_read_is_reported_and_the_other_lines_are_still_read() {
    let lines = "{\"version\":1,\"sequ\n".to_string()
        + &line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + "\n"
        + r#"{"version":1,"sequence":2,"at_ms":6100,"harness":"omp","event":"agent_end"}"#
        + "\n";

    let inspection = map(&lines);

    assert_eq!(
        inspection.facts,
        vec![fact("01a2", "agent.state", text("working"), 6_000)]
    );
    assert_eq!(
        inspection.failures,
        vec![
            failure(r#"journal: unreadable line: {"version":1,"sequ"#),
            failure(
                r#"journal: unreadable line: {"version":1,"sequence":2,"at_ms":6100,"harness":"omp","event":"agent_end"}"#
            ),
        ]
    );
}

#[test]
fn an_event_or_a_version_it_does_not_know_is_reported_by_name() {
    let lines = line(1, 6_000, "01a2", r#""event":"mode_change""#)
        + r#"{"version":2,"sequence":2,"at_ms":6100,"harness":"omp","session":"01a2","event":"agent_end"}"#
        + "\n";

    let inspection = map(&lines);

    assert_eq!(inspection.facts, vec![]);
    assert_eq!(
        inspection.failures,
        vec![
            failure("journal: unknown event \"mode_change\""),
            failure("journal: unknown version 2"),
        ]
    );
}

#[test]
fn an_event_the_harness_could_not_report_is_a_failure_naming_the_event_and_the_error() {
    let inspection = map(&line(
        1,
        6_000,
        "01a2",
        r#""event":"report_failed","failed_event":"tool_execution_start","error":"no tool call id""#,
    ));

    assert_eq!(inspection.facts, vec![]);
    assert_eq!(
        inspection.failures,
        vec![failure(
            r#"journal: omp session 01a2 could not report "tool_execution_start": "no tool call id""#
        )]
    );
}

#[test]
fn events_missing_from_a_session_are_reported_by_their_numbers() {
    let lines = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(7, 6_050, "01b7", r#""event":"agent_start""#)
        + &line(4, 6_100, "01a2", r#""event":"agent_end""#)
        + &line(5, 6_200, "01a2", r#""event":"agent_start""#);

    let inspection = map(&lines);

    assert_eq!(inspection.facts.len(), 4);
    assert_eq!(
        inspection.failures,
        vec![failure("journal: session 01a2 lost events 2 to 3")]
    );
}

#[test]
fn the_saved_example_events_map_to_the_saved_example_facts() {
    let inspection = map(include_str!("../../../../contract/omp-events.jsonl"));

    assert_eq!(
        format!("{}\n", environment_json::encode(&inspection)),
        include_str!("../../../../contract/omp-events-facts.json")
    );
}

#[test]
fn events_lost_between_two_reads_are_reported_by_their_numbers() {
    let mapper = HarnessEventFactMapper::default();
    mapper.map(
        &line(1, 6_000, "01a2", r#""event":"agent_start""#),
        SystemTime::UNIX_EPOCH,
    );

    let inspection = mapper.map(
        &line(3, 6_100, "01a2", r#""event":"agent_end""#),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(
        inspection.failures,
        vec![failure("journal: session 01a2 lost events 2 to 2")]
    );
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
    let inspection = map(&line(4, 7_000, "01a2", USAGE));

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
        4,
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
fn a_usage_report_it_cannot_read_is_reported_whole() {
    for rest in [
        r#""event":"usage","account":"me@example.com","windows":[]"#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com""#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com","windows":[{"id":"5h"}]"#,
        r#""event":"usage","provider":"anthropic","account":"me@example.com","windows":[{"used_percent":1}]"#,
    ] {
        let inspection = map(&line(4, 7_000, "01a2", rest));

        assert_eq!(inspection.facts, vec![], "{rest}");
        assert_eq!(
            inspection.failures,
            vec![failure("journal: unreadable usage report")],
            "{rest}"
        );
    }
}

#[test]
fn the_saved_example_usage_reports_map_to_the_saved_example_facts() {
    let inspection = map(include_str!("../../../../contract/omp-usage-events.jsonl"));

    assert_eq!(
        format!("{}\n", environment_json::encode(&inspection)),
        include_str!("../../../../contract/omp-usage-facts.json")
    );
}
