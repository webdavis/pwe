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
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, SystemTime};

#[derive(Default)]
pub struct HarnessEventEnvironmentFactMapper {
    numbered: RefCell<HashMap<(String, String), u64>>,
    waits: RefCell<OpenWaits>,
    journal: Option<Subject>,
    last_report: Cell<Option<SystemTime>>,
}

impl HarnessEventEnvironmentFactMapper {
    pub fn of_journal(file_name: &str) -> Self {
        Self {
            journal: Self::session_of(file_name),
            ..Self::default()
        }
    }

    pub fn session_of(file_name: &str) -> Option<Subject> {
        file_name
            .strip_suffix(".jsonl")
            .and_then(|name| name.split_once('-'))
            .map(|(harness, session)| Subject::Session {
                harness: harness.to_string(),
                session: session.to_string(),
            })
    }

    pub fn last_report(&self) -> Option<u64> {
        let Some(Subject::Session { harness, session }) = &self.journal else {
            return None;
        };
        self.numbered
            .borrow()
            .get(&(harness.clone(), session.clone()))
            .copied()
    }

    pub fn continue_after(&self, report: Option<u64>) {
        let Some(Subject::Session { harness, session }) = &self.journal else {
            return;
        };
        let journal = (harness.clone(), session.clone());
        match report {
            Some(report) => self.numbered.borrow_mut().insert(journal, report),
            None => self.numbered.borrow_mut().remove(&journal),
        };
    }

    pub fn reports(subject: &Subject) -> bool {
        matches!(subject, Subject::Session { .. } | Subject::Account { .. })
    }
}

impl EnvironmentFactMapper for HarnessEventEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(&self, answer: &str, read: SystemTime) -> Inspection {
        let mut inspection = Inspection::default();
        let mut numbered = self.numbered.borrow_mut();
        let mut waits = self.waits.borrow_mut();
        let lines: Vec<(&str, Option<Event>)> = answer
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| (line, Event::read(line)))
            .collect();
        for (place, (line, event)) in lines.iter().enumerate() {
            let Some(event) = event else {
                let detail = format!("unreadable line: {line}");
                let just_after_the_last = self
                    .last_report
                    .get()
                    .map(|before| before + Duration::from_millis(1));
                let just_before_the_next = || {
                    let next = lines[place..]
                        .iter()
                        .find_map(|(_, event)| event.as_ref())?;
                    next.observed.checked_sub(Duration::from_millis(1))
                };
                let observed = just_after_the_last
                    .or_else(just_before_the_next)
                    .unwrap_or(read);
                match &self.journal {
                    Some(subject) => inspection.facts.push(EnvironmentFact {
                        identity: FactIdentity {
                            subject: subject.clone(),
                            key: "journal.unusable_report".to_string(),
                        },
                        value: Unusable {
                            kind: "unreadable_line",
                            detail,
                            about_usage: false,
                        }
                        .value(),
                        observed,
                        since: None,
                    }),
                    None => inspection.failures.push(InspectionFailure {
                        identity: None,
                        kind: FailureKind::Unreadable,
                        message: format!("journal: {detail}"),
                    }),
                }
                continue;
            };
            self.last_report.set(Some(event.observed));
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
                    inspection.facts.extend(waits.follow(event));
                }
                Err(unusable) => inspection.facts.push(event.unusable(unusable)),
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

impl Unusable {
    fn value(self) -> FactValue {
        FactValue::Pieces(BTreeMap::from([
            ("kind".to_string(), FactValue::Text(self.kind.to_string())),
            ("detail".to_string(), FactValue::Text(self.detail)),
        ]))
    }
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
            if unusable.about_usage {
                "journal.unusable_usage_report"
            } else {
                "journal.unusable_report"
            },
            unusable.value(),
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
