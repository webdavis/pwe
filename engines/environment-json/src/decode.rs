#[cfg(test)]
mod tests;

use environment::{FactValue, Subject};
use serde_json::Value;

pub fn decode_value(raw: &str) -> Result<FactValue, String> {
    let json: Value = serde_json::from_str(raw).map_err(|_| format!("unreadable value: {raw}"))?;
    value(json).ok_or_else(|| format!("unknown value: {raw}"))
}

fn value(json: Value) -> Option<FactValue> {
    match json {
        Value::String(text) => Some(FactValue::Text(text)),
        Value::Number(number) => number.as_f64().map(FactValue::Number),
        Value::Object(pieces) => pieces
            .into_iter()
            .map(|(name, piece)| Some((name, value(piece)?)))
            .collect::<Option<_>>()
            .map(FactValue::Pieces),
        _ => None,
    }
}

pub fn decode_subject(raw: &str) -> Result<Subject, String> {
    serde_json::from_str(raw)
        .ok()
        .and_then(|json: Value| subject(&json))
        .ok_or_else(|| format!("unknown subject: {raw}"))
}

fn subject(json: &Value) -> Option<Subject> {
    let part = |name: &str| json.get(name)?.as_str().map(str::to_string);
    match json.get("type")?.as_str()? {
        "account" => Some(Subject::Account {
            provider: part("provider")?,
            account: part("account")?,
        }),
        "folder" => Some(Subject::Folder {
            path: part("path")?,
        }),
        "machine" => Some(Subject::Machine),
        "pull_request" => Some(Subject::PullRequest {
            repository: part("repository")?,
            number: json.get("number")?.as_u64()?,
        }),
        "session" => Some(Subject::Session {
            harness: part("harness")?,
            session: part("session")?,
        }),
        _ => None,
    }
}
