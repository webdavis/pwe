use crate::{FactGatherer, FactGathererPerFileComposite};
use environment::{EnvironmentFact, FactIdentity, FactValue, FileReader, SourceFailure, Subject};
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
    let start = |file: &Path| -> Box<dyn FactGatherer> {
        Box::new(GathererStub {
            file: file.to_path_buf(),
        })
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
