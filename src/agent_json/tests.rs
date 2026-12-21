use super::agent_json;
use agent::{Agent, State};
use environment::from_milliseconds;
use std::path::PathBuf;

fn agent(session: &str, since_ms: u64) -> Agent {
    Agent::new(
        "omp".to_string(),
        session.to_string(),
        from_milliseconds(since_ms),
    )
}

#[test]
fn a_listing_is_the_json_of_the_saved_example() {
    let mut subagent = agent("01b7", 1_765_670_402_600);
    subagent.folder = Some(PathBuf::from("/work"));
    subagent.state = Some(State::Blocked {
        reason: Some("approval".to_string()),
        tool: Some("bash".to_string()),
    });
    subagent.name = Some("EnvFixes".to_string());
    subagent.parent = Some("01a2".to_string());
    let mut failed = agent("01a2", 1_765_670_404_400);
    failed.folder = Some(PathBuf::from("/work"));
    failed.state = Some(State::Error {
        message: Some("529 \"overloaded\"".to_string()),
    });
    let unknown = agent("01c3", 1_765_670_300_000);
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
