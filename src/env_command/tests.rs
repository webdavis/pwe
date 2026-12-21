use super::EnvCommand;
use crate::command::Command;
use environment::{
    EnvironmentFact, EnvironmentInspector, FactHistory, FactIdentity, FactValue, FailureKind,
    Inspection, InspectionFailure, SavedFact, SourceFailure, Subject,
};
use std::cell::Cell;
use std::time::SystemTime;

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
        self.inspection.clone()
    }
}

struct HistorySpy {
    asked_since: Cell<Option<SystemTime>>,
    history: Result<Vec<SavedFact>, SourceFailure>,
}

impl FactHistory for HistorySpy {
    fn retrieve(&self, since: SystemTime) -> Result<Vec<SavedFact>, SourceFailure> {
        self.asked_since.set(Some(since));
        self.history.clone()
    }
}

fn history_of(history: Result<Vec<SavedFact>, SourceFailure>) -> HistorySpy {
    HistorySpy {
        asked_since: Cell::new(None),
        history,
    }
}

fn finding(facts: Vec<EnvironmentFact>, failures: &[&str]) -> InspectorStub {
    InspectorStub {
        inspection: Inspection {
            facts,
            failures: failures
                .iter()
                .map(|message| InspectionFailure {
                    identity: Some(FactIdentity {
                        subject: Subject::Folder {
                            path: "/work".to_string(),
                        },
                        key: "git.branch".to_string(),
                    }),
                    kind: FailureKind::Refused,
                    message: message.to_string(),
                })
                .collect(),
        },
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
fn list_prints_the_facts_its_inspector_found_as_one_line_of_json() {
    let inspector = finding(vec![branch()], &[]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.output, BRANCH_JSON);
    assert_eq!(answer.error, "");
    assert_eq!(answer.exit_code, 0);
}

#[test]
fn list_prints_each_failure_as_an_error_line_naming_its_fact_and_exits_1() {
    let inspector = finding(vec![], &["git: not found", "gh: no token"]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(
        answer.output,
        concat!(
            r#"{"version":1,"facts":[],"failures":["#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","kind":"refused","message":"git: not found"},"#,
            r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","kind":"refused","message":"gh: no token"}"#,
            r#"]}"#,
            "\n"
        )
    );
    assert_eq!(
        answer.error,
        "pwe: git.branch: git: not found\npwe: git.branch: gh: no token\n"
    );
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn list_prints_a_failure_without_its_control_characters() {
    let inspector = finding(vec![], &["git: \u{1b}[2Jgone"]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.error, "pwe: git.branch: git: [2Jgone\n");
}

#[test]
fn words_env_does_not_have_are_left_to_the_caller() {
    let inspector = finding(vec![], &[]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    for words in [&[][..], &["list", "extra"], &["show"]] {
        assert_eq!(sut.run(words), None, "{words:?}");
    }
}

#[test]
fn list_without_an_output_format_is_a_usage_failure_that_names_the_one_there_is() {
    let inspector = finding(vec![branch()], &[]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["list"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(
        answer.error,
        "pwe: env list has no plain listing yet\nRun: pwe env list --output json\n"
    );
    assert_eq!(answer.exit_code, 2);
}

#[test]
fn list_prints_a_failure_that_names_no_fact_as_its_message_alone() {
    let inspector = InspectorStub {
        inspection: Inspection {
            facts: vec![],
            failures: vec![InspectionFailure {
                identity: None,
                kind: FailureKind::Unavailable,
                message: "saved facts: disk full".to_string(),
            }],
        },
    };
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["list", "--output", "json"]).unwrap();

    assert_eq!(answer.error, "pwe: saved facts: disk full\n");
}

#[test]
fn history_prints_every_saved_fact_since_the_beginning_as_one_line_of_json() {
    let inspector = finding(vec![], &[]);
    let history = history_of(Ok(vec![SavedFact {
        identity: branch().identity,
        value: FactValue::Text("main".to_string()),
        since: SystemTime::UNIX_EPOCH,
        observed: SystemTime::UNIX_EPOCH,
    }]));
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history,
    };

    let answer = sut.run(&["history", "--output", "json"]).unwrap();

    assert_eq!(history.asked_since.get(), Some(SystemTime::UNIX_EPOCH));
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
    let inspector = finding(vec![], &[]);
    let history = history_of(Err(SourceFailure {
        kind: FailureKind::Unavailable,
        message: "saved facts: \u{1b}[2Jgone".to_string(),
    }));
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history,
    };

    let answer = sut.run(&["history", "--output", "json"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(answer.error, "pwe: saved facts: [2Jgone\n");
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn history_without_an_output_format_is_a_usage_failure_that_names_the_one_there_is() {
    let inspector = finding(vec![], &[]);
    let sut = EnvCommand {
        inspector: &inspector,
        history: &history_of(Ok(vec![])),
    };

    let answer = sut.run(&["history"]).unwrap();

    assert_eq!(answer.output, "");
    assert_eq!(
        answer.error,
        "pwe: env history has no plain listing yet\nRun: pwe env history --output json\n"
    );
    assert_eq!(answer.exit_code, 2);
}
