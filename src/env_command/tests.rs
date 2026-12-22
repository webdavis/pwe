use super::EnvCommand;
use crate::command::Command;
use environment::{
    EnvironmentFact, EnvironmentHistory, FactIdentity, FactValue, FailureKind, InspectionFailure,
    Subject,
};
use fact_gatherers::FactGatherer;
use std::cell::Cell;
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    facts: Vec<EnvironmentFact>,
    failing: Vec<String>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.facts.clone(),
            self.failing
                .iter()
                .map(|message| message.clone().into())
                .collect(),
        )
    }
}

struct HistorySpy {
    asked: Cell<Option<(SystemTime, SystemTime)>>,
    history: Result<Vec<EnvironmentFact>, InspectionFailure>,
}

impl EnvironmentHistory for HistorySpy {
    fn inspect_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.asked.set(Some((since, until)));
        self.history.clone()
    }

    fn inspect_history(
        &self,
        _identity: &FactIdentity,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        Ok(vec![])
    }
}

fn history_of(history: Result<Vec<EnvironmentFact>, InspectionFailure>) -> HistorySpy {
    HistorySpy {
        asked: Cell::new(None),
        history,
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000)
}

fn finding(facts: Vec<EnvironmentFact>, failures: &[&str]) -> GathererStub {
    GathererStub {
        facts,
        failing: failures.iter().map(|message| message.to_string()).collect(),
    }
}

static NOTHING: GathererStub = GathererStub {
    facts: Vec::new(),
    failing: Vec::new(),
};

fn env_command<'a>(
    list: &'a GathererStub,
    history: &'a HistorySpy,
    current_time: &'a dyn Fn() -> SystemTime,
) -> EnvCommand<'a> {
    EnvCommand {
        list,
        list_fetching_remote: &NOTHING,
        history,
        current_time,
    }
}

