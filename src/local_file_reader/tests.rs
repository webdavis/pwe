use super::LocalFileReader;
use environment::{FailureKind, FileReader, SourceFailure};
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("pwe-reader-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn entries_are_the_names_of_the_files_in_a_folder_in_order() {
    let folder = scratch("entries");
    std::fs::write(folder.join("b.jsonl"), "").unwrap();
    std::fs::write(folder.join("a.jsonl"), "").unwrap();
    std::fs::create_dir(folder.join("nested")).unwrap();

    let entries = LocalFileReader.entries(&folder);
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(
        entries,
        Ok(vec!["a.jsonl".to_string(), "b.jsonl".to_string()])
    );
}

#[test]
fn a_folder_that_is_not_there_has_no_entries() {
    let folder = scratch("missing").join("never-made");

    assert_eq!(LocalFileReader.entries(&folder), Ok(vec![]));
}

#[test]
fn read_from_returns_what_a_file_holds_after_an_offset() {
    let folder = scratch("read");
    std::fs::write(folder.join("a.jsonl"), "one\ntwo\n").unwrap();

    let read = LocalFileReader.read_from(&folder.join("a.jsonl"), 4);
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(read, Ok(b"two\n".to_vec()));
}

#[test]
fn a_file_that_is_not_there_is_unavailable() {
    let folder = scratch("unavailable");

    let failure = LocalFileReader
        .read_from(&folder.join("b.jsonl"), 0)
        .unwrap_err();
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(failure.kind, FailureKind::Unavailable);
}

#[test]
fn a_file_shorter_than_the_offset_is_unavailable_and_says_so() {
    let folder = scratch("shorter");
    std::fs::write(folder.join("a.jsonl"), "one\n").unwrap();

    let read = LocalFileReader.read_from(&folder.join("a.jsonl"), 8);
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(
        read,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "holds 4 bytes, fewer than the 8 already read".to_string()
        })
    );
}

#[test]
fn a_folder_that_cannot_be_listed_is_unavailable_and_names_the_folder() {
    let folder = scratch("not-a-folder");
    let file = folder.join("a.jsonl");
    std::fs::write(&file, "").unwrap();

    let failure = LocalFileReader.entries(&file).unwrap_err();
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(failure.kind, FailureKind::Unavailable);
    assert!(
        failure
            .message
            .starts_with(&format!("{}: ", file.display())),
        "{}",
        failure.message
    );
}
