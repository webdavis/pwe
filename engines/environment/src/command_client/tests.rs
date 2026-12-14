use super::CommandEnvironmentClient;
use crate::{CommandRunner, EnvironmentClient, FailureKind, SourceFailure};
use std::cell::RefCell;

struct RunnerSpy {
    runs: RefCell<Vec<Vec<String>>>,
    answer: Result<String, SourceFailure>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        let words = words.iter().map(|word| word.to_string()).collect();
        self.runs.borrow_mut().push(words);
        self.answer.clone()
    }
}

fn runner_answering(answer: Result<&str, &str>) -> RunnerSpy {
    RunnerSpy {
        runs: RefCell::new(vec![]),
        answer: answer.map(str::to_string).map_err(|message| SourceFailure {
            kind: FailureKind::Refused,
            message: message.to_string(),
        }),
    }
}

fn make_sut(runner: &RunnerSpy) -> CommandEnvironmentClient<'_> {
    CommandEnvironmentClient {
        runner,
        command: &["git", "status"],
    }
}

#[test]
fn fetch_runs_its_command_once() {
    let runner = runner_answering(Ok(""));
    let sut = make_sut(&runner);

    let _ = sut.fetch();

    assert_eq!(*runner.runs.borrow(), vec![vec!["git", "status"]]);
}

#[test]
fn fetch_returns_what_its_command_printed() {
    let runner = runner_answering(Ok("main\n"));
    let sut = make_sut(&runner);

    assert_eq!(sut.fetch(), Ok("main\n".to_string()));
}

#[test]
fn fetch_returns_the_failure_of_its_command() {
    let runner = runner_answering(Err("git: not a repository"));
    let sut = make_sut(&runner);

    assert_eq!(
        sut.fetch(),
        Err(SourceFailure {
            kind: FailureKind::Refused,
            message: "git: not a repository".to_string()
        })
    );
}
