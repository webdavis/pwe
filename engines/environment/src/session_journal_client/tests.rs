use super::SessionJournalEnvironmentClient;
use crate::{EnvironmentClient, FailureKind, FileReader, SourceFailure};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct ReaderFake {
    content: RefCell<Result<String, String>>,
}

impl ReaderFake {
    fn holding(content: &str) -> Self {
        Self {
            content: RefCell::new(Ok(content.to_string())),
        }
    }

    fn write(&self, content: &str) {
        *self.content.borrow_mut() = Ok(content.to_string());
    }
}

impl FileReader for ReaderFake {
    fn entries(&self, _folder: &Path) -> Result<Vec<String>, SourceFailure> {
        Ok(vec![])
    }

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure> {
        assert_eq!(file, Path::new("/journal/omp-01a2.jsonl"));
        let content = self
            .content
            .borrow()
            .clone()
            .map_err(|message| SourceFailure {
                kind: FailureKind::Unavailable,
                message,
            })?;
        Ok(content.as_bytes()[offset as usize..].to_vec())
    }
}

fn make_sut(reader: &ReaderFake) -> SessionJournalEnvironmentClient<'_> {
    SessionJournalEnvironmentClient::new(reader, PathBuf::from("/journal/omp-01a2.jsonl"))
}

#[test]
fn fetch_returns_the_lines_of_its_journal() {
    let reader = ReaderFake::holding("one\ntwo\n");
    let sut = make_sut(&reader);

    assert_eq!(sut.fetch(), Ok("one\ntwo\n".to_string()));
}

#[test]
fn fetch_returns_only_the_lines_added_since_the_last_fetch() {
    let reader = ReaderFake::holding("one\n");
    let sut = make_sut(&reader);
    let first = sut.fetch();
    reader.write("one\ntwo\n");

    let second = sut.fetch();

    assert_eq!(first, Ok("one\n".to_string()));
    assert_eq!(second, Ok("two\n".to_string()));
    assert_eq!(sut.fetch(), Ok(String::new()));
}

#[test]
fn fetch_leaves_a_line_still_being_written_for_the_next_fetch() {
    let reader = ReaderFake::holding("one\ntw");
    let sut = make_sut(&reader);
    let first = sut.fetch();
    reader.write("one\ntwo\n");

    let second = sut.fetch();

    assert_eq!(first, Ok("one\n".to_string()));
    assert_eq!(second, Ok("two\n".to_string()));
}

#[test]
fn fetch_that_fails_names_its_journal_and_loses_no_line() {
    let reader = ReaderFake::holding("one\n");
    *reader.content.borrow_mut() = Err("permission denied".to_string());
    let sut = make_sut(&reader);
    let failed = sut.fetch();
    reader.write("one\n");

    let recovered = sut.fetch();

    assert_eq!(
        failed,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "/journal/omp-01a2.jsonl: permission denied".to_string()
        })
    );
    assert_eq!(recovered, Ok("one\n".to_string()));
}

#[test]
fn position_is_the_end_of_the_last_whole_line_it_fetched() {
    let reader = ReaderFake::holding("one\ntw");
    let sut = make_sut(&reader);
    let before = sut.position();

    let _ = sut.fetch();

    assert_eq!(before, 0);
    assert_eq!(sut.position(), 4);
}

#[test]
fn told_where_to_resume_it_fetches_from_there() {
    let reader = ReaderFake::holding("one\ntwo\n");
    let sut = make_sut(&reader);

    sut.resume_at(4);

    assert_eq!(sut.fetch(), Ok("two\n".to_string()));
    assert_eq!(sut.position(), 8);
}
