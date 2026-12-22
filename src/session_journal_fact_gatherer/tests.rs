use super::SessionJournalFactGatherer;
use environment::{
    EnvironmentFact, EnvironmentMemory, ExternalEnvironmentInspector, FactIdentity, FactValue,
    FailureKind, FileReader, InspectionFailure, SessionJournalEnvironmentClient, SourceFailure,
    Subject,
};
use environment_fact_mappers::harness_event_fact_mapper::HarnessEventEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

struct ReaderFake {
    content: RefCell<String>,
}

impl FileReader for ReaderFake {
    fn entries(&self, _folder: &Path) -> Result<Vec<String>, SourceFailure> {
        Ok(vec![])
    }

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure> {
        assert_eq!(file, Path::new("/journal/omp-01a2.jsonl"));
        Ok(self.content.borrow().as_bytes()[offset as usize..].to_vec())
    }
}

#[derive(Default)]
struct Record {
    facts: RefCell<Vec<EnvironmentFact>>,
    unreadable: Option<InspectionFailure>,
    asked: RefCell<Vec<FactIdentity>>,
}

impl Record {
    fn save(&self, facts: &[EnvironmentFact]) {
        *self.facts.borrow_mut() = facts.to_vec();
    }
}

impl EnvironmentMemory for Record {
    fn recall(
        &self,
        identity: &FactIdentity,
    ) -> Result<Option<EnvironmentFact>, InspectionFailure> {
        self.asked.borrow_mut().push(identity.clone());
        match &self.unreadable {
            Some(failure) => Err(failure.clone()),
            None => Ok(self
                .facts
                .borrow()
                .iter()
                .find(|fact| fact.identity == *identity)
                .cloned()),
        }
    }
}

fn report(sequence: u64, event: &str) -> String {
    format!(
        concat!(
            r#"{{"version":1,"sequence":{},"at_ms":{},"harness":"omp","session":"01a2","#,
            r#""event":"{}"}}"#,
            "\n"
        ),
        sequence,
        1_000 + sequence,
        event
    )
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH
}

fn journal<'a>(reader: &'a ReaderFake, file: &str, saved: &'a Record) -> impl FactGatherer + 'a {
    let file = PathBuf::from(file);
    let client = Rc::new(SessionJournalEnvironmentClient::new(reader, file.clone()));
    let mapper = Rc::new(HarnessEventEnvironmentFactMapper::of_journal(&file).unwrap());
    let journal = EnvironmentInspectorFactGathererAdapter {
        inspector: ExternalEnvironmentInspector {
            client: client.clone(),
            mapper: mapper.clone(),
            current_time: &now,
        },
    };
    SessionJournalFactGatherer::new(journal, client, mapper, saved, &now)
}

#[test]
fn gather_returns_the_facts_its_journal_reported_since_the_last_gather() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (first, failures) = sut.gather();
    saved.save(&first);
    let (second, _) = sut.gather();

    let keys: Vec<&str> = first
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["session.state", "agent.report", "journal.reports_read"]
    );
    assert!(failures.is_empty());
    assert_eq!(second.len(), 1);
}

#[test]
fn gather_remembers_the_last_report_it_read_when_it_reads_the_next() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);
    saved.save(&sut.gather().0);
    reader
        .content
        .borrow_mut()
        .push_str(&report(3, "agent_start"));

    let (facts, _) = sut.gather();

    let keys: Vec<&str> = facts
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["journal.hole", "agent.report", "journal.reports_read"]
    );
}

#[test]
fn gather_saves_a_line_it_cannot_read_on_the_session_its_journal_is_named_for() {
    let reader = ReaderFake {
        content: RefCell::new("{\"version\":1,\"sequ\n".to_string()),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    let found = (
        facts[0].identity.subject.clone(),
        facts[0].identity.key.as_str(),
    );
    assert_eq!(
        found,
        (
            Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string()
            },
            "journal.unusable_report"
        )
    );
    assert!(failures.is_empty());
}

#[test]
fn gather_ends_with_where_it_stopped_reading_and_the_last_report_it_read() {
    let first = report(1, "session_start");
    let reader = ReaderFake {
        content: RefCell::new(first.clone() + "{\"version\":1,\"sequ"),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, _) = sut.gather();

    assert_eq!(
        facts.last(),
        Some(&EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Session {
                    harness: "omp".to_string(),
                    session: "01a2".to_string()
                },
                key: "journal.reports_read".to_string()
            },
            value: FactValue::Pieces(BTreeMap::from([
                ("bytes".to_string(), FactValue::Number(first.len() as f64)),
                ("report".to_string(), FactValue::Number(1.0)),
            ])),
            observed: now(),
            since: None,
        })
    );
}

