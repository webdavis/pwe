use super::{SQLiteFactStore, prepared};
use crate::{
    EnvironmentFact, FactChange, FactIdentity, FactStore, FactValue, FailureKind, SavedFact,
    SourceFailure, Subject,
};
use rusqlite::Connection;
use std::cell::{OnceCell, RefCell};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn make_sut() -> SQLiteFactStore {
    SQLiteFactStore {
        path: None,
        connection: OnceCell::from(prepared(Connection::open_in_memory())),
    }
}

fn at(milliseconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_millis(milliseconds)
}

fn identity(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Folder {
            path: "/work".to_string(),
        },
        key: key.to_string(),
    }
}

fn began(key: &str, value: &str, milliseconds: u64) -> FactChange {
    FactChange::Began(EnvironmentFact {
        identity: identity(key),
        value: FactValue::Text(value.to_string()),
        observed: at(milliseconds),
        since: None,
    })
}

fn saved(key: &str, value: &str, since: u64, observed: u64) -> SavedFact {
    SavedFact {
        identity: identity(key),
        value: FactValue::Text(value.to_string()),
        since: at(since),
        observed: at(observed),
    }
}

#[test]
fn a_fact_that_began_is_retrieved_as_held_since_it_was_observed() {
    let sut = make_sut();

    let inserted = inserting(&sut, &[began("git.branch", "main", 1_500)]);

    assert_eq!(inserted, Ok(()));
    assert_eq!(
        sut.retrieve(),
        Ok(vec![saved("git.branch", "main", 1_500, 1_500)])
    );
}

fn continued(key: &str, milliseconds: u64) -> FactChange {
    FactChange::Continued {
        identity: identity(key),
        observed: at(milliseconds),
    }
}

#[test]
fn a_continued_fact_keeps_since_when_it_held_and_moves_when_it_was_observed() {
    let sut = make_sut();

    let inserted = inserting(
        &sut,
        &[
            began("git.branch", "main", 1_500),
            began("git.head", "abc", 1_500),
            continued("git.branch", 9_000),
        ],
    );

    assert_eq!(inserted, Ok(()));
    assert_eq!(
        sut.retrieve(),
        Ok(vec![
            saved("git.branch", "main", 1_500, 9_000),
            saved("git.head", "abc", 1_500, 1_500),
        ])
    );
}

#[test]
fn only_the_newest_saved_fact_of_each_identity_is_retrieved() {
    let sut = make_sut();
    let elsewhere = EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Folder {
                path: "/elsewhere".to_string(),
            },
            key: "git.branch".to_string(),
        },
        value: FactValue::Text("trunk".to_string()),
        observed: at(2_000),
        since: None,
    };

    let inserted = inserting(
        &sut,
        &[
            began("git.branch", "main", 1_000),
            FactChange::Began(elsewhere.clone()),
            began("git.branch", "feat", 3_000),
        ],
    );

    assert_eq!(inserted, Ok(()));
    assert_eq!(
        sut.retrieve(),
        Ok(vec![
            SavedFact {
                identity: elsewhere.identity,
                value: elsewhere.value,
                since: at(2_000),
                observed: at(2_000),
            },
            saved("git.branch", "feat", 3_000, 3_000),
        ])
    );
}

#[test]
fn a_store_with_nowhere_to_keep_facts_is_unavailable_each_time_it_is_asked() {
    let sut = SQLiteFactStore::at(None);
    let nowhere = SourceFailure {
        kind: FailureKind::Unavailable,
        message: "saved facts: no folder to keep them in".to_string(),
    };

    assert_eq!(sut.retrieve(), Err(nowhere.clone()));
    assert_eq!(
        inserting(&sut, &[began("git.branch", "main", 1)]),
        Err(nowhere)
    );
}

