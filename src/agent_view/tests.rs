use super::agent_view;
use crate::command::Answer;
use agent::{Agent, Listing, State};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn agent(harness: &str, folder: &str, state: State, since: SystemTime) -> Agent {
    let mut agent = Agent::new(harness.to_string(), "01a2".to_string(), since);
    agent.state = Some(state);
    agent.folder = Some(PathBuf::from(folder));
    agent
}

fn listing(agents: Vec<Agent>, failures: Vec<String>) -> Listing {
    Listing {
        agents,
        failures,
        now: now(),
    }
}

fn row_of(agent: Agent, home: Option<&Path>) -> String {
    agent_view(&listing(vec![agent], vec![]), home).output
}

#[test]
fn each_agent_is_a_row_with_its_columns_lined_up() {
    let waiting = agent(
        "omp",
        "/Users/me/pwe",
        State::Blocked {
            reason: None,
            tool: None,
        },
        ago(180),
    );
    let working = agent("claude", "/tmp/x", State::Working, ago(5));
    assert_eq!(
        agent_view(&listing(vec![waiting, working], vec![]), None),
        Answer::success(
            "blocked  3m  omp     /Users/me/pwe  01a2\n\
             working  5s  claude  /tmp/x         01a2\n"
                .to_string()
        )
    );
}

#[test]
fn each_state_is_shown_by_the_word_the_harness_facts_use() {
    for (state, word) in [
        (State::Idle, "idle"),
        (State::Working, "working"),
        (
            State::Blocked {
                reason: None,
                tool: None,
            },
            "blocked",
        ),
        (State::Done, "done"),
        (State::Error { message: None }, "error"),
    ] {
        assert_eq!(
            row_of(agent("omp", "/a", state, ago(1)), None),
            format!("{word}  1s  omp  /a  01a2\n")
        );
    }
}

#[test]
fn an_age_is_shown_in_its_largest_whole_unit() {
    for (seconds, shown) in [
        (59, "59s"),
        (60, "1m"),
        (3_599, "59m"),
        (3_600, "1h"),
        (86_399, "23h"),
        (86_400, "1d"),
    ] {
        assert_eq!(
            row_of(agent("omp", "/a", State::Working, ago(seconds)), None),
            format!("working  {shown}  omp  /a  01a2\n")
        );
    }
}

#[test]
fn a_folder_inside_home_starts_with_a_tilde() {
    let home = Some(Path::new("/Users/me"));
    for (folder, shown) in [
        ("/Users/me/pwe", "~/pwe"),
        ("/Users/me", "~"),
        ("/Users/meow", "/Users/meow"),
    ] {
        assert_eq!(
            row_of(agent("omp", folder, State::Working, ago(1)), home),
            format!("working  1s  omp  {shown}  01a2\n")
        );
    }
}

#[test]
fn control_characters_from_agent_programs_are_not_printed() {
    let odd = agent("omp", "/a\u{7}b", State::Working, ago(1));
    let answer = agent_view(
        &listing(
            vec![odd],
            vec!["codex: bad \u{1b}]0;title\u{7}file".to_string()],
        ),
        None,
    );
    assert_eq!(answer.output, "working  1s  omp  /ab  01a2\n");
    assert_eq!(answer.error, "pwe: codex: bad ]0;titlefile\n");
}

#[test]
fn no_agents_prints_nothing() {
    assert_eq!(
        agent_view(&listing(vec![], vec![]), None),
        Answer::success(String::new())
    );
}

#[test]
fn each_failure_is_an_error_line_and_the_agents_read_are_still_shown() {
    let answer = agent_view(
        &listing(
            vec![agent("omp", "/a", State::Working, ago(1))],
            vec![
                "saved facts: disk full".to_string(),
                "saved facts: locked".to_string(),
            ],
        ),
        None,
    );
    assert_eq!(answer.output, "working  1s  omp  /a  01a2\n");
    assert_eq!(
        answer.error,
        "pwe: saved facts: disk full\npwe: saved facts: locked\n"
    );
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn a_subagent_shows_its_name_and_the_session_that_started_it() {
    let mut subagent = agent("omp", "/a", State::Working, ago(1));
    subagent.session = "01b7".to_string();
    subagent.name = Some("EnvFixes".to_string());
    subagent.parent = Some("01a2".to_string());
    assert_eq!(
        row_of(subagent, None),
        "working  1s  omp  /a  01b7  EnvFixes, started by 01a2\n"
    );
}

#[test]
fn a_blocked_agent_shows_what_it_waits_for() {
    for (reason, tool, shown) in [
        (Some("approval"), Some("bash"), "waits for approval of bash"),
        (Some("plan_review"), None, "waits for plan_review"),
    ] {
        let blocked = State::Blocked {
            reason: reason.map(str::to_string),
            tool: tool.map(str::to_string),
        };
        assert_eq!(
            row_of(agent("omp", "/a", blocked, ago(1)), None),
            format!("blocked  1s  omp  /a  01a2  {shown}\n")
        );
    }
}

#[test]
fn an_agent_in_error_shows_the_error_without_its_control_characters() {
    let error = State::Error {
        message: Some("529 \u{1b}[31moverloaded".to_string()),
    };
    assert_eq!(
        row_of(agent("omp", "/a", error, ago(1)), None),
        "error  1s  omp  /a  01a2  529 [31moverloaded\n"
    );
}

#[test]
fn an_agent_whose_state_pwe_cannot_tell_shows_when_it_was_last_heard_from() {
    let mut unknown = agent("omp", "/a", State::Idle, ago(3 * 60 * 60));
    unknown.state = None;
    assert_eq!(
        row_of(unknown, None),
        "unknown  3h  omp  /a  01a2  last heard 3h ago\n"
    );
}
