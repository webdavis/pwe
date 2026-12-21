use super::FileChangeTrigger;
use service::Trigger;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

fn folder(test: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("pwe-{}-watched-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn append(file: &Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn fires_soon(sut: FileChangeTrigger) -> Option<FileChangeTrigger> {
    let (answered, answer) = channel();
    std::thread::spawn(move || {
        let fired = sut.fired();
        let _ = answered.send((fired, sut));
    });
    match answer.recv_timeout(Duration::from_secs(5)) {
        Ok((true, sut)) => Some(sut),
        _ => None,
    }
}

#[test]
fn fires_when_a_file_appears_in_its_folder() {
    let folder = folder("appears");
    let sut = FileChangeTrigger::watching(Some(&folder)).unwrap();

    append(&folder.join("omp-01a2.jsonl"), "one\n");
    let fired = fires_soon(sut).is_some();
    let _ = std::fs::remove_dir_all(&folder);

    assert!(fired);
}

#[test]
fn fires_when_a_file_that_appeared_after_it_started_grows() {
    let folder = folder("grows");
    let journal = folder.join("omp-01a2.jsonl");
    let sut = FileChangeTrigger::watching(Some(&folder)).unwrap();
    append(&journal, "one\n");
    let sut = fires_soon(sut).expect("a trigger that saw the file appear");

    append(&journal, "two\n");
    let fired = fires_soon(sut).is_some();
    let _ = std::fs::remove_dir_all(&folder);

    assert!(fired);
}

#[test]
fn a_folder_it_cannot_make_is_a_failure_that_names_the_folder() {
    let folder = folder("cannot-make");
    append(&folder.join("blocker"), "a file, not a folder");
    let unmakeable = folder.join("blocker/journal");

    let failure = FileChangeTrigger::watching(Some(&unmakeable))
        .err()
        .map(|failure| failure.to_string());
    let _ = std::fs::remove_dir_all(&folder);

    let expected = format!("cannot watch {}: ", unmakeable.display());
    assert!(
        failure
            .as_deref()
            .is_some_and(|failure| failure.starts_with(&expected)),
        "{failure:?}"
    );
}

#[test]
fn no_folder_to_watch_is_a_failure() {
    let failure = FileChangeTrigger::watching(None)
        .err()
        .map(|failure| failure.to_string());

    assert_eq!(failure.as_deref(), Some("no folder to watch"));
}

#[test]
fn stays_quiet_while_nothing_in_its_folder_changes() {
    let folder = folder("quiet");
    let sut = FileChangeTrigger::watching(Some(&folder)).unwrap();
    let (answered, answer) = channel();
    std::thread::spawn(move || {
        let _ = answered.send(sut.fired());
    });

    let fired = answer.recv_timeout(Duration::from_millis(300)).is_ok();
    let _ = std::fs::remove_dir_all(&folder);

    assert!(!fired);
}

#[test]
fn a_folder_it_cannot_read_is_a_failure_that_names_the_folder() {
    let folder = folder("unreadable");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o000)).unwrap();

    let failure = FileChangeTrigger::watching(Some(&folder))
        .err()
        .map(|failure| failure.to_string());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let _ = std::fs::remove_dir_all(&folder);

    let expected = format!("cannot watch {}: ", folder.display());
    assert!(
        failure
            .as_deref()
            .is_some_and(|failure| failure.starts_with(&expected)),
        "{failure:?}"
    );
}
