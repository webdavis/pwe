mod open_waits;
mod session_events;
#[cfg(test)]
mod tests;
mod usage_events;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind, Inspection,
    InspectionFailure, Subject, from_milliseconds,
};
use open_waits::OpenWaits;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::time::SystemTime;

#[derive(Default)]
pub struct HarnessEventEnvironmentFactMapper {
    numbered: RefCell<HashMap<(String, String), u64>>,
    waits: RefCell<OpenWaits>,
}

impl HarnessEventEnvironmentFactMapper {
    pub fn reports(subject: &Subject) -> bool {
        matches!(subject, Subject::Session { .. } | Subject::Account { .. })
    }
}

impl EnvironmentFactMapper for HarnessEventEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(&self, answer: &str, _observed: SystemTime) -> Inspection {
        let mut inspection = Inspection::default();
        let mut numbered = self.numbered.borrow_mut();
        let mut waits = self.waits.borrow_mut();
        for line in answer.lines().filter(|line| !line.trim().is_empty()) {
            let Some(event) = Event::read(line) else {
                inspection.failures.push(InspectionFailure {
                    identity: None,
                    kind: FailureKind::Unreadable,
                    message: format!("journal: unreadable line: {line}"),
                });
                continue;
            };
            let last = numbered.insert(
                (event.harness.clone(), event.session.clone()),
                event.sequence,
            );
            let expected = last
                .filter(|last| event.sequence > *last)
                .map_or(1, |last| last + 1);
            if event.sequence > expected {
                inspection
                    .facts
                    .push(event.hole(expected, event.sequence - 1));
            }
            match event.facts() {
                Ok(facts) => {
                    inspection.facts.extend(facts);
                    inspection.facts.extend(waits.follow(&event));
                }
                Err(unusable)
                    if [
                        "unknown_version",
                        "report_failed",
                        "unknown_outcome",
                        "unreadable_usage",
                    ]
                    .contains(&unusable.kind) =>
                {
                    inspection.facts.push(event.unusable(unusable))
                }
                Err(unusable) => inspection.failures.push(InspectionFailure {
                    identity: None,
                    kind: FailureKind::Unreadable,
                    message: format!("journal: {}", unusable.detail),
                }),
            }
        }
        inspection
    }
}

struct Unusable {
    kind: &'static str,
    detail: String,
    about_usage: bool,
}

struct Event {
    json: Value,
    harness: String,
    session: String,
    sequence: u64,
    observed: SystemTime,
}

impl Event {
    fn read(line: &str) -> Option<Self> {
        let json: Value = serde_json::from_str(line).ok()?;
        Some(Self {
            harness: json.get("harness")?.as_str()?.to_string(),
            session: json.get("session")?.as_str()?.to_string(),
            sequence: json.get("sequence")?.as_u64()?,
            observed: from_milliseconds(json.get("at_ms")?.as_u64()?),
            json,
        })
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.json.get(name)?.as_str()
    }

    fn fact(&self, key: &str, value: FactValue) -> EnvironmentFact {
        EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Session {
                    harness: self.harness.clone(),
                    session: self.session.clone(),
                },
                key: key.to_string(),
            },
            value,
            observed: self.observed,
            since: None,
        }
    }

    fn hole(&self, first: u64, last: u64) -> EnvironmentFact {
        self.fact(
            "journal.hole",
            FactValue::Pieces(BTreeMap::from([
                ("first".to_string(), FactValue::Number(first as f64)),
                ("last".to_string(), FactValue::Number(last as f64)),
            ])),
        )
    }

    fn unusable(&self, unusable: Unusable) -> EnvironmentFact {
        self.fact(
            "journal.unusable_report",
            FactValue::Pieces(BTreeMap::from([
                (
                    "kind".to_string(),
                    FactValue::Text(unusable.kind.to_string()),
                ),
                ("detail".to_string(), FactValue::Text(unusable.detail)),
            ])),
        )
    }

    fn facts(&self) -> Result<Vec<EnvironmentFact>, Unusable> {
        let version = self.json.get("version").unwrap_or(&Value::Null);
        if version.as_u64() != Some(1) {
            return Err(Unusable {
                kind: "unknown_version",
                detail: format!("unknown version {version}"),
                about_usage: false,
            });
        }
        match self.text("event") {
            Some("usage") => usage_events::facts(self),
            Some("report_failed") => Err(Unusable {
                kind: "report_failed",
                detail: format!(
                    "{} session {} could not report {}: {}",
                    self.harness,
                    self.session,
                    self.json.get("failed_event").unwrap_or(&Value::Null),
                    self.json.get("error").unwrap_or(&Value::Null)
                ),
                about_usage: self.text("failed_event") == Some("usage"),
            }),
            _ => session_events::facts(self),
        }
    }
}
