use super::CompositeEnvironmentInspector;
use crate::{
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

fn fact(key: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn finding(keys: &[&str]) -> InspectorStub {
    InspectorStub {
        inspection: Inspection {
            facts: keys.iter().map(|key| fact(key)).collect(),
            failures: vec![],
        },
    }
}

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: Some(FactIdentity {
            subject: Subject::Folder {
                path: "/work".to_string(),
            },
            key: "git.branch".to_string(),
        }),
        kind: FailureKind::Refused,
        message: message.to_string(),
    }
}

#[test]
fn inspect_returns_the_facts_of_every_inspector_in_order() {
    let first = finding(&["a", "b"]);
    let second = finding(&["c"]);
    let sut = CompositeEnvironmentInspector {
        inspectors: &[&first, &second],
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("a"), fact("b"), fact("c")]);
}

#[test]
fn inspect_keeps_the_other_facts_and_reports_each_failure() {
    let found = finding(&["a"]);
    let failed = InspectorStub {
        inspection: Inspection {
            facts: vec![],
            failures: vec![failure("git: not found")],
        },
    };
    let sut = CompositeEnvironmentInspector {
        inspectors: &[&failed, &found],
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("a")]);
    assert_eq!(inspection.failures, vec![failure("git: not found")]);
}
