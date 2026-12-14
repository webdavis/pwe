use super::FallbackEnvironmentInspector;
use crate::{
    EnvironmentFact, EnvironmentInspector, FactIdentity, Inspection, InspectionFailure, Subject,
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
        value: "value".to_string(),
        observed: SystemTime::UNIX_EPOCH,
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
