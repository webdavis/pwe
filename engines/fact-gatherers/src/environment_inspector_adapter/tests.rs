use crate::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use environment::{
    EnvironmentFact, EnvironmentInspector, FactIdentity, FactValue, FailureKind, Inspection,
    InspectionFailure, Subject,
};
use std::time::SystemTime;

struct InspectorStub {
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorStub {
    fn inspect(&self) -> Inspection {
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

#[test]
fn gather_returns_the_facts_its_inspector_found_and_each_of_its_failures_as_an_error() {
    let inspector = InspectorStub {
        inspection: Inspection {
            facts: vec![branch()],
            failures: vec![failure("disk full"), failure("no network")],
        },
    };
    let sut = EnvironmentInspectorFactGathererAdapter {
        inspector: &inspector,
    };

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![branch()]);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["disk full", "no network"]
    );
}
