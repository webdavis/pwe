use crate::{FactGatherer, FactGathererPerFileComposite};
use environment::{
    EnvironmentFact, FactIdentity, FactValue, FailureKind, FileReader, SourceFailure, Subject,
};
use std::cell::RefCell;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct ReaderStub {
    names: RefCell<Result<Vec<&'static str>, SourceFailure>>,
}

impl FileReader for ReaderStub {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, SourceFailure> {
        assert_eq!(folder, Path::new("/journal"));
        self.names
            .borrow()
            .clone()
            .map(|names| names.iter().map(|name| name.to_string()).collect())
    }

    fn read_from(&self, _file: &Path, _offset: u64) -> Result<Vec<u8>, SourceFailure> {
        Ok(vec![])
    }
}

struct GathererStub {
    file: PathBuf,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let name = self.file.display().to_string();
        (vec![fact(&name)], vec![format!("{name} failed").into()])
    }
}

fn fact(key: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: key.to_string(),
        },
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn holding(names: &[&'static str]) -> ReaderStub {
    ReaderStub {
        names: RefCell::new(Ok(names.to_vec())),
    }
}

fn messages(failures: &[Box<dyn Error>]) -> Vec<String> {
    failures.iter().map(|failure| failure.to_string()).collect()
}

#[test]
fn gather_returns_what_a_gatherer_started_for_each_file_gathered_in_name_order() {
    let reader = holding(&["a.jsonl", "b.jsonl"]);
    let start = |file: &Path| -> Result<Box<dyn FactGatherer>, Box<dyn Error>> {
        Ok(Box::new(GathererStub {
            file: file.to_path_buf(),
        }))
    };
    let sut = FactGathererPerFileComposite::new(&reader, Some(PathBuf::from("/journal")), &start);

    let (facts, failures) = sut.gather();

    assert_eq!(
        facts,
        vec![fact("/journal/a.jsonl"), fact("/journal/b.jsonl")]
    );
    assert_eq!(
        messages(&failures),
        vec!["/journal/a.jsonl failed", "/journal/b.jsonl failed"]
    );
}

struct Started {
    files: RefCell<Vec<PathBuf>>,
}

impl Started {
    fn starting(&self, file: &Path) -> Result<Box<dyn FactGatherer>, Box<dyn Error>> {
        self.files.borrow_mut().push(file.to_path_buf());
        Ok(Box::new(GathererStub {
            file: file.to_path_buf(),
        }))
    }
}

#[test]
fn gather_keeps_the_gatherer_it_started_for_a_file_and_starts_one_for_a_file_that_appears() {
    let reader = holding(&["a.jsonl"]);
    let started = Started {
        files: RefCell::new(vec![]),
    };
    let start = |file: &Path| started.starting(file);
    let sut = FactGathererPerFileComposite::new(&reader, Some(PathBuf::from("/journal")), &start);
    sut.gather();
    *reader.names.borrow_mut() = Ok(vec!["a.jsonl", "b.jsonl"]);

    let (facts, _) = sut.gather();

    assert_eq!(
        facts,
        vec![fact("/journal/a.jsonl"), fact("/journal/b.jsonl")]
    );
    assert_eq!(
        started.files.borrow().clone(),
        vec![
            PathBuf::from("/journal/a.jsonl"),
            PathBuf::from("/journal/b.jsonl")
        ]
    );
}

#[test]
fn gather_drops_the_gatherer_of_a_file_that_is_gone() {
    let reader = holding(&["a.jsonl", "b.jsonl"]);
    let started = Started {
        files: RefCell::new(vec![]),
    };
    let start = |file: &Path| started.starting(file);
    let sut = FactGathererPerFileComposite::new(&reader, Some(PathBuf::from("/journal")), &start);
    sut.gather();
    *reader.names.borrow_mut() = Ok(vec!["b.jsonl"]);
    let (facts, _) = sut.gather();
    *reader.names.borrow_mut() = Ok(vec!["a.jsonl", "b.jsonl"]);

    sut.gather();

    assert_eq!(facts, vec![fact("/journal/b.jsonl")]);
    assert_eq!(
        started.files.borrow().clone(),
        vec![
            PathBuf::from("/journal/a.jsonl"),
            PathBuf::from("/journal/b.jsonl"),
            PathBuf::from("/journal/a.jsonl")
        ]
    );
}

#[test]
fn gather_fails_with_why_its_folder_could_not_be_listed() {
    let reader = ReaderStub {
        names: RefCell::new(Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "/journal: permission denied".to_string(),
        })),
    };
    let start = |file: &Path| -> Result<Box<dyn FactGatherer>, Box<dyn Error>> {
        Ok(Box::new(GathererStub {
            file: file.to_path_buf(),
        }))
    };
    let sut = FactGathererPerFileComposite::new(&reader, Some(PathBuf::from("/journal")), &start);

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![]);
    assert_eq!(messages(&failures), vec!["/journal: permission denied"]);
}

#[test]
fn gather_without_a_folder_fails_saying_so() {
    let reader = holding(&[]);
    let start = |file: &Path| -> Result<Box<dyn FactGatherer>, Box<dyn Error>> {
        Ok(Box::new(GathererStub {
            file: file.to_path_buf(),
        }))
    };
    let sut = FactGathererPerFileComposite::new(&reader, None, &start);

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![]);
    assert_eq!(messages(&failures), vec!["no folder to read files from"]);
}

#[test]
fn gather_fails_with_why_no_gatherer_could_be_started_for_a_file_each_time_it_gathers() {
    let reader = holding(&["a.jsonl", "notes.txt"]);
    let start = |file: &Path| -> Result<Box<dyn FactGatherer>, Box<dyn Error>> {
        if file.ends_with("notes.txt") {
            return Err(format!("{}: no gatherer for it", file.display()).into());
        }
        Ok(Box::new(GathererStub {
            file: file.to_path_buf(),
        }))
    };
    let sut = FactGathererPerFileComposite::new(&reader, Some(PathBuf::from("/journal")), &start);
    sut.gather();

    let (facts, failures) = sut.gather();

    assert_eq!(facts, vec![fact("/journal/a.jsonl")]);
    assert_eq!(
        messages(&failures),
        vec![
            "/journal/a.jsonl failed",
            "/journal/notes.txt: no gatherer for it"
        ]
    );
}
