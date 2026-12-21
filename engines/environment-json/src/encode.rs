#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, FactValue, FailureKind, Inspection, InspectionFailure, SavedFact, Subject,
    to_milliseconds,
};

pub fn encode(inspection: &Inspection) -> String {
    let facts: Vec<String> = inspection.facts.iter().map(encode_fact).collect();
    let failures: Vec<String> = inspection.failures.iter().map(encode_failure).collect();
    format!(
        r#"{{"version":1,"facts":[{}],"failures":[{}]}}"#,
        facts.join(","),
        failures.join(",")
    )
}

pub fn encode_history(history: &[SavedFact]) -> String {
    let saved: Vec<String> = history
        .iter()
        .map(|saved| {
            format!(
                r#"{{"subject":{},"key":{},"value":{},"since_ms":{},"observed_ms":{}}}"#,
                encode_subject(&saved.identity.subject),
                text(&saved.identity.key),
                encode_value(&saved.value),
                to_milliseconds(saved.since),
                to_milliseconds(saved.observed)
            )
        })
        .collect();
    format!(r#"{{"version":1,"history":[{}]}}"#, saved.join(","))
}

fn encode_fact(fact: &EnvironmentFact) -> String {
    let since = fact
        .since
        .map(|since| format!(r#""since_ms":{},"#, to_milliseconds(since)))
        .unwrap_or_default();
    format!(
        r#"{{"subject":{},"key":{},"value":{},{since}"observed_ms":{}}}"#,
        encode_subject(&fact.identity.subject),
        text(&fact.identity.key),
        encode_value(&fact.value),
        to_milliseconds(fact.observed)
    )
}

fn encode_failure(failure: &InspectionFailure) -> String {
    let kind = text(kind_name(failure.kind));
    match &failure.identity {
        Some(identity) => format!(
            r#"{{"subject":{},"key":{},"kind":{kind},"message":{}}}"#,
            encode_subject(&identity.subject),
            text(&identity.key),
            text(&failure.message)
        ),
        None => format!(r#"{{"kind":{kind},"message":{}}}"#, text(&failure.message)),
    }
}

fn kind_name(kind: FailureKind) -> &'static str {
    match kind {
        FailureKind::Unavailable => "unavailable",
        FailureKind::Refused => "refused",
        FailureKind::Unreadable => "unreadable",
        FailureKind::Lost => "lost",
        FailureKind::Unsaved => "unsaved",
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