#[test]
fn gather_resumes_after_the_position_and_the_report_that_were_saved() {
    let first = report(1, "session_start");
    let reader = ReaderFake {
        content: RefCell::new(first.clone() + &report(3, "agent_start")),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        },
        value: FactValue::Pieces(BTreeMap::from([
            ("bytes".to_string(), FactValue::Number(first.len() as f64)),
            ("report".to_string(), FactValue::Number(1.0)),
        ])),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, _) = sut.gather();

    let keys: Vec<&str> = facts
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["journal.hole", "agent.report", "journal.reports_read"]
    );
}

#[test]
fn gather_resumes_after_a_saved_position_that_names_no_report() {
    let first = report(1, "session_start");
    let reader = ReaderFake {
        content: RefCell::new(first.clone() + &report(2, "agent_start")),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        },
        value: FactValue::Pieces(BTreeMap::from([(
            "bytes".to_string(),
            FactValue::Number(first.len() as f64),
        )])),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    let keys: Vec<&str> = facts
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["journal.hole", "agent.report", "journal.reports_read"]
    );
    assert!(failures.is_empty());
}

#[test]
fn gather_reads_again_what_was_not_saved() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (first, _) = sut.gather();
    let (second, _) = sut.gather();

    assert_eq!(first.len(), 3);
    assert_eq!(second, first);
}

#[test]
fn gather_fails_and_reads_nothing_when_the_saved_position_cannot_be_read() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record {
        unreadable: Some(InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        }),
        ..Record::default()
    };
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![]);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["saved facts: disk full"]
    );
}

#[test]
fn gather_asks_only_for_the_read_position_of_its_own_session() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    sut.gather();

    assert_eq!(
        *saved.asked.borrow(),
        vec![FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        }]
    );
}

#[test]
fn gather_reads_from_the_start_and_says_so_when_the_saved_position_cannot_be_understood() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        },
        value: FactValue::Text("halfway".to_string()),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    let keys: Vec<&str> = facts
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["session.state", "agent.report", "journal.reports_read"]
    );
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["journal.reports_read: cannot be understood, so the journal is read from its start"]
    );
}

#[test]
fn gather_reads_from_the_start_and_says_so_when_the_saved_position_is_not_a_number() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        },
        value: FactValue::Pieces(BTreeMap::from([(
            "bytes".to_string(),
            FactValue::Text("40".to_string()),
        )])),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    assert_eq!(facts[0].identity.key, "session.state");
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["journal.reports_read: cannot be understood, so the journal is read from its start"]
    );
}

#[test]
fn gather_reads_from_the_start_and_says_so_when_the_saved_last_report_is_not_a_number() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.reports_read".to_string(),
        },
        value: FactValue::Pieces(BTreeMap::from([
            ("bytes".to_string(), FactValue::Number(0.0)),
            ("report".to_string(), FactValue::Text("1".to_string())),
        ])),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();

    assert_eq!(facts[0].identity.key, "session.state");
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["journal.reports_read: cannot be understood, so the journal is read from its start"]
    );
}

#[test]
fn gather_reads_its_journal_from_the_start_once_when_only_the_old_read_position_is_saved() {
    let first = report(1, "session_start");
    let reader = ReaderFake {
        content: RefCell::new(first.clone()),
    };
    let saved = Record::default();
    saved.save(&[EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: "journal.read_position".to_string(),
        },
        value: FactValue::Pieces(BTreeMap::from([
            ("bytes".to_string(), FactValue::Number(first.len() as f64)),
            ("report".to_string(), FactValue::Number(1.0)),
        ])),
        observed: now(),
        since: None,
    }]);
    let sut = journal(&reader, "/journal/omp-01a2.jsonl", &saved);

    let (facts, failures) = sut.gather();
    saved.save(&facts);
    let (again, _) = sut.gather();

    let keys: Vec<&str> = facts
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["session.state", "agent.report", "journal.reports_read"]
    );
    assert!(failures.is_empty());
    assert_eq!(again.len(), 1);
}
