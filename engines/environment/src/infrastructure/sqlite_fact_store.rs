mod saved_fact_text;
#[cfg(test)]
mod tests;

use crate::{
    FactChange, FactIdentity, FactStore, FailureKind, SavedFact, SourceFailure, from_milliseconds,
    to_milliseconds,
};
use rusqlite::{Connection, Params, Row, params};
use saved_fact_text::{decode_subject, decode_value, encode_subject, encode_value};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

const PATIENCE: Duration = Duration::from_secs(5);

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

const NEWEST_OF: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE subject = ?1 AND key = ?2
    ORDER BY id DESC
    LIMIT 1
";

const NEWEST: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE id IN (SELECT MAX(id) FROM saved_facts GROUP BY subject, key)
    ORDER BY id
";

const BETWEEN: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE observed_ms >= ?1 AND since_ms <= ?2
    ORDER BY id
";

const HISTORY_OF: &str = "
    SELECT subject, key, value, since_ms, observed_ms
    FROM saved_facts
    WHERE subject = ?1 AND key = ?2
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
    connection: OnceCell<Result<Connection, SourceFailure>>,
}

impl SQLiteFactStore {
    pub fn at(path: Option<PathBuf>) -> Self {
        Self {
            path,
            connection: OnceCell::new(),
        }
    }

    fn connection(&self) -> Result<&Connection, SourceFailure> {
        self.connection
            .get_or_init(|| match &self.path {
                Some(path) => {
                    if let Some(folder) = path.parent() {
                        std::fs::create_dir_all(folder)
                            .map_err(|error| unavailable(format!("saved facts: {error}")))?;
                    }
                    prepared(Connection::open(path))
                }
                None => Err(unavailable(
                    "saved facts: no folder to keep them in".to_string(),
                )),
            })
            .as_ref()
            .map_err(SourceFailure::clone)
    }
}

fn prepared(opened: rusqlite::Result<Connection>) -> Result<Connection, SourceFailure> {
    opened
        .and_then(|connection| {
            connection.busy_timeout(PATIENCE)?;
            patiently(|| connection.pragma_update(None, "journal_mode", "WAL"))?;
            connection.execute_batch(SCHEMA)?;
            Ok(connection)
        })
        .map_err(complaint)
}

fn patiently(step: impl Fn() -> rusqlite::Result<()>) -> rusqlite::Result<()> {
    let started = Instant::now();
    loop {
        match step() {
            Err(rusqlite::Error::SqliteFailure(failure, _))
                if failure.code == rusqlite::ErrorCode::DatabaseBusy
                    && started.elapsed() < PATIENCE =>
            {
                std::thread::sleep(Duration::from_millis(1));
            }
            answered => return answered,
        }
    }
}

impl FactStore for SQLiteFactStore {
    fn retrieve(&self) -> Result<Vec<SavedFact>, SourceFailure> {
        saved(self.connection()?, NEWEST, [])
    }

    fn insert(
        &self,
        changes: &dyn Fn(Vec<SavedFact>) -> Vec<FactChange>,
    ) -> Result<(), SourceFailure> {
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
                                to_milliseconds(fact.observed) as i64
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
                                to_milliseconds(*observed) as i64
                            ],
                        )
                        .map_err(complaint)?;
                }
            }
        }
        transaction.commit().map_err(complaint)
    }

    fn retrieve_between(
        &self,
        since: SystemTime,
        until: SystemTime,
    ) -> Result<Vec<SavedFact>, SourceFailure> {
        saved(
            self.connection()?,
            BETWEEN,
            [to_milliseconds(since) as i64, to_milliseconds(until) as i64],
        )
    }

    fn retrieve_newest(&self, identity: &FactIdentity) -> Result<Option<SavedFact>, SourceFailure> {
        let newest = saved(
            self.connection()?,
            NEWEST_OF,
            params![encode_subject(&identity.subject), identity.key],
        )?;
        Ok(newest.into_iter().next())
    }

    fn retrieve_history(&self, identity: &FactIdentity) -> Result<Vec<SavedFact>, SourceFailure> {
        saved(
            self.connection()?,
            HISTORY_OF,
            params![encode_subject(&identity.subject), identity.key],
        )
    }
}

fn saved(
    connection: &Connection,
    query: &str,
    parameters: impl Params,
) -> Result<Vec<SavedFact>, SourceFailure> {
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

fn saved_fact(columns: Columns) -> Result<SavedFact, SourceFailure> {
    let (subject, key, value, since_ms, observed_ms) = columns;
    let unreadable = |error: String| SourceFailure {
        kind: FailureKind::Unreadable,
        message: format!("saved facts: {error}"),
    };
    Ok(SavedFact {
        identity: FactIdentity {
            subject: decode_subject(&subject).map_err(unreadable)?,
            key,
        },
        value: decode_value(&value).map_err(unreadable)?,
        since: from_milliseconds(since_ms.max(0) as u64),
        observed: from_milliseconds(observed_ms.max(0) as u64),
    })
}

fn complaint(error: rusqlite::Error) -> SourceFailure {
    unavailable(format!("saved facts: {error}"))
}

fn unavailable(message: String) -> SourceFailure {
    SourceFailure {
        kind: FailureKind::Unavailable,
        message,
    }
}
