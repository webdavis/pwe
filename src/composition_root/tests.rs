use super::CompositionRoot;
use crate::command::Answer;
use environment::{Clock, CommandRunner, InspectionFailure, Pause, WatchLog};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

struct RunnerStub {
    answers: Mutex<HashMap<&'static str, Result<String, String>>>,
}

impl RunnerStub {
    fn answers(&self, program: &'static str, answer: Result<&str, &str>) {
        let answer = answer.map(str::to_string).map_err(str::to_string);
        self.answers.lock().unwrap().insert(program, answer);
    }
}

impl CommandRunner for RunnerStub {
    fn run(&self, words: &[&str]) -> Result<String, String> {
        self.answers
            .lock()
            .unwrap()
            .get(words[0])
            .cloned()
            .unwrap_or_else(|| Err(format!("{}: not installed", words[0])))
    }
}

struct ClockStub;

impl Clock for ClockStub {
    fn now(&self) -> SystemTime {
        now()
    }
}

struct LogSpy {
    written: Mutex<Vec<String>>,
}

impl WatchLog for LogSpy {
    fn record(&self, failures: &[InspectionFailure]) {
        self.written
            .lock()
            .unwrap()
            .extend(failures.iter().map(|failure| failure.message.clone()));
    }
}

struct TriggerThatNeverFires;

impl Pause for TriggerThatNeverFires {
    fn wait(&self) -> bool {
        false
    }
}

struct Outside {
    runner: RunnerStub,
    log: LogSpy,
    state: Option<PathBuf>,
}

impl Outside {
    fn new(test: &str) -> Self {
        let state = std::env::temp_dir().join(format!("pwe-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&state);
        Self {
            runner: RunnerStub {
                answers: Mutex::new(HashMap::new()),
            },
            log: LogSpy {
                written: Mutex::new(vec![]),
            },
            state: Some(state),
        }
    }

    fn run(&self, words: &[&str]) -> Answer {
        let arguments: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        CompositionRoot {
            runner: &self.runner,
            clock: &ClockStub,
            log: &self.log,
            interval_pause: &|_| Box::new(TriggerThatNeverFires),
            pwe: None,
            home: self.state.clone(),
            folder: "/work".to_string(),
        }
        .run(&arguments)
    }
}

impl Drop for Outside {
    fn drop(&mut self) {
        if let Some(state) = &self.state {
            let _ = std::fs::remove_dir_all(state);
        }
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

const BRANCH_MAIN: &str = concat!(
    r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","value":"main","#,
    r#""observed_ms":1765670500000}"#
);

#[test]
fn env_list_prints_what_this_machine_says_now_and_saves_it() {
    let outside = Outside::new("list-saves");
    outside.runner.answers("git", Ok("main\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);
    let history = outside.run(&["env", "history", "--output", "json"]);

    assert!(listed.output.contains(BRANCH_MAIN), "{}", listed.output);
    assert_eq!(
        history.output,
        concat!(
            r#"{"version":1,"history":[{"subject":{"type":"folder","path":"/work"},"#,
            r#""key":"git.branch","value":"main","since_ms":1765670500000,"#,
            r#""observed_ms":1765670500000}]}"#,
            "\n"
        )
    );
}

#[test]
fn env_list_shows_what_it_remembers_and_the_failure_when_a_source_fails() {
    let outside = Outside::new("list-falls-back");
    outside.runner.answers("git", Ok("main\n"));
    outside.run(&["env", "list", "--output", "json"]);
    outside.runner.answers("git", Err("git: not a repository"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed.output.contains(concat!(
            r#""key":"git.branch","value":"main","#,
            r#""observed_ms":1765670500000}"#
        )),
        "{}",
        listed.output
    );
    assert!(
        listed
            .output
            .contains(r#""key":"git.branch","message":"git: not a repository"}"#),
        "{}",
        listed.output
    );
    assert!(
        listed
            .error
            .contains("pwe: git.branch: git: not a repository\n"),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn env_list_still_shows_a_fact_it_could_not_save_and_says_so() {
    let mut outside = Outside::new("list-cannot-save");
    outside.state = None;
    outside.runner.answers("git", Ok("main\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(listed.output.contains(BRANCH_MAIN), "{}", listed.output);
    assert!(
        listed
            .error
            .contains("pwe: git.branch: not saved: saved facts: no folder to keep them in\n"),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn rex_get_config_prints_the_config_rex_loads() {
    let outside = Outside::new("rex-config");

    let config = outside.run(&["rex", "get", "config"]);

    assert!(
        config
            .output
            .ends_with(include_str!("../../rex/config.lua")),
        "{}",
        config.output
    );
    assert_eq!(config.exit_code, 0);
}

#[test]
fn agent_list_lists_no_agents_when_nothing_has_reported() {
    let outside = Outside::new("agents-none");

    let listed = outside.run(&["agent", "list"]);

    assert_eq!(listed, Answer::success(String::new()));
}

#[test]
fn service_run_records_until_stopped() {
    let outside = Outside::new("service-stops");

    let ran = outside.run(&["service", "run"]);

    assert_eq!(ran, Answer::success(String::new()));
}
