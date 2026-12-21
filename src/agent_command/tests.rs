use super::AgentCommand;
use crate::command::Command;
use agent::{Agent, State};
use std::path::PathBuf;
use std::time::SystemTime;

fn one_agent() -> (Vec<Agent>, Vec<String>) {
    (
        vec![{
            let mut agent = Agent::new(
                "omp".to_string(),
                "01a2".to_string(),
                SystemTime::UNIX_EPOCH,
            );
            agent.state = Some(State::Working);
            agent.folder = Some(PathBuf::from("/work"));
            agent
        }],
        vec![],
    )
}

fn epoch() -> SystemTime {
    SystemTime::UNIX_EPOCH
}

#[test]
fn list_shows_the_listing_it_is_handed() {
    let list = one_agent;
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    let answer = agents.run(&["list"]).unwrap();
    assert!(answer.output.contains("/work"), "{answer:?}");
}

#[test]
fn list_with_output_json_prints_the_listing_as_versioned_json() {
    let list = one_agent;
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    let answer = agents.run(&["list", "--output", "json"]).unwrap();
    let json: serde_json::Value = serde_json::from_str(&answer.output).unwrap();
    assert_eq!(
        (&json["version"], &json["agents"][0]["session"]),
        (&serde_json::json!(1), &serde_json::json!("01a2"))
    );
}

#[test]
fn words_agent_does_not_have_are_left_to_the_caller() {
    let list = one_agent;
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    for words in [&[][..], &["list", "extra"], &["show"]] {
        assert_eq!(agents.run(words), None, "{words:?}");
    }
}

#[test]
fn answers_to_the_word_agent() {
    let list = one_agent;
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    assert_eq!(agents.noun(), "agent");
}

#[test]
fn each_failure_is_an_error_line_and_the_agents_read_are_still_shown() {
    let list = || {
        (
            one_agent().0,
            vec![
                "saved facts: disk full".to_string(),
                "saved facts: locked".to_string(),
            ],
        )
    };
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    let answer = agents.run(&["list"]).unwrap();
    assert_eq!(answer.output, "working  0s  omp  /work  01a2\n");
    assert_eq!(
        answer.error,
        "pwe: saved facts: disk full\npwe: saved facts: locked\n"
    );
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn control_characters_in_a_failure_are_not_printed() {
    let list = || {
        (
            vec![],
            vec!["codex: bad \u{1b}]0;title\u{7}file".to_string()],
        )
    };
    let agents = AgentCommand {
        list: &list,
        current_time: &epoch,
        home: None,
    };
    let answer = agents.run(&["list"]).unwrap();
    assert_eq!(answer.error, "pwe: codex: bad ]0;titlefile\n");
}
