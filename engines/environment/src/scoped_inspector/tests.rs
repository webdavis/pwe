use super::ScopedEnvironmentInspector;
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

fn folder() -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: "git.branch".to_string(),
    }
}

fn session() -> FactIdentity {
    FactIdentity {
        subject: Subject::Session {
            harness: "omp".to_string(),
            session: "01a2".to_string(),
        },
        key: "agent.state".to_string(),
    }
}

fn fact(identity: FactIdentity) -> EnvironmentFact {
    EnvironmentFact {
        identity,
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn inspect(inspection: Inspection) -> Inspection {
    let inner = InspectorStub { inspection };
    let sut = ScopedEnvironmentInspector {
        inner: &inner,
        scope: &|identity| matches!(identity.subject, Subject::Session { .. }),
    };

    sut.inspect()
}

#[test]
fn inspect_returns_only_the_facts_about_subjects_in_its_scope() {
    let inspection = inspect(Inspection {
        facts: vec![fact(folder()), fact(session())],
        failures: vec![],
    });

    assert_eq!(inspection.facts, vec![fact(session())]);
}

#[test]
fn inspect_drops_a_failure_that_names_a_fact_outside_its_scope() {
    let failure = |identity: Option<FactIdentity>| InspectionFailure {
        identity,
        kind: FailureKind::Refused,
        message: "not found".to_string(),
    };

    let inspection = inspect(Inspection {
        facts: vec![],
        failures: vec![
            failure(Some(folder())),
            failure(Some(session())),
            failure(None),
        ],
    });

    assert_eq!(
        inspection.failures,
        vec![failure(Some(session())), failure(None)]
    );
}

#[test]
fn inspect_returns_only_the_fact_its_scope_names() {
    let named = session();
    let other = FactIdentity {
        key: "agent.folder".to_string(),
        ..session()
    };
    let inner = InspectorStub {
        inspection: Inspection {
            facts: vec![fact(other), fact(session())],
            failures: vec![],
        },
    };
    let sut = ScopedEnvironmentInspector {
        inner: &inner,
        scope: &|identity| *identity == named,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![fact(session())]);
}
