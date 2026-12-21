use super::SessionJournalFactGatherer;
use environment::{EnvironmentFact, FactIdentity, FactValue, FileReader, SourceFailure, Subject};
use fact_gatherers::FactGatherer;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

#[test]
fn gather_returns_the_facts_its_journal_reported_since_the_last_gather() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let sut =
        SessionJournalFactGatherer::new(&reader, PathBuf::from("/journal/omp-01a2.jsonl"), &now);

    let (first, failures) = sut.gather();
    let (second, _) = sut.gather();

    let keys: Vec<&str> = first
        .iter()
        .map(|fact| fact.identity.key.as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["session.state", "agent.state", "journal.read_position"]
    );
    assert!(failures.is_empty());
    assert_eq!(second.len(), 1);
}

#[test]
fn gather_remembers_the_last_report_it_read_when_it_reads_the_next() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let sut =
        SessionJournalFactGatherer::new(&reader, PathBuf::from("/journal/omp-01a2.jsonl"), &now);
    sut.gather();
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
        vec!["journal.hole", "agent.state", "journal.read_position"]
    );
}

#[test]
fn gather_saves_a_line_it_cannot_read_on_the_session_its_journal_is_named_for() {
    let reader = ReaderFake {
        content: RefCell::new("{\"version\":1,\"sequ\n".to_string()),
    };
    let sut =
        SessionJournalFactGatherer::new(&reader, PathBuf::from("/journal/omp-01a2.jsonl"), &now);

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
fn gather_of_a_file_not_named_for_a_session_fails_naming_it_and_reads_nothing() {
    let reader = ReaderFake {
        content: RefCell::new(report(1, "session_start")),
    };
    let sut = SessionJournalFactGatherer::new(&reader, PathBuf::from("/journal/notes.txt"), &now);

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![]);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["/journal/notes.txt: not named for a session"]
    );
}

#[test]
fn gather_ends_with_where_it_stopped_reading_and_the_last_report_it_read() {
    let first = report(1, "session_start");
    let reader = ReaderFake {
        content: RefCell::new(first.clone() + "{\"version\":1,\"sequ"),
    };
    let sut =
        SessionJournalFactGatherer::new(&reader, PathBuf::from("/journal/omp-01a2.jsonl"), &now);

    let (facts, _) = sut.gather();

    assert_eq!(
        facts.last(),
        Some(&EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Session {
                    harness: "omp".to_string(),
                    session: "01a2".to_string()
                },
                key: "journal.read_position".to_string()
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
