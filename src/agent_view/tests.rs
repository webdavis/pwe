use super::{agent_history_view, agent_view};
use agent::{Agent, State, UnknownReason};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn ago(seconds: u64) -> SystemTime {
    now() - Duration::from_secs(seconds)
}

fn agent(harness: &str, folder: &str, state: State, since: SystemTime) -> Agent {
    let mut agent = Agent::new(harness.to_string(), "01a2".to_string(), state, since);
    agent.folder = Some(PathBuf::from(folder));
    agent
}

fn row_of(agent: Agent, home: Option<&Path>) -> String {
    agent_view(&[agent], now(), home)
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
        agent_view(&[waiting, working], now(), None),
        "blocked  3m  omp     /Users/me/pwe  01a2\n\
         working  5s  claude  /tmp/x         01a2\n"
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
    assert_eq!(row_of(odd, None), "working  1s  omp  /ab  01a2\n");
}

#[test]
fn no_agents_prints_nothing() {
    assert_eq!(agent_view(&[], now(), None), "");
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
fn an_agent_whose_state_pwe_cannot_tell_shows_why() {
    let unknown = agent(
        "omp",
        "/a",
        State::Unknown {
            reason: UnknownReason::ReportsMissing { first: 3, last: 4 },
        },
        ago(3 * 60 * 60),
    );
    assert_eq!(
        row_of(unknown, None),
        "unknown  3h  omp  /a  01a2  reports 3 to 4 were not received\n"
    );
}

fn unknown_row(reason: UnknownReason) -> String {
    row_of(agent("omp", "/a", State::Unknown { reason }, ago(60)), None)
}

#[test]
fn an_agent_whose_harness_did_not_say_its_process_shows_so() {
    assert_eq!(
        unknown_row(UnknownReason::ProcessUnreported),
        "unknown  1m  omp  /a  01a2  its harness did not say which process runs it\n"
    );
}

#[test]
fn an_agent_whose_reported_process_pwe_cannot_understand_shows_so() {
    assert_eq!(
        unknown_row(UnknownReason::ProcessUnreadable),
        "unknown  1m  omp  /a  01a2  pwe cannot understand which process its harness said runs it\n"
    );
}

#[test]
fn an_agent_that_reported_a_state_pwe_does_not_know_shows_the_state() {
    assert_eq!(
        unknown_row(UnknownReason::StateNotKnown {
            word: "retrying".to_string()
        }),
        "unknown  1m  omp  /a  01a2  reported a state pwe does not know: retrying\n"
    );
}

#[test]
fn an_agent_with_a_report_that_could_not_be_used_shows_why() {
    assert_eq!(
        unknown_row(UnknownReason::ReportUnusable {
            detail: "an event named retry".to_string()
        }),
        "unknown  1m  omp  /a  01a2  a report could not be used: an event named retry\n"
    );
}

#[test]
fn an_agent_whose_journal_cannot_be_read_shows_why() {
    assert_eq!(
        unknown_row(UnknownReason::JournalUnreadable {
            detail: "permission denied".to_string()
        }),
        "unknown  1m  omp  /a  01a2  its journal cannot be read: permission denied\n"
    );
}

#[test]
fn a_story_that_ended_shows_ended_with_its_age() {
    let story = [Agent::new(
        "omp".to_string(),
        "01a2".to_string(),
        State::Ended,
        ago(60),
    )];

    assert_eq!(agent_history_view(&story, now()), "ended  1m\n");
}
