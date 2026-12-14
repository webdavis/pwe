use super::JournalEnvironmentClient;
use crate::{EnvironmentClient, FailureKind, FileReader, SourceFailure};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

struct ReaderFake {
    files: RefCell<BTreeMap<String, Result<String, String>>>,
}

impl ReaderFake {
    fn holding(files: &[(&str, &str)]) -> Self {
        let reader = Self {
            files: RefCell::new(BTreeMap::new()),
        };
        for (name, content) in files {
            reader.write(name, content);
        }
        reader
    }

    fn write(&self, name: &str, content: &str) {
        self.files
            .borrow_mut()
            .insert(name.to_string(), Ok(content.to_string()));
    }
}

impl FileReader for ReaderFake {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, SourceFailure> {
        assert_eq!(folder, Path::new("/journal"));
        Ok(self.files.borrow().keys().cloned().collect())
    }

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure> {
        let name = file
            .strip_prefix("/journal")
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let content = self.files.borrow()[&name]
            .clone()
            .map_err(|message| SourceFailure {
                kind: FailureKind::Unavailable,
                message,
            })?;
        Ok(content.as_bytes()[offset as usize..].to_vec())
    }
}

fn make_sut(reader: &ReaderFake) -> JournalEnvironmentClient<'_> {
    JournalEnvironmentClient::new(reader, Some(PathBuf::from("/journal")))
}

#[test]
fn fetch_returns_the_lines_of_every_journal_in_name_order() {
    let reader = ReaderFake::holding(&[("b.jsonl", "three\n"), ("a.jsonl", "one\ntwo\n")]);
    let sut = make_sut(&reader);

    assert_eq!(sut.fetch(), Ok("one\ntwo\nthree\n".to_string()));
}

#[test]
fn fetch_returns_only_the_lines_added_since_the_last_fetch() {
    let reader = ReaderFake::holding(&[("a.jsonl", "one\n")]);
    let sut = make_sut(&reader);
    let first = sut.fetch();
    reader.write("a.jsonl", "one\ntwo\n");
    reader.write("b.jsonl", "three\n");

    let second = sut.fetch();

    assert_eq!(first, Ok("one\n".to_string()));
    assert_eq!(second, Ok("two\nthree\n".to_string()));
    assert_eq!(sut.fetch(), Ok(String::new()));
}

#[test]
fn fetch_leaves_a_line_still_being_written_for_the_next_fetch() {
    let reader = ReaderFake::holding(&[("a.jsonl", "one\ntw")]);
    let sut = make_sut(&reader);
    let first = sut.fetch();
    reader.write("a.jsonl", "one\ntwo\n");

    let second = sut.fetch();

    assert_eq!(first, Ok("one\n".to_string()));
    assert_eq!(second, Ok("two\n".to_string()));
}

#[test]
fn fetch_that_fails_on_one_journal_names_it_and_loses_no_line_of_the_others() {
    let reader = ReaderFake::holding(&[("a.jsonl", "one\n")]);
    reader
        .files
        .borrow_mut()
        .insert("b.jsonl".to_string(), Err("permission denied".to_string()));
    let sut = make_sut(&reader);
    let failed = sut.fetch();
    reader.write("b.jsonl", "two\n");

    let recovered = sut.fetch();

    assert_eq!(
        failed,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "/journal/b.jsonl: permission denied".to_string()
        })
    );
    assert_eq!(recovered, Ok("one\ntwo\n".to_string()));
}

#[test]
fn fetch_reports_no_journal_folder_as_unavailable() {
    let reader = ReaderFake::holding(&[]);
    let sut = JournalEnvironmentClient::new(&reader, None);

    assert_eq!(
        sut.fetch(),
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "journals: no folder to read them from".to_string()
        })
    );
}
