#[cfg(test)]
mod tests;

use environment::{FactChange, FactHistory, FactStore, SavedFact};
use environment_json::{decode_subject, decode_value, encode_subject, encode_value};
use rusqlite::{Connection, Params, Row, params};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS saved_facts (
        id INTEGER PRIMARY KEY,
        subject TEXT NOT NULL,
        key TEXT NOT NULL,
        value TEXT NOT NULL,
        since_ms INTEGER NOT NULL,
        observed_ms INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS saved_facts_identity
        ON saved_facts (subject, key, id);
";

const NEWEST: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE id IN (SELECT MAX(id) FROM saved_facts GROUP BY subject, key)
    ORDER BY id
";

const SINCE: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE observed_ms >= ?1
    ORDER BY id
";

const BEGIN: &str = "
    INSERT INTO saved_facts (subject, key, value, since_ms, observed_ms)
    VALUES (?1, ?2, ?3, ?4, ?4)
";

const CONTINUE: &str = "
    UPDATE saved_facts SET observed_ms = ?3
    WHERE id = (
        SELECT MAX(id) FROM saved_facts
        WHERE subject = ?1 AND key = ?2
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
            connection.busy_timeout(Duration::from_secs(5))?;
            connection.pragma_update(None, "journal_mode", "WAL")?;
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
                    transaction
                        .execute(
                            BEGIN,
                            params![
                                encode_subject(&fact.identity.subject),
                                fact.identity.key,
                                encode_value(&fact.value),
                                milliseconds(fact.observed)
                            ],
                        )
                        .map_err(complaint)?;
                }
                FactChange::Continued { identity, observed } => {
                    transaction
                        .execute(
                            CONTINUE,
                            params![
                                encode_subject(&identity.subject),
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

type Columns = (String, String, String, i64, i64);

fn columns(row: &Row) -> rusqlite::Result<Columns> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn saved_fact(columns: Columns) -> Result<SavedFact, String> {
    let (subject, key, value, since_ms, observed_ms) = columns;
    let unreadable = |error: String| format!("saved facts: {error}");
    Ok(SavedFact {
        identity: environment::FactIdentity {
            subject: decode_subject(&subject).map_err(unreadable)?,
            key,
        },
        value: decode_value(&value).map_err(unreadable)?,
        since: time(since_ms),
        observed: time(observed_ms),
    })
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
