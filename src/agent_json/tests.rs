use super::{agent_history_json, agent_json};
use agent::{Agent, State, UnknownReason};
use environment::from_milliseconds;
use std::path::PathBuf;

fn agent(session: &str, state: State, since_ms: u64) -> Agent {
    Agent::new(
        "omp".to_string(),
        session.to_string(),
        state,
        from_milliseconds(since_ms),
    )
}

#[test]
fn a_listing_is_the_json_of_the_saved_example() {
    let mut subagent = agent(
        "01b7",
        State::Blocked {
            reason: Some("approval".to_string()),
            tool: Some("bash".to_string()),
        },
        1_765_670_402_600,
    );
    subagent.folder = Some(PathBuf::from("/work"));
    subagent.name = Some("EnvFixes".to_string());
    subagent.parent = Some("01a2".to_string());
    let mut failed = agent(
        "01a2",
        State::Error {
            message: Some("529 \"overloaded\"".to_string()),
        },
        1_765_670_404_400,
    );
    failed.folder = Some(PathBuf::from("/work"));
    let unknown = agent(
        "01c3",
        State::Unknown {
            reason: UnknownReason::NothingSaid,
        },
        1_765_670_300_000,
    );
    assert_eq!(
        format!(
            "{}\n",
            agent_json(
                &[subagent, failed, unknown],
                &["saved facts: disk full".to_string()]
            )
        ),
        include_str!("../../contract/agent-list.json")
    );
}

#[test]
fn a_story_is_the_json_of_the_saved_example() {
    let story = [
        agent("01a2", State::Working, 1_765_670_401_000),
        agent(
            "01a2",
            State::Blocked {
                reason: Some("approval".to_string()),
                tool: Some("bash".to_string()),
            },
            1_765_670_402_600,
        ),
        agent(
            "01a2",
            State::Error {
                message: Some("529 overloaded".to_string()),
            },
            1_765_670_404_400,
        ),
        agent(
            "01a2",
            State::Unknown {
                reason: UnknownReason::ReportsMissing {
                    first: 16,
                    last: 16,
                },
            },
            1_765_670_404_600,
        ),
        agent("01a2", State::Ended, 1_765_670_405_000),
    ];
    assert_eq!(
        format!("{}\n", agent_history_json("01a2", &story, &[])),
        include_str!("../../contract/agent-history.json")
    );
}
