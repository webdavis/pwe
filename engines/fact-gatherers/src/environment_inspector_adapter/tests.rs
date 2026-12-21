use crate::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use environment::{
    EnvironmentFact, EnvironmentInspector, FactIdentity, FactValue, FailureKind, InspectionFailure,
    Subject,
};
use std::time::SystemTime;

struct InspectorStub {
    inspection: Result<Vec<EnvironmentFact>, InspectionFailure>,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.inspection.clone()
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

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind: FailureKind::Unavailable,
        message: message.to_string(),
    }
}

fn gather(
    inspection: Result<Vec<EnvironmentFact>, InspectionFailure>,
) -> (Vec<EnvironmentFact>, Vec<String>) {
    let inspector = InspectorStub { inspection };
    let sut = EnvironmentInspectorFactGathererAdapter {
        inspector: &inspector,
    };

    let (facts, failures) = sut.gather();

    (
        facts,
        failures.iter().map(|failure| failure.to_string()).collect(),
    )
}

#[test]
fn gather_returns_the_facts_its_inspector_found_and_no_error() {
    assert_eq!(gather(Ok(vec![branch()])), (vec![branch()], vec![]));
}

#[test]
fn gather_returns_the_failure_of_its_inspector_as_an_error() {
    assert_eq!(
        gather(Err(failure("disk full"))),
        (vec![], vec!["disk full".to_string()])
    );
}
