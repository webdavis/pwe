use crate::{FactIdentity, FailureKind, InspectionFailure, Subject};
use std::error::Error;

fn failure(identity: Option<FactIdentity>) -> Box<dyn Error> {
    Box::new(InspectionFailure {
        identity,
        kind: FailureKind::Refused,
        message: "git: not a repository".to_string(),
    })
}

#[test]
fn a_failure_that_names_a_fact_reads_as_its_key_then_its_message() {
    let sut = failure(Some(FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: "git.branch".to_string(),
    }));

    assert_eq!(sut.to_string(), "git.branch: git: not a repository");
}

#[test]
fn a_failure_that_names_no_fact_reads_as_its_message_alone() {
    let sut = failure(None);

    assert_eq!(sut.to_string(), "git: not a repository");
}
