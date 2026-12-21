use super::AgentCommand;
use crate::command::{Answer, Command};
use agent::{Agent, State, UnknownReason};
use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn one_agent() -> (Vec<Agent>, Vec<String>) {
    (
        vec![{
            let mut agent = Agent::new(
                "omp".to_string(),
                "01a2".to_string(),
                State::Working,
                SystemTime::UNIX_EPOCH,
            );
            agent.folder = Some(PathBuf::from("/work"));
            agent
        }],
        vec![],
    )
}

fn epoch() -> SystemTime {
    SystemTime::UNIX_EPOCH
}

fn listing<'a>(list: &'a dyn Fn() -> (Vec<Agent>, Vec<String>)) -> AgentCommand<'a> {
    AgentCommand {
        list,
        history: &|_, _, _| (vec![], vec![]),
        current_time: &epoch,
        home: None,
    }
}

#[test]
fn list_shows_the_listing_it_is_handed() {
    let list = one_agent;
    let agents = listing(&list);
    let answer = agents.run(&["list"]).unwrap();
    assert!(answer.output.contains("/work"), "{answer:?}");
}

#[test]
fn list_with_output_json_prints_the_listing_as_versioned_json() {
    let list = one_agent;
    let agents = listing(&list);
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
    let agents = listing(&list);
    for words in [&[][..], &["list", "extra"], &["show"]] {
        assert_eq!(agents.run(words), None, "{words:?}");
    }
}

#[test]
fn answers_to_the_word_agent() {
    let list = one_agent;
    let agents = listing(&list);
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
    let agents = listing(&list);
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
    let agents = listing(&list);
    let answer = agents.run(&["list"]).unwrap();
    assert_eq!(answer.error, "pwe: codex: bad ]0;titlefile\n");
}

fn two_hours_in() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(7_200)
}

fn entry(state: State, second: u64) -> Agent {
    Agent::new(
        "omp".to_string(),
        "01a2".to_string(),
        state,
        SystemTime::UNIX_EPOCH + Duration::from_secs(second),
    )
}

#[test]
fn history_shows_each_state_of_the_session_oldest_first_with_its_age_and_detail() {
    let history = |session: &str, _: SystemTime, _: SystemTime| {
        let told = match session {
            "01a2" => vec![
                entry(State::Working, 0),
                entry(
                    State::Blocked {
                        reason: Some("approval".to_string()),
                        tool: Some("bash".to_string()),
                    },
                    7_110,
                ),
                entry(
                    State::Unknown {
                        reason: UnknownReason::ReportsMissing { first: 3, last: 4 },
                    },
                    7_170,
                ),
            ],
            _ => vec![],
        };
        (told, vec![])
    };
    let agents = AgentCommand {
        list: &one_agent,
        history: &history,
        current_time: &two_hours_in,
        home: None,
    };

    let answer = agents.run(&["history", "01a2"]).unwrap();

    assert_eq!(
        answer,
        Answer::success(
            concat!(
                "working  2h\n",
                "blocked  1m   waits for approval of bash\n",
                "unknown  30s  reports 3 to 4 were not received\n"
            )
            .to_string()
        )
    );
}

#[test]
fn history_of_a_session_nothing_reported_has_no_rows_and_says_so() {
    let agents = listing(&one_agent);

    let answer = agents.run(&["history", "01c3"]).unwrap();

    assert_eq!(
        answer,
        Answer {
            output: String::new(),
            error: "pwe: no reports from session 01c3\n".to_string(),
            exit_code: 1,
        }
    );
}

#[test]
fn history_hands_on_the_times_it_is_given_to_start_from_and_stop_at() {
    let asked = Cell::new(None);
    let history = |_: &str, since: SystemTime, until: SystemTime| {
        asked.set(Some((since, until)));
        one_agent()
    };
    let agents = AgentCommand {
        list: &one_agent,
        history: &history,
        current_time: &two_hours_in,
        home: None,
    };

    agents.run(&[
        "history",
        "01a2",
        "--since",
        "1970-01-01T00:10:00Z",
        "--until",
        "1h",
    ]);

    assert_eq!(
        asked.get(),
        Some((
            SystemTime::UNIX_EPOCH + Duration::from_secs(600),
            SystemTime::UNIX_EPOCH + Duration::from_secs(3_600)
        ))
    );
}

#[test]
fn history_with_a_time_it_cannot_read_is_a_usage_failure_that_names_the_ways_to_write_one() {
    let agents = listing(&one_agent);

    let answer = agents
        .run(&["history", "01a2", "--since", "yesterday"])
        .unwrap();

    assert_eq!(
        answer,
        Answer::usage_failure(
            concat!(
                "pwe: agent history cannot read \"yesterday\" as a time\n",
                "Write an exact time like 2026-12-19T14:00:00Z, ",
                "or how long ago like 30s, 10m, 3h, 2d or 1w\n"
            )
            .to_string()
        )
    );
}

#[test]
fn history_with_a_flag_it_does_not_have_is_left_to_the_caller() {
    let agents = listing(&one_agent);

    let answer = agents.run(&["history", "01a2", "--colour", "red"]);

    assert_eq!(answer, None);
}
