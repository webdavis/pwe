use super::ScopedEnvironmentInspector;
use crate::{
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

fn inspect(
    inspection: Result<Vec<EnvironmentFact>, InspectionFailure>,
) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
    let inner = InspectorStub { inspection };
    let sut = ScopedEnvironmentInspector {
        inner: &inner,
        scope: &|identity| matches!(identity.subject, Subject::Session { .. }),
    };

    sut.inspect()
}

#[test]
fn inspect_returns_only_the_facts_about_subjects_in_its_scope() {
    let inspection = inspect(Ok(vec![fact(folder()), fact(session())]));

    assert_eq!(inspection, Ok(vec![fact(session())]));
}

#[test]
fn inspect_drops_a_failure_that_names_a_fact_outside_its_scope() {
    let failure = |identity: Option<FactIdentity>| InspectionFailure {
        identity,
        kind: FailureKind::Refused,
        message: "not found".to_string(),
    };

    assert_eq!(inspect(Err(failure(Some(folder())))), Ok(vec![]));
    assert_eq!(
        inspect(Err(failure(Some(session())))),
        Err(failure(Some(session())))
    );
    assert_eq!(inspect(Err(failure(None))), Err(failure(None)));
}

#[test]
fn inspect_returns_only_the_fact_its_scope_names() {
    let named = session();
    let other = FactIdentity {
        key: "agent.folder".to_string(),
        ..session()
    };
    let inner = InspectorStub {
        inspection: Ok(vec![fact(other), fact(session())]),
    };
    let sut = ScopedEnvironmentInspector {
        inner: &inner,
        scope: &|identity| *identity == named,
    };

    let inspection = sut.inspect();

    assert_eq!(inspection, Ok(vec![fact(session())]));
}
