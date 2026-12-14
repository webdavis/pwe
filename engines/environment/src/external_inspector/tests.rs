use super::ExternalEnvironmentInspector;
use crate::{
    Clock, EnvironmentClient, EnvironmentFact, EnvironmentInspector, FactIdentity, FactValue,
    InspectionFailure, Subject,
};
use std::cell::Cell;
use std::time::{Duration, SystemTime};

struct ClientSpy {
    fetches: Cell<u32>,
    answer: Result<String, String>,
}

impl EnvironmentClient for ClientSpy {
    fn fetch(&self) -> Result<String, String> {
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

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

fn folder() -> Subject {
    Subject::Folder {
        path: "/work/pwe".to_string(),
    }
}

fn client_answering(answer: &str) -> ClientSpy {
    ClientSpy {
        fetches: Cell::new(0),
        answer: Ok(answer.to_string()),
    }
}

fn answer_as_fact(
    answer: &str,
    subject: &Subject,
    observed: SystemTime,
) -> Result<Vec<EnvironmentFact>, String> {
    Ok(vec![EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key: "answer".to_string(),
        },
        value: FactValue::Text(answer.to_string()),
        observed,
    }])
}

fn make_sut(client: &ClientSpy) -> ExternalEnvironmentInspector<'_> {
    ExternalEnvironmentInspector {
        client,
        subject: folder(),
        key: "answer",
        map: answer_as_fact,
        clock: &FixedClock,
    }
}

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: Some(FactIdentity {
            subject: folder(),
            key: "answer".to_string(),
        }),
        message: message.to_string(),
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
fn inspect_returns_the_facts_mapped_from_the_answer_and_the_time() {
    let client = client_answering("main");
    let sut = make_sut(&client);

    let inspection = sut.inspect();

    assert_eq!(
        inspection.facts,
        answer_as_fact("main", &folder(), now()).unwrap()
    );
}

#[test]
fn inspect_reports_a_failure_of_its_client_with_the_fact_it_could_not_read() {
    let client = ClientSpy {
        fetches: Cell::new(0),
        answer: Err("git: not found".to_string()),
    };
    let sut = make_sut(&client);

    let inspection = sut.inspect();

    assert_eq!(inspection.facts, vec![]);
    assert_eq!(inspection.failures, vec![failure("git: not found")]);
}

fn unreadable(
    _answer: &str,
    _subject: &Subject,
    _observed: SystemTime,
) -> Result<Vec<EnvironmentFact>, String> {
    Err("unreadable answer".to_string())
}

#[test]
fn inspect_reports_an_answer_its_map_cannot_read() {
    let client = client_answering("???");
    let sut = ExternalEnvironmentInspector {
        map: unreadable,
        ..make_sut(&client)
    };

    let inspection = sut.inspect();

    assert_eq!(inspection.failures, vec![failure("unreadable answer")]);
}

fn subject_as_fact(
    _answer: &str,
    subject: &Subject,
    observed: SystemTime,
) -> Result<Vec<EnvironmentFact>, String> {
    let Subject::Folder { path } = subject;
    Ok(vec![EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key: "subject".to_string(),
        },
        value: FactValue::Text(path.clone()),
        observed,
    }])
}

#[test]
fn inspect_hands_its_subject_to_its_map() {
    let client = client_answering("");
    let sut = ExternalEnvironmentInspector {
        map: subject_as_fact,
        ..make_sut(&client)
    };

    let inspection = sut.inspect();

    assert_eq!(
        inspection.facts[0].value,
        FactValue::Text("/work/pwe".to_string())
    );
}
