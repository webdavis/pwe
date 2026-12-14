#[cfg(test)]
mod tests;

use crate::{EnvironmentFact, Inspection};
use std::time::SystemTime;

pub fn encode(inspection: &Inspection) -> String {
    let facts: Vec<String> = inspection.facts.iter().map(encode_fact).collect();
    let failures: Vec<String> = inspection
        .failures
        .iter()
        .map(|failure| format!(r#""{failure}""#))
        .collect();
    format!(
        r#"{{"version":1,"facts":[{}],"failures":[{}]}}"#,
        facts.join(","),
        failures.join(",")
    )
}

fn encode_fact(fact: &EnvironmentFact) -> String {
    format!(
        r#"{{"key":"{}","value":"{}","observed_ms":{}}}"#,
        fact.key,
        fact.value,
        milliseconds(fact.observed)
    )
}

fn milliseconds(time: SystemTime) -> u128 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
