mod open_waits;
mod session_events;
#[cfg(test)]
mod tests;
mod usage_events;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject, from_milliseconds, to_milliseconds,
};
use open_waits::OpenWaits;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::{Duration, SystemTime};

pub struct HarnessEventEnvironmentFactMapper {
    numbered: RefCell<HashMap<(String, String), u64>>,
    waits: RefCell<OpenWaits>,
    harness: String,
    session: String,
    last_report: Cell<Option<SystemTime>>,
}

const AGENT_REPORT: &str = "agent.report";

impl HarnessEventEnvironmentFactMapper {
    pub fn of_journal(file: impl AsRef<Path>) -> Result<Self, InspectionFailure> {
        let file = file.as_ref();
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let (harness, session) = name
            .strip_suffix(".jsonl")
            .and_then(|name| name.split_once('-'))
            .ok_or_else(|| InspectionFailure {
                identity: None,
                kind: FailureKind::Unreadable,
                message: format!("{}: not named for a session", file.display()),
            })?;
        Ok(Self {
            numbered: RefCell::default(),
            waits: RefCell::default(),
            harness: harness.to_string(),
            session: session.to_string(),
            last_report: Cell::default(),
        })
    }

    pub fn session(&self) -> Subject {
        Subject::Session {
            harness: self.harness.clone(),
            session: self.session.clone(),
        }
    }

    pub fn journal_status(&self) -> FactIdentity {
        FactIdentity {
            subject: self.session(),
            key: "journal.status".to_string(),
        }
    }

    pub fn last_report(&self) -> Option<u64> {
        self.numbered
            .borrow()
            .get(&(self.harness.clone(), self.session.clone()))
            .copied()
    }

    pub fn continue_after(&self, report: Option<u64>) {
        let journal = (self.harness.clone(), self.session.clone());
        match report {
            Some(report) => self.numbered.borrow_mut().insert(journal, report),
            None => self.numbered.borrow_mut().remove(&journal),
        };
    }

    pub fn reports(subject: &Subject) -> bool {
        matches!(subject, Subject::Session { .. } | Subject::Account { .. })
    }

    pub fn is_agent_report(identity: &FactIdentity) -> bool {
        identity.key == AGENT_REPORT
    }
}

impl EnvironmentFactMapper for HarnessEventEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        answer: &str,
        read: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let mut facts = vec![];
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
                let with_the_next = || {
                    let next = lines[place..]
                        .iter()
                        .find_map(|(_, event)| event.as_ref())?;
                    Some(next.observed)
                };
                let observed = just_after_the_last.or_else(with_the_next).unwrap_or(read);
                facts.push(EnvironmentFact {
                    identity: FactIdentity {
                        subject: self.session(),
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
                });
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
                facts.push(event.hole(expected, event.sequence - 1));
            }
            match event.facts() {
                Ok(event_facts) => {
                    facts.extend(event_facts);
                    facts.extend(waits.follow(event));
                }
                Err(unusable) => facts.push(event.unusable(unusable)),
            }
        }
        Ok(facts)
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
                (
                    "revealed_ms".to_string(),
                    FactValue::Number(to_milliseconds(self.observed) as f64),
                ),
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
