#[cfg(test)]
mod tests;

use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Inspection, InspectionFailure,
    Subject,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, SystemTime};

#[derive(Default)]
pub struct HarnessEventFactMapper {
    numbered: RefCell<HashMap<(String, String), u64>>,
}

impl EnvironmentFactMapper for HarnessEventFactMapper {
    fn names(&self) -> Option<FactIdentity> {
        None
    }

    fn map(&self, answer: &str, _observed: SystemTime) -> Inspection {
        let mut inspection = Inspection::default();
        let mut numbered = self.numbered.borrow_mut();
        for line in answer.lines().filter(|line| !line.trim().is_empty()) {
            let event = Event::read(line);
            if let Some(event) = &event {
                let last = numbered.insert(
                    (event.harness.clone(), event.session.clone()),
                    event.sequence,
                );
                if let Some(last) = last.filter(|last| event.sequence > last + 1) {
                    inspection.failures.push(InspectionFailure {
                        identity: None,
                        message: format!(
                            "journal: session {} lost events {} to {}",
                            event.session,
                            last + 1,
                            event.sequence - 1
                        ),
                    });
                }
            }
            let read = event
                .ok_or_else(|| format!("unreadable line: {line}"))
                .and_then(|event| event.facts());
            match read {
                Ok(facts) => inspection.facts.extend(facts),
                Err(trouble) => inspection.failures.push(InspectionFailure {
                    identity: None,
                    message: format!("journal: {trouble}"),
                }),
            }
        }
        inspection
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
            observed: SystemTime::UNIX_EPOCH + Duration::from_millis(json.get("at_ms")?.as_u64()?),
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
        }
    }

    fn state(&self, state: &str) -> EnvironmentFact {
        self.fact("agent.state", FactValue::Text(state.to_string()))
    }

    fn tool_call(&self, state: &str) -> EnvironmentFact {
        let mut pieces =
            BTreeMap::from([("state".to_string(), FactValue::Text(state.to_string()))]);
        for name in ["call", "tool", "command"] {
            if let Some(text) = self.text(name) {
                pieces.insert(name.to_string(), FactValue::Text(text.to_string()));
            }
        }
        self.fact("agent.tool_call", FactValue::Pieces(pieces))
    }

    fn usage(&self) -> Result<Vec<EnvironmentFact>, String> {
        let unreadable = || "unreadable usage report".to_string();
        let subject = Subject::Account {
            provider: self.text("provider").ok_or_else(unreadable)?.to_string(),
            account: self.text("account").ok_or_else(unreadable)?.to_string(),
        };
        let about = |key: String, value: FactValue| EnvironmentFact {
            identity: FactIdentity {
                subject: subject.clone(),
                key,
            },
            value,
            observed: self.observed,
        };
        let mut facts = vec![];
        if self.json.get("in_use").and_then(Value::as_bool) == Some(true) {
            let Subject::Account { provider, account } = &subject else {
                return Err(unreadable());
            };
            facts.push(self.fact(
                "agent.account",
                FactValue::Pieces(BTreeMap::from([
                    ("provider".to_string(), FactValue::Text(provider.clone())),
                    ("account".to_string(), FactValue::Text(account.clone())),
                ])),
            ));
        }
        if let Some(plan) = self.text("plan") {
            facts.push(about(
                "quota.plan".to_string(),
                FactValue::Text(plan.to_string()),
            ));
        }
        let windows = self.json.get("windows").and_then(Value::as_array);
        for window in windows.ok_or_else(unreadable)? {
            let id = window
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(unreadable)?;
            let key = match window.get("tier").and_then(Value::as_str) {
                Some(tier) => format!("quota.{id}.{tier}"),
                None => format!("quota.{id}"),
            };
            let mut pieces = BTreeMap::new();
            for name in ["used_percent", "duration_ms", "resets_at_ms"] {
                if let Some(number) = window.get(name).and_then(Value::as_f64) {
                    pieces.insert(name.to_string(), FactValue::Number(number));
                }
            }
            if !pieces.contains_key("used_percent") {
                return Err(unreadable());
            }
            facts.push(about(key, FactValue::Pieces(pieces)));
        }
        Ok(facts)
    }

    fn facts(&self) -> Result<Vec<EnvironmentFact>, String> {
        let version = self.json.get("version").unwrap_or(&Value::Null);
        if version.as_u64() != Some(1) {
            return Err(format!("unknown version {version}"));
        }
        Ok(match self.text("event") {
            Some("session_start") => {
                let mut facts = vec![
                    self.fact("session.state", FactValue::Text("live".to_string())),
                    self.state("idle"),
                ];
                for (key, name) in [
                    ("agent.folder", "folder"),
                    ("agent.name", "agent"),
                    ("agent.parent", "parent"),
                ] {
                    if let Some(text) = self.text(name) {
                        facts.push(self.fact(key, FactValue::Text(text.to_string())));
                    }
                }
                facts
            }
            Some("tool_execution_start") => vec![self.tool_call("running")],
            Some("tool_execution_end") => {
                let failed = self.json.get("failed").and_then(Value::as_bool);
                vec![self.tool_call(if failed == Some(true) {
                    "failed"
                } else {
                    "finished"
                })]
            }
            Some("usage") => self.usage()?,
            Some("agent_start") => vec![self.state("working")],
            Some("agent_end") => vec![self.state("done")],
            Some("session_shutdown") => {
                vec![self.fact("session.state", FactValue::Text("ended".to_string()))]
            }
            Some("report_failed") => {
                return Err(format!(
                    "{} session {} could not report {}: {}",
                    self.harness,
                    self.session,
                    self.json.get("failed_event").unwrap_or(&Value::Null),
                    self.json.get("error").unwrap_or(&Value::Null)
                ));
            }
            other => return Err(format!("unknown event \"{}\"", other.unwrap_or_default())),
        })
    }
}