#[test]
fn facts_kept_in_a_folder_that_did_not_exist_are_there_for_the_next_store() {
    let folder = std::env::temp_dir().join(format!("pwe-saved-facts-{}", std::process::id()));
    let path = folder.join("state/environment.sqlite");

    let inserted = inserting(
        &SQLiteFactStore::at(Some(path.clone())),
        &[began("git.branch", "main", 7)],
    );
    let retrieved = SQLiteFactStore::at(Some(path)).retrieve();
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(inserted, Ok(()));
    assert_eq!(retrieved, Ok(vec![saved("git.branch", "main", 7, 7)]));
}

fn inserting(sut: &SQLiteFactStore, changes: &[FactChange]) -> Result<(), SourceFailure> {
    sut.insert(&|_| changes.to_vec())
}

#[test]
fn insert_decides_its_changes_from_the_newest_saved_facts() {
    let sut = make_sut();
    let _ = inserting(
        &sut,
        &[
            began("git.branch", "main", 1_000),
            began("git.branch", "feat", 2_000),
        ],
    );
    let seen = RefCell::new(vec![]);

    let inserted = sut.insert(&|saved| {
        seen.replace(saved);
        vec![]
    });

    assert_eq!(inserted, Ok(()));
    assert_eq!(
        seen.into_inner(),
        vec![saved("git.branch", "feat", 2_000, 2_000)]
    );
}

#[test]
fn no_other_program_can_save_while_insert_decides_its_changes() {
    let folder = std::env::temp_dir().join(format!("pwe-one-writer-{}", std::process::id()));
    let path = folder.join("environment.sqlite");
    let sut = SQLiteFactStore::at(Some(path.clone()));
    let _ = inserting(&sut, &[]);
    let other = Connection::open(&path).expect("a second connection");
    let _ = other.busy_timeout(Duration::ZERO);
    let refused = RefCell::new(None);

    let inserted = sut.insert(&|_| {
        refused.replace(Some(other.execute_batch("BEGIN IMMEDIATE").is_err()));
        vec![]
    });
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(inserted, Ok(()));
    assert_eq!(refused.into_inner(), Some(true));
}

#[test]
fn a_saved_fact_that_cannot_be_understood_is_unreadable() {
    let sut = make_sut();
    let _ = sut.connection().unwrap().execute(
        "INSERT INTO saved_facts (subject, key, value, since_ms, observed_ms)
         VALUES ('{\"type\":\"nowhere\"}', 'git.branch', '\"main\"', 1, 1)",
        [],
    );

    let failure = sut.retrieve().unwrap_err();

    assert_eq!(failure.kind, FailureKind::Unreadable);
}

#[test]
fn the_facts_between_two_times_are_every_value_that_held_at_a_moment_between_oldest_first() {
    let sut = make_sut();
    let inserted = inserting(
        &sut,
        &[
            began("git.branch", "old", 1_000),
            began("git.branch", "main", 2_000),
            continued("git.branch", 5_000),
            began("git.branch", "feat", 6_000),
            began("git.branch", "late", 9_000),
        ],
    );

    let between = sut.retrieve_between(at(5_000), at(6_000));

    assert_eq!(inserted, Ok(()));
    assert_eq!(
        between,
        Ok(vec![
            saved("git.branch", "main", 2_000, 5_000),
            saved("git.branch", "feat", 6_000, 6_000),
        ])
    );
}

#[test]
fn a_store_reads_and_saves_while_another_program_is_saving() {
    let folder = std::env::temp_dir().join(format!("pwe-two-programs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let path = folder.join("environment.sqlite");
    let sut = SQLiteFactStore::at(Some(path.clone()));
    let _ = inserting(&sut, &[began("git.branch", "main", 1_000)]);
    let other = Connection::open(&path).expect("a second connection");
    other
        .execute_batch("BEGIN EXCLUSIVE")
        .expect("the other program saving");

    let read = sut.retrieve();
    let other_saved = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        other.execute_batch("COMMIT")
    });
    let inserted = inserting(&sut, &[began("git.branch", "feat", 2_000)]);
    let _ = other_saved.join();
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(read, Ok(vec![saved("git.branch", "main", 1_000, 1_000)]));
    assert_eq!(inserted, Ok(()));
}

