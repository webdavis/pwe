use super::SessionJournalFactGatherer;
use environment::{FileReader, SourceFailure};
use fact_gatherers::FactGatherer;
use std::cell::RefCell;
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
    assert_eq!(keys, vec!["session.state", "agent.state"]);
    assert!(failures.is_empty());
    assert_eq!(second, vec![]);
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

    let (_, failures) = sut.gather();

    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        vec!["journal: session 01a2 lost events 2 to 2"]
    );
}
