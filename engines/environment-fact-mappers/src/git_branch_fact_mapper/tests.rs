use super::GitBranchEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, Subject,
};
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
    GitBranchEnvironmentFactMapper { subject: folder() }
}

#[test]
fn map_reads_the_branch_git_printed_as_a_fact_about_its_subject() {
    let inspection = make_sut().map("feat/environment\n", now());

    assert_eq!(
        inspection,
        Inspection {
            facts: vec![EnvironmentFact {
                identity: FactIdentity {
                    subject: folder(),
                    key: "git.branch".to_string(),
                },
                value: FactValue::Text("feat/environment".to_string()),
                observed: now(),
                since: None,
            }],
            failures: vec![],
        }
    );
}

#[test]
fn map_reads_no_branch_when_git_printed_none() {
    assert_eq!(make_sut().map("\n", now()), Inspection::default());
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
