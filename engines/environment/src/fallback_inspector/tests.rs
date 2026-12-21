use super::FallbackEnvironmentInspector;
use crate::{
    EnvironmentFact, EnvironmentInspector, FactIdentity, FactValue, FailureKind, Inspection,
    InspectionFailure, Subject,
};
use std::cell::Cell;
use std::time::SystemTime;

struct InspectorSpy {
    inspections: Cell<u32>,
    inspection: Inspection,
}

impl EnvironmentInspector for InspectorSpy {
    fn inspect(&self) -> Inspection {
        self.inspections.set(self.inspections.get() + 1);
        self.inspection.clone()
    }
}

fn identity(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: key.to_string(),
    }
}

fn fact(key: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: identity(key),
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn failure(key: &str) -> InspectionFailure {
    InspectionFailure {
        identity: Some(identity(key)),
        kind: FailureKind::Refused,
        message: "not found".to_string(),
    }
}

fn finding(facts: Vec<EnvironmentFact>, failures: Vec<InspectionFailure>) -> InspectorSpy {
    InspectorSpy {
        inspections: Cell::new(0),
        inspection: Inspection { facts, failures },
    }
}

#[test]
fn inspect_returns_what_its_primary_found_without_asking_its_fallback() {
    let primary = finding(vec![fact("git.branch")], vec![]);
    let fallback = finding(vec![fact("git.head")], vec![]);
    let sut = FallbackEnvironmentInspector {
        primary: &primary,
        fallback: &fallback,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection, primary.inspection);
    assert_eq!(fallback.inspections.get(), 0);
}

#[test]
fn inspect_adds_the_fallback_fact_for_a_fact_its_primary_could_not_read() {
    let primary = finding(vec![fact("git.head")], vec![failure("git.branch")]);
    let fallback = finding(vec![fact("git.branch")], vec![]);
    let sut = FallbackEnvironmentInspector {
        primary: &primary,
        fallback: &fallback,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("git.head"), fact("git.branch")]);
    assert_eq!(inspection.failures, vec![failure("git.branch")]);
}

#[test]
fn inspect_adds_no_fallback_fact_that_no_failure_names() {
    let primary = finding(vec![], vec![failure("git.branch")]);
    let fallback = finding(vec![fact("git.branch"), fact("git.head")], vec![]);
    let sut = FallbackEnvironmentInspector {
        primary: &primary,
        fallback: &fallback,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact("git.branch")]);
}

#[test]
fn inspect_reports_what_its_fallback_could_not_read() {
    let primary = finding(vec![], vec![failure("git.branch")]);
    let unreadable = InspectionFailure {
        identity: None,
        kind: FailureKind::Unavailable,
        message: "saved facts: disk gone".to_string(),
    };
    let fallback = finding(vec![], vec![unreadable.clone()]);
    let sut = FallbackEnvironmentInspector {
        primary: &primary,
        fallback: &fallback,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.failures, vec![failure("git.branch"), unreadable]);
}
