#[cfg(test)]
mod tests;

use environment::{FactChange, FactHistory, FactStore, FactValue, SavedFact, Subject};
use rusqlite::{Connection, Params, Row, params};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS saved_facts (
        id INTEGER PRIMARY KEY,
        subject_type TEXT NOT NULL,
        subject_path TEXT NOT NULL,
        key TEXT NOT NULL,
        value TEXT NOT NULL,
        since_ms INTEGER NOT NULL,
        observed_ms INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS saved_facts_identity
        ON saved_facts (subject_type, subject_path, key, id);
";

const NEWEST: &str = "
    SELECT subject_type, subject_path, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE id IN (SELECT MAX(id) FROM saved_facts GROUP BY subject_type, subject_path, key)
    ORDER BY id
";

const SINCE: &str = "
    SELECT subject_type, subject_path, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE observed_ms >= ?1
    ORDER BY id
";

const BEGIN: &str = "
    INSERT INTO saved_facts (subject_type, subject_path, key, value, since_ms, observed_ms)
    VALUES (?1, ?2, ?3, ?4, ?5, ?5)
";

const CONTINUE: &str = "
    UPDATE saved_facts SET observed_ms = ?4
    WHERE id = (
        SELECT MAX(id) FROM saved_facts
        WHERE subject_type = ?1 AND subject_path = ?2 AND key = ?3
    )
";

pub struct SQLiteFactStore {
    path: Option<PathBuf>,
    connection: OnceCell<Result<Connection, String>>,
}

impl SQLiteFactStore {
    pub fn at(path: Option<PathBuf>) -> Self {
        Self {
            path,
            connection: OnceCell::new(),
        }
    }

    fn connection(&self) -> Result<&Connection, String> {
        self.connection
            .get_or_init(|| match &self.path {
                Some(path) => {
                    if let Some(folder) = path.parent() {
                        std::fs::create_dir_all(folder)
                            .map_err(|error| format!("saved facts: {error}"))?;
                    }
                    prepared(Connection::open(path))
                }
                None => Err("saved facts: no folder to keep them in".to_string()),
            })
            .as_ref()
            .map_err(String::clone)
    }
}

fn prepared(opened: rusqlite::Result<Connection>) -> Result<Connection, String> {
    opened
        .and_then(|connection| {
            connection.execute_batch(SCHEMA)?;
            Ok(connection)
        })
        .map_err(complaint)
}

impl FactHistory for SQLiteFactStore {
    fn retrieve(&self, since: SystemTime) -> Result<Vec<SavedFact>, String> {
        saved(self.connection()?, SINCE, [milliseconds(since)])
    }
}

impl FactStore for SQLiteFactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, String> {
        saved(self.connection()?, NEWEST, [])
    }

    fn insert(&self, changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>) -> Result<(), String> {
        let connection = self.connection()?;
        let transaction = rusqlite::Transaction::new_unchecked(
            connection,
            rusqlite::TransactionBehavior::Immediate,
        )
        .map_err(complaint)?;
        for change in &changes(saved(&transaction, NEWEST, [])?) {
            match change {
                FactChange::Began(fact) => {
                    let (subject_type, subject_path) = subject_columns(&fact.identity.subject);
                    transaction
                        .execute(
                            BEGIN,
                            params![
                                subject_type,
                                subject_path,
                                fact.identity.key,
                                value_column(&fact.value),
                                milliseconds(fact.observed)
                            ],
                        )
                        .map_err(complaint)?;
                }
                FactChange::Continued { identity, observed } => {
                    let (subject_type, subject_path) = subject_columns(&identity.subject);
                    transaction
                        .execute(
                            CONTINUE,
                            params![
                                subject_type,
                                subject_path,
                                identity.key,
                                milliseconds(*observed)
                            ],
                        )
                        .map_err(complaint)?;
                }
            }
        }
        transaction.commit().map_err(complaint)
    }
}

fn saved(
    connection: &Connection,
    query: &str,
    parameters: impl Params,
) -> Result<Vec<SavedFact>, String> {
    let mut statement = connection.prepare(query).map_err(complaint)?;
    let rows = statement
        .query_map(parameters, columns)
        .map_err(complaint)?;
    let mut saved = vec![];
    for row in rows {
        saved.push(saved_fact(row.map_err(complaint)?)?);
    }
    Ok(saved)
}

type Columns = (String, String, String, String, i64, i64);

fn columns(row: &Row) -> rusqlite::Result<Columns> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
    ))
}

fn saved_fact(columns: Columns) -> Result<SavedFact, String> {
    let (subject_type, subject_path, key, value, since_ms, observed_ms) = columns;
    Ok(SavedFact {
        identity: environment::FactIdentity {
            subject: subject(&subject_type, subject_path)?,
            key,
        },
        value: FactValue::Text(value),
        since: time(since_ms),
        observed: time(observed_ms),
    })
}

fn value_column(value: &FactValue) -> &str {
    match value {
        FactValue::Text(text) => text,
    }
}

fn subject_columns(subject: &Subject) -> (&'static str, &str) {
    match subject {
        Subject::Folder { path } => ("folder", path),
    }
}

fn subject(subject_type: &str, path: String) -> Result<Subject, String> {
    match subject_type {
        "folder" => Ok(Subject::Folder { path }),
        other => Err(format!("saved facts: unknown subject type \"{other}\"")),
    }
}

fn milliseconds(time: SystemTime) -> i64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map(|since| since.as_millis() as i64)
        .unwrap_or_default()
}

fn time(milliseconds: i64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_millis(milliseconds.max(0) as u64)
}

fn complaint(error: rusqlite::Error) -> String {
    format!("saved facts: {error}")
}
