use crate::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, InspectionFailure, Subject,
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

fn pieces(named: &[(&str, &str)]) -> FactValue {
    FactValue::Pieces(
        named
            .iter()
            .map(|(name, piece)| (name.to_string(), text(piece)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

fn unusable(kind: &str, detail: &str, at_ms: u64) -> EnvironmentFact {
    fact(
        "01a2",
        "journal.unusable_report",
        FactValue::Pieces(BTreeMap::from([
            ("kind".to_string(), text(kind)),
            ("detail".to_string(), text(detail)),
        ])),
        at_ms,
    )
}

fn report(number: u64, named: &[(&str, &str)], at_ms: u64) -> EnvironmentFact {
    let mut reported: BTreeMap<String, FactValue> = named
        .iter()
        .map(|(name, piece)| (name.to_string(), text(piece)))
        .collect();
    reported.insert("report".to_string(), FactValue::Number(number as f64));
    fact("01a2", "agent.report", FactValue::Pieces(reported), at_ms)
}

#[test]
fn each_report_on_an_agents_state_is_saved_as_it_came_with_its_number() {
    let lines = line(
        1,
        5_000,
        "01a2",
        r#""event":"session_start","folder":"/work""#,
    ) + &line(2, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(
            3,
            6_100,
            "01a2",
            r#""event":"user_wait_start","reason":"approval","call":"toolu_2","tool":"bash""#,
        )
        + &line(
            4,
            6_200,
            "01a2",
            r#""event":"user_wait_end","reason":"plan_review""#,
        )
        + &line(
            5,
            7_000,
            "01a2",
            r#""event":"agent_end","outcome":"error","error":"529 overloaded""#,
        );

    let reports: Vec<EnvironmentFact> = map(&lines)
        .unwrap()
        .into_iter()
        .filter(|fact| fact.identity.key == "agent.report")
        .collect();

    assert_eq!(
        reports,
        [
            report(1, &[("event", "session_start")], 5_000),
            report(2, &[("event", "agent_start")], 6_000),
            report(
                3,
                &[
                    ("event", "user_wait_start"),
                    ("reason", "approval"),
                    ("call", "toolu_2"),
                    ("tool", "bash"),
                ],
                6_100
            ),
            report(
                4,
                &[("event", "user_wait_end"), ("reason", "plan_review")],
                6_200
            ),
            report(
                5,
                &[
                    ("event", "agent_end"),
                    ("outcome", "error"),
                    ("error", "529 overloaded"),
                ],
                7_000
            ),
        ]
    );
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
        Ok(vec![
            fact("01a2", "session.state", text("live"), 5_000),
            fact("01a2", "agent.state", text("idle"), 5_000),
            report(1, &[("event", "session_start")], 5_000),
            fact("01a2", "agent.folder", text("/work"), 5_000),
        ])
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
        inspection.unwrap()[4..],
        [
            fact("01b7", "agent.name", text("EnvFixes"), 5_000),
            fact("01b7", "agent.parent", text("01a2"), 5_000),
        ]
    );
}

#[test]
fn a_session_that_started_saves_the_process_its_harness_runs_in() {
    let inspection = map(&line(
        1,
        5_000,
        "01a2",
        r#""event":"session_start","folder":"/work","process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}"#,
    ));

    assert_eq!(
        inspection.unwrap()[4..],
        [fact(
            "01a2",
            "session.process",
            FactValue::Pieces(BTreeMap::from([
                ("pid".to_string(), FactValue::Number(4242.0)),
                ("started".to_string(), text("Fri Dec 18 07:30:51 2026")),
            ])),
            5_000,
        )]
    );
}

#[test]
fn an_agent_is_working_while_it_runs_done_when_it_stops_and_its_session_ended_at_shutdown() {
    let lines = line(1, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(2, 7_000, "01a2", r#""event":"agent_end","outcome":"done""#)
        + &line(3, 8_000, "01a2", r#""event":"session_shutdown""#);

    assert_eq!(
        map(&lines),
        Ok(vec![
            fact("01a2", "agent.state", text("working"), 6_000),
            report(1, &[("event", "agent_start")], 6_000),
            fact("01a2", "agent.state", text("done"), 7_000),
            report(2, &[("event", "agent_end"), ("outcome", "done")], 7_000),
            fact("01a2", "session.state", text("ended"), 8_000),
        ])
    );
}

fn tool_call(number: u64, named: &[(&str, &str)], at_ms: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "agent.tool_call".to_string(),
        },
        ..report(number, named, at_ms)
    }
}

#[test]
fn a_tool_calls_start_and_end_are_saved_as_reported_with_their_numbers() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"tool_execution_start","call":"toolu_1","tool":"bash","command":"git status""#,
    ) + &line(
        2,
        6_500,
        "01a2",
        r#""event":"tool_execution_end","call":"toolu_1","tool":"bash","failed":false"#,
    ) + &line(
        3,
        6_600,
        "01a2",
        r#""event":"tool_execution_start","call":"toolu_2","tool":"read""#,
    ) + &line(
        4,
        6_700,
        "01a2",
        r#""event":"tool_execution_end","call":"toolu_2","tool":"read","failed":true"#,
    );

    assert_eq!(
        map(&lines),
        Ok(vec![
            tool_call(
                1,
                &[
                    ("event", "tool_execution_start"),
                    ("call", "toolu_1"),
                    ("tool", "bash"),
                    ("command", "git status"),
                ],
                6_000
            ),
            tool_call(
                2,
                &[
                    ("event", "tool_execution_end"),
                    ("call", "toolu_1"),
                    ("tool", "bash"),
                    ("failed", "false"),
                ],
                6_500
            ),
            tool_call(
                3,
                &[
                    ("event", "tool_execution_start"),
                    ("call", "toolu_2"),
                    ("tool", "read"),
                ],
                6_600
            ),
            tool_call(
                4,
                &[
                    ("event", "tool_execution_end"),
                    ("call", "toolu_2"),
                    ("tool", "read"),
                    ("failed", "true"),
                ],
                6_700
            ),
        ])
    );
}

#[test]
fn the_saved_example_events_map_to_the_saved_example_facts() {
    let inspection = map(include_str!("../../../../../contract/omp-events.jsonl"));

    assert_eq!(
        format!("{}\n", environment_json::encode(&inspection.unwrap(), &[])),
        include_str!("../../../../../contract/omp-events-facts.json")
    );
}

#[test]
fn an_agent_waiting_on_the_user_is_blocked_on_what_it_waits_for_from_when_the_wait_began() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"approval","call":"toolu_2","tool":"bash""#,
    ) + &line(
        2,
        6_100,
        "01a2",
        r#""event":"user_wait_start","reason":"plan_review""#,
    );

    assert_eq!(
        map(&lines),
        Ok(vec![
            fact("01a2", "agent.state", text("blocked"), 6_000),
            report(
                1,
                &[
                    ("event", "user_wait_start"),
                    ("reason", "approval"),
                    ("call", "toolu_2"),
                    ("tool", "bash"),
                ],
                6_000
            ),
            fact(
                "01a2",
                "agent.wait",
                pieces(&[
                    ("call", "toolu_2"),
                    ("reason", "approval"),
                    ("tool", "bash")
                ]),
                6_000
            ),
            fact("01a2", "agent.state", text("blocked"), 6_100),
            report(
                2,
                &[("event", "user_wait_start"), ("reason", "plan_review")],
                6_100
            ),
            fact(
                "01a2",
                "agent.wait",
                pieces(&[("reason", "plan_review")]),
                6_100
            ),
        ])
    );
}

#[test]
fn an_agent_is_working_again_when_its_wait_on_the_user_ends() {
    let lines = line(
        1,
        6_000,
        "01a2",
        r#""event":"user_wait_start","reason":"question","call":"toolu_3","tool":"ask""#,
    ) + &line(
        2,
        6_500,
        "01a2",
        r#""event":"user_wait_end","reason":"question","call":"toolu_3","tool":"ask""#,
    );

    assert_eq!(
        map(&lines).unwrap()[3..],
        [
            report(
                2,
                &[
                    ("event", "user_wait_end"),
                    ("reason", "question"),
                    ("call", "toolu_3"),
                    ("tool", "ask"),
                ],
                6_500
            ),
            fact("01a2", "agent.state", text("working"), 6_500)
        ]
    );
}

#[test]
fn an_agent_that_ended_in_an_error_is_in_error_with_the_error_it_gave() {
    let inspection = map(&line(
        1,
        7_000,
        "01a2",
        r#""event":"agent_end","outcome":"error","error":"529 overloaded""#,
    ));

    assert_eq!(
        inspection,
        Ok(vec![
            fact("01a2", "agent.state", text("error"), 7_000),
            report(
                1,
                &[
                    ("event", "agent_end"),
                    ("outcome", "error"),
                    ("error", "529 overloaded"),
                ],
                7_000
            ),
            fact("01a2", "agent.error", text("529 overloaded"), 7_000),
        ])
    );
}

#[test]
fn an_agent_whose_run_was_aborted_is_idle() {
    let inspection = map(&line(
        1,
        7_000,
        "01a2",
        r#""event":"agent_end","outcome":"aborted""#,
    ));

    assert_eq!(
        inspection,
        Ok(vec![
            fact("01a2", "agent.state", text("idle"), 7_000),
            report(1, &[("event", "agent_end"), ("outcome", "aborted")], 7_000),
        ])
    );
}

#[test]
fn an_agent_end_without_an_outcome_it_knows_is_an_unusable_report_naming_its_outcome() {
    let lines = line(1, 7_000, "01a2", r#""event":"agent_end""#)
        + &line(
            2,
            7_100,
            "01a2",
            r#""event":"agent_end","outcome":"paused""#,
        );

    let inspection = map(&lines);

    assert_eq!(
        inspection,
        Ok(vec![
            unusable(
                "unknown_outcome",
                "unknown outcome \"\" of agent_end",
                7_000
            ),
            unusable(
                "unknown_outcome",
                "unknown outcome \"paused\" of agent_end",
                7_100
            ),
        ])
    );
}