#[test]
fn a_store_that_opens_while_another_program_is_saving_waits_until_it_is_done() {
    let folder = std::env::temp_dir().join(format!("pwe-open-while-saving-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("environment.sqlite");
    let other = Connection::open(&path).expect("a second connection");
    other
        .execute_batch("CREATE TABLE other (x); BEGIN IMMEDIATE; INSERT INTO other VALUES (1);")
        .expect("the other program saving");

    let other_saved = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        other.execute_batch("COMMIT")
    });
    let retrieved = SQLiteFactStore::at(Some(path)).retrieve();
    let _ = other_saved.join();
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(retrieved, Ok(vec![]));
}

#[test]
fn stores_opened_at_once_on_facts_nobody_has_kept_yet_can_all_read_them() {
    let folder = std::env::temp_dir().join(format!("pwe-opened-at-once-{}", std::process::id()));
    let mut refused = vec![];

    for round in 0..50 {
        let path = folder.join(format!("{round}/environment.sqlite"));
        let together = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            let opening: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        let sut = SQLiteFactStore::at(Some(path.clone()));
                        together.wait();
                        sut.retrieve()
                    })
                })
                .collect();
            for opened in opening {
                refused.extend(opened.join().expect("a store that opens").err());
            }
        });
    }
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(refused, vec![]);
}

#[test]
fn the_newest_saved_fact_of_one_identity_is_retrieved_alone() {
    let sut = make_sut();
    inserting(
        &sut,
        &[began("a", "one", 1_000), began("b", "other", 1_000)],
    )
    .unwrap();
    inserting(&sut, &[began("a", "two", 2_000)]).unwrap();

    assert_eq!(
        sut.retrieve_newest(&identity("a")),
        Ok(Some(saved("a", "two", 2_000, 2_000)))
    );
    assert_eq!(sut.retrieve_newest(&identity("c")), Ok(None));
}

#[test]
fn a_store_whose_folder_cannot_be_made_is_unavailable_and_says_why() {
    let in_the_way =
        std::env::temp_dir().join(format!("pwe-folder-in-the-way-{}", std::process::id()));
    std::fs::write(&in_the_way, "").unwrap();
    let folder = in_the_way.join("state");
    let why = std::fs::create_dir_all(&folder).unwrap_err();

    let retrieved = SQLiteFactStore::at(Some(folder.join("environment.sqlite"))).retrieve();
    let _ = std::fs::remove_file(&in_the_way);

    assert_eq!(
        retrieved,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: format!("saved facts: {why}"),
        })
    );
}

#[test]
fn a_store_at_a_path_with_no_folder_above_it_is_unavailable_with_what_the_database_said() {
    let retrieved = SQLiteFactStore::at(Some(PathBuf::from("/"))).retrieve();

    assert_eq!(
        retrieved,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "saved facts: unable to open database file: /".to_string(),
        })
    );
}

#[test]
fn the_newest_saved_fact_of_one_identity_that_cannot_be_understood_is_unreadable() {
    let sut = make_sut();
    let _ = sut.connection().unwrap().execute(
        "INSERT INTO saved_facts (subject, key, value, since_ms, observed_ms)
         VALUES ('{\"type\":\"folder\",\"path\":\"/work\"}', 'a', 'main', 1, 1)",
        [],
    );

    let failure = sut.retrieve_newest(&identity("a")).unwrap_err();

    assert_eq!(failure.kind, FailureKind::Unreadable);
}

#[test]
fn every_value_one_fact_held_is_retrieved_oldest_first() {
    let sut = make_sut();
    inserting(
        &sut,
        &[
            began("a", "one", 1_000),
            began("b", "other", 1_500),
            continued("a", 2_000),
            began("a", "two", 3_000),
            began("a", "one", 4_000),
        ],
    )
    .unwrap();

    assert_eq!(
        sut.retrieve_history(&identity("a")),
        Ok(vec![
            saved("a", "one", 1_000, 2_000),
            saved("a", "two", 3_000, 3_000),
            saved("a", "one", 4_000, 4_000),
        ])
    );
    assert_eq!(sut.retrieve_history(&identity("c")), Ok(vec![]));
}
