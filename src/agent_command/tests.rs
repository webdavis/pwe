use super::AgentCommand;
use crate::command::Command;
use agent::{Agent, Listing, State};
use std::path::PathBuf;
use std::time::SystemTime;

fn one_agent() -> Listing {
    Listing {
        agents: vec![{
            let mut agent = Agent::new(
                "omp".to_string(),
                "01a2".to_string(),
                SystemTime::UNIX_EPOCH,
            );
            agent.state = Some(State::Working);
            agent.folder = Some(PathBuf::from("/work"));
            agent
        }],
        failures: vec![],
        now: SystemTime::UNIX_EPOCH,
    }
}

#[test]
fn list_shows_the_listing_it_is_handed() {
    let list = one_agent;
    let agents = AgentCommand {
        list: &list,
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
        home: None,
    };
    assert_eq!(agents.noun(), "agent");
}