fn branch() -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: "git.branch".to_string(),
        },
        value: FactValue::Text("main".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

const BRANCH_JSON: &str = concat!(
    r#"{"version":1,"facts":[{"subject":{"type":"folder","path":"/work"},"key":"git.branch","value":"main","observed_ms":0}],"#,
    r#""failures":[]}"#,
    "\n"
);

#[test]
fn list_prints_the_facts_its_gatherer_gathered_as_one_line_of_json() {
    let gatherer = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.output, BRANCH_JSON);
    assert_eq!(answer.error, "");
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn list_fetching_remote_prints_what_the_gatherer_that_asks_github_now_gathered() {
    let saved = finding(vec![], &[]);
    let remote = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = EnvCommand {
        list: &saved,
        list_fetching_remote: &remote,
        history: &history,
        current_time: &now,
    };

    let answer = sut
        .run(&["list", "--fetch-remote", "--output", "json"])
        .unwrap();

    assert_eq!(answer.output, BRANCH_JSON);
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn list_with_r_prints_what_the_gatherer_that_asks_github_now_gathered() {
    let saved = finding(vec![], &[]);
    let remote = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = EnvCommand {
        list: &saved,
        list_fetching_remote: &remote,
        history: &history,
        current_time: &now,
    };

    let answer = sut.run(&["list", "-r", "--output", "json"]).unwrap();

    assert_eq!(answer.output, BRANCH_JSON);
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn list_fetching_remote_takes_the_flag_before_or_after_the_output_format() {
    let saved = finding(vec![], &[]);
    let remote = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = EnvCommand {
        list: &saved,
        list_fetching_remote: &remote,
        history: &history,
        current_time: &now,
    };

    for words in [
        ["list", "--fetch-remote", "--output", "json"],
        ["list", "--output", "json", "--fetch-remote"],
        ["list", "-r", "--output", "json"],
        ["list", "--output", "json", "-r"],
    ] {
        let answer = sut.run(&words);

        assert_eq!(
            answer.map(|answer| answer.output),
            Some(BRANCH_JSON.to_string()),
            "{words:?}"
        );
    }
}

#[test]
fn list_fetching_remote_without_an_output_format_is_the_usage_failure_list_is() {
    let gatherer = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    for words in [["list", "--fetch-remote"], ["list", "-r"]] {
        let answer = sut.run(&words);

        assert_eq!(answer, sut.run(&["list"]), "{words:?}");
    }
}

#[test]
fn list_prints_each_failure_as_its_message_and_as_an_error_line_and_exits_1() {
    let gatherer = finding(vec![], &["git: not found", "gh: no token"]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(
        answer.output,
        concat!(
            r#"{"version":1,"facts":[],"failures":["#,
            r#"{"message":"git: not found"},{"message":"gh: no token"}"#,
            r#"]}"#,
            "\n"
        )
    );
    assert_eq!(answer.error, "pwe: git: not found\npwe: gh: no token\n");
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn list_prints_a_failure_without_its_control_characters() {
    let gatherer = finding(vec![], &["git: \u{1b}[2Jgone"]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.error, "pwe: git: [2Jgone\n");
}

#[test]
fn words_env_does_not_have_are_left_to_the_caller() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    for words in [&[][..], &["list", "extra"], &["show"]] {
        assert_eq!(sut.run(words), None, "{words:?}");
    }
}

#[test]
fn list_without_an_output_format_is_a_usage_failure_that_names_the_one_there_is() {
    let gatherer = finding(vec![branch()], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["list"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(
        answer.error,
        "pwe: env list has no plain listing yet\nRun: pwe env list --output json\n"
    );
    assert_eq!(answer.exit_code, 2);
}

#[test]
fn history_prints_every_saved_fact_since_the_beginning_as_one_line_of_json() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![EnvironmentFact {
        since: Some(SystemTime::UNIX_EPOCH),
        ..branch()
    }]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["history", "--output", "json"]).unwrap();

    assert_eq!(history.asked.get(), Some((SystemTime::UNIX_EPOCH, now())));
    assert_eq!(
        answer.output,
        concat!(
            r#"{"version":1,"history":[{"subject":{"type":"folder","path":"/work"},"#,
            r#""key":"git.branch","value":"main","since_ms":0,"observed_ms":0}]}"#,
            "\n"
        )
    );
    assert_eq!(answer.error, "");
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn history_that_could_not_be_read_is_a_failure_without_control_characters() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Err(InspectionFailure {
        identity: None,
        kind: FailureKind::Unavailable,
        message: "saved facts: \u{1b}[2Jgone".to_string(),
    }));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["history", "--output", "json"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(answer.error, "pwe: saved facts: [2Jgone\n");
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn history_without_an_output_format_is_a_usage_failure_that_names_the_one_there_is() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut.run(&["history"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(
        answer.error,
        "pwe: env history has no plain listing yet\nRun: pwe env history --output json\n"
    );
    assert_eq!(answer.exit_code, 2);
}

#[test]
fn history_since_an_exact_time_asks_for_what_held_from_then_until_now() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let later = || SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    let sut = env_command(&gatherer, &history, &later);

    let answer = sut
        .run(&[
            "history",
            "--since",
            "2026-12-19T14:00:00Z",
            "--output",
            "json",
        ])
        .unwrap();

    assert_eq!(
        history.asked.get(),
        Some((
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_688_800),
            later()
        ))
    );
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn history_since_a_length_of_time_asks_for_what_held_from_that_long_before_now() {
    for (length, seconds) in [
        ("30s", 30),
        ("10m", 600),
        ("3h", 10_800),
        ("2d", 172_800),
        ("1w", 604_800),
    ] {
        let gatherer = finding(vec![], &[]);
        let history = history_of(Ok(vec![]));
        let later = || SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let sut = env_command(&gatherer, &history, &later);

        let answer = sut.run(&["history", "--since", length, "--output", "json"]);

        assert_eq!(
            history.asked.get(),
            Some((later() - Duration::from_secs(seconds), later())),
            "{length}"
        );
        assert_eq!(answer.map(|answer| answer.exit_code), Some(0), "{length}");
    }
}

#[test]
fn history_until_a_time_asks_for_what_held_up_to_then_wherever_the_time_is_written() {
    let day = Duration::from_secs(86_400);
    let later = || SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for (words, since, until) in [
        (
            vec!["history", "--until", "1d", "--output", "json"],
            SystemTime::UNIX_EPOCH,
            later() - day,
        ),
        (
            vec![
                "history", "--since", "2d", "--until", "1d", "--output", "json",
            ],
            later() - 2 * day,
            later() - day,
        ),
        (
            vec![
                "history", "--output", "json", "--until", "1d", "--since", "2d",
            ],
            later() - 2 * day,
            later() - day,
        ),
    ] {
        let gatherer = finding(vec![], &[]);
        let history = history_of(Ok(vec![]));
        let sut = env_command(&gatherer, &history, &later);

        let answer = sut.run(&words);

        assert_eq!(history.asked.get(), Some((since, until)), "{words:?}");
        assert_eq!(answer.map(|answer| answer.exit_code), Some(0), "{words:?}");
    }
}

#[test]
fn history_with_a_time_it_cannot_read_is_a_usage_failure_that_names_the_ways_to_write_one() {
    for flag in ["--since", "--until"] {
        let gatherer = finding(vec![], &[]);
        let history = history_of(Ok(vec![]));
        let sut = env_command(&gatherer, &history, &now);

        let answer = sut
            .run(&["history", flag, "\u{1b}[2Jsoon", "--output", "json"])
            .unwrap();

        assert_eq!(history.asked.get(), None, "{flag}");
        assert_eq!(answer.output, "", "{flag}");
        assert_eq!(
            answer.error,
            concat!(
                "pwe: env history cannot read \"[2Jsoon\" as a time\n",
                "Write an exact time like 2026-12-19T14:00:00Z, ",
                "or how long ago like 30s, 10m, 3h, 2d or 1w\n"
            ),
            "{flag}"
        );
        assert_eq!(answer.exit_code, 2, "{flag}");
    }
}

#[test]
fn usage_shows_that_history_takes_a_time_to_start_from_and_a_time_to_stop_at() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let usage = sut.usage();

    assert!(
        usage.contains("pwe env history [--since <time>] [--until <time>] --output json\n"),
        "{usage}"
    );
}

#[test]
fn usage_and_examples_show_that_list_can_ask_github_now() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let (usage, examples) = (sut.usage(), sut.examples());

    assert!(
        usage.contains("pwe env list --fetch-remote --output json\n"),
        "{usage}"
    );
    assert!(usage.contains("-r for short"), "{usage}");
    assert!(
        examples.contains("pwe env list --fetch-remote --output json\n"),
        "{examples}"
    );
}

#[test]
fn history_that_would_start_after_it_stops_is_a_usage_failure() {
    let gatherer = finding(vec![], &[]);
    let history = history_of(Ok(vec![]));
    let sut = env_command(&gatherer, &history, &now);

    let answer = sut
        .run(&[
            "history", "--since", "1m", "--until", "2m", "--output", "json",
        ])
        .unwrap();

    assert_eq!(history.asked.get(), None);
    assert_eq!(answer.output, "");
    assert_eq!(
        answer.error,
        "pwe: env history --since is later than --until\n"
    );
    assert_eq!(answer.exit_code, 2);
}
