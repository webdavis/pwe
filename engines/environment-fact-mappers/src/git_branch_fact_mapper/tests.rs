use super::GitBranchEnvironmentFactMapper;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentFactMapper, EnvironmentInspector,
    ExternalEnvironmentInspector, FactIdentity, FactValue, FailureKind, InspectionFailure,
    SourceFailure, Subject,
};
use std::cell::Cell;
use std::io;
use std::time::{Duration, SystemTime};

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn folder() -> Subject {
    Subject::Folder {
        path: "/work/pwe".to_string(),
    }
}

fn make_sut() -> GitBranchEnvironmentFactMapper {
    GitBranchEnvironmentFactMapper {
        subject: Some(folder()),
    }
}

#[test]
fn map_reads_the_branch_git_printed_as_a_fact_about_its_subject() {
    let inspection = make_sut().map("feat/environment\n", now());

    assert_eq!(
        inspection,
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: folder(),
                key: "git.branch".to_string(),
            },
            value: FactValue::Text("feat/environment".to_string()),
            observed: now(),
            since: None,
        }])
    );
}

#[test]
fn map_reads_no_branch_when_git_printed_none() {
    assert_eq!(make_sut().map("\n", now()), Ok(vec![]));
}

#[test]
fn the_fact_it_names_is_the_branch_of_its_subject() {
    assert_eq!(
        make_sut().sole_identity(),
        Some(FactIdentity {
            subject: folder(),
            key: "git.branch".to_string(),
        })
    );
}

struct RunnerSpy {
    ran: Cell<u32>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, _words: &[&str]) -> Result<String, SourceFailure> {
        self.ran.set(self.ran.get() + 1);
        Ok("main\n".to_string())
    }
}

#[test]
fn a_current_folder_pwe_cannot_tell_is_a_failure_saying_why_and_runs_no_git() {
    let runner = RunnerSpy { ran: Cell::new(0) };
    let why = io::Error::other("no such file or directory");
    let (client, mapper) = GitBranchEnvironmentFactMapper::with_client(&runner, Err(&why));

    let inspection = ExternalEnvironmentInspector {
        client,
        mapper,
        current_time: &now,
    }
    .inspect();

    assert_eq!(
        inspection,
        Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "cannot tell the current folder: no such file or directory".to_string(),
        })
    );
    assert_eq!(runner.ran.get(), 0);
}
