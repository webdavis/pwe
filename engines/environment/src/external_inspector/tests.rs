use super::ExternalEnvironmentInspector;
use crate::{
    Clock, EnvironmentClient, EnvironmentFact, EnvironmentFactMapper, EnvironmentInspector,
    FactIdentity, FactValue, FailureKind, Inspection, InspectionFailure, SourceFailure, Subject,
};
use std::cell::Cell;
use std::time::{Duration, SystemTime};

struct ClientSpy {
    fetches: Cell<u32>,
    answer: Result<String, SourceFailure>,
}

impl EnvironmentClient for ClientSpy {
    fn fetch(&self) -> Result<String, SourceFailure> {
        self.fetches.set(self.fetches.get() + 1);
        self.answer.clone()
    }
}

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        now()
    }
}

struct AnswerFactMapper;

impl EnvironmentFactMapper for AnswerFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(answer())
    }

    fn map(&self, answer: &str, observed: SystemTime) -> Inspection {
        mapped(answer, observed)
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn answer() -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work/pwe".to_string(),
        },
        key: "answer".to_string(),
    }
}

fn mapped(text: &str, observed: SystemTime) -> Inspection {
    Inspection {
        facts: vec![EnvironmentFact {
            identity: answer(),
            value: FactValue::Text(text.to_string()),
            observed,
        }],
        failures: vec![InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: format!("half of {text} was unreadable"),
        }],
    }
}

fn client_answering(answer: &str) -> ClientSpy {
    ClientSpy {
        fetches: Cell::new(0),
        answer: Ok(answer.to_string()),
    }
}

fn make_sut(client: &ClientSpy) -> ExternalEnvironmentInspector<'_> {
    ExternalEnvironmentInspector {
        client,
        mapper: &AnswerFactMapper,
        clock: &FixedClock,
    }
}

#[test]
fn inspect_fetches_from_its_client_once() {
    let client = client_answering("");
    let sut = make_sut(&client);

    sut.inspect();

    assert_eq!(client.fetches.get(), 1);
}

#[test]
fn inspect_returns_what_its_mapper_maps_from_the_answer_and_the_time() {
    let client = client_answering("main");
    let sut = make_sut(&client);

    let inspection = sut.inspect();

    assert_eq!(inspection, mapped("main", now()));
}

#[test]
fn inspect_reports_a_failure_of_its_client_with_its_kind_and_the_fact_its_mapper_names() {
    let client = ClientSpy {
        fetches: Cell::new(0),
        answer: Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "git: not found".to_string(),
        }),
    };
    let sut = make_sut(&client);

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![]);
    assert_eq!(
        inspection.failures,
        vec![InspectionFailure {
            identity: Some(answer()),
            kind: FailureKind::Unavailable,
            message: "git: not found".to_string(),
        }]
    );
}
