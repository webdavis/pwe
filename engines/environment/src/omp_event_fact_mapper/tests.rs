use super::OmpEventFactMapper;
use crate::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject};
use std::time::{Duration, SystemTime};

fn map(lines: &str) -> Inspection {
    OmpEventFactMapper.map(lines, SystemTime::UNIX_EPOCH)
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

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

#[test]
fn a_session_that_started_is_idle_in_its_folder_when_the_harness_saw_it() {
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
                fact("01a2", "agent.state", text("idle"), 5_000),
                fact("01a2", "agent.folder", text("/work"), 5_000),
            ],
            failures: vec![],
        }
    );
}

#[test]
fn it_names_no_one_fact() {
    assert_eq!(OmpEventFactMapper.names(), None);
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
        inspection.facts[2..],
        [
            fact("01b7", "agent.name", text("EnvFixes"), 5_000),
            fact("01b7", "agent.parent", text("01a2"), 5_000),
        ]
    );
}

#[test]
fn an_agent_is_working_while_it_runs_idle_when_it_stops_and_ended_at_shutdown() {
    let lines = line(2, 6_000, "01a2", r#""event":"agent_start""#)
        + &line(3, 7_000, "01a2", r#""event":"agent_end""#)
        + &line(4, 8_000, "01a2", r#""event":"session_shutdown""#);

    assert_eq!(
        map(&lines).facts,
        vec![
            fact("01a2", "agent.state", text("working"), 6_000),
            fact("01a2", "agent.state", text("idle"), 7_000),
            fact("01a2", "agent.state", text("ended"), 8_000),
        ]
    );
}
