#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, Inspection};
use std::time::SystemTime;

pub fn encode(inspection: &Inspection) -> String {
    let facts: Vec<String> = inspection.facts.iter().map(encode_fact).collect();
    let failures: Vec<String> = inspection
        .failures
        .iter()
        .map(|failure| text(failure))
        .collect();
    format!(
        r#"{{"version":1,"facts":[{}],"failures":[{}]}}"#,
        facts.join(","),
        failures.join(",")
    )
}

fn encode_fact(fact: &EnvironmentFact) -> String {
    format!(
        r#"{{"key":{},"value":{},"observed_ms":{}}}"#,
        text(&fact.identity.key),
        text(&fact.value),
        milliseconds(fact.observed)
    )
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

fn milliseconds(time: SystemTime) -> u128 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
