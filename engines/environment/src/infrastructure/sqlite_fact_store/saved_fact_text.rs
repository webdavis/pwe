#[cfg(test)]
mod tests;

use crate::{FactValue, Subject};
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

pub fn encode_value(value: &FactValue) -> String {
    match value {
        FactValue::Text(raw) => text(raw),
        FactValue::Number(number) if number.is_finite() => number.to_string(),
        FactValue::Number(_) => "null".to_string(),
        FactValue::Pieces(pieces) => {
            let named: Vec<String> = pieces
                .iter()
                .map(|(name, piece)| format!("{}:{}", text(name), encode_value(piece)))
                .collect();
            format!("{{{}}}", named.join(","))
        }
    }
}

pub fn encode_subject(subject: &Subject) -> String {
    match subject {
        Subject::Folder { path } => format!(r#"{{"type":"folder","path":{}}}"#, text(path)),
        Subject::Account { provider, account } => format!(
            r#"{{"type":"account","provider":{},"account":{}}}"#,
            text(provider),
            text(account)
        ),
        Subject::Machine => r#"{"type":"machine"}"#.to_string(),
        Subject::PullRequest { repository, number } => format!(
            r#"{{"type":"pull_request","repository":{},"number":{number}}}"#,
            text(repository)
        ),
        Subject::Session { harness, session } => format!(
            r#"{{"type":"session","harness":{},"session":{}}}"#,
            text(harness),
            text(session)
        ),
    }
}

fn text(raw: &str) -> String {
    let mut encoded = String::from('"');
    for character in raw.chars() {
        match character {
            '"' => encoded.push_str("\\\""),
            '\\' => encoded.push_str("\\\\"),
            control if u32::from(control) < 0x20 => {
                encoded.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => encoded.push(other),
        }
    }
    encoded.push('"');
    encoded
}
