#[cfg(test)]
mod tests;

use super::{AGENT_REPORT, Event, Unusable};
use environment::{EnvironmentFact, FactValue};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn facts(event: &Event) -> Result<Vec<EnvironmentFact>, Unusable> {
    Ok(match event.text("event") {
        Some("session_start") => {
            let mut facts = vec![
                event.fact("session.state", FactValue::Text("live".to_string())),
                report(event),
            ];
            for (key, name) in [
                ("agent.folder", "folder"),
                ("agent.name", "agent"),
                ("agent.parent", "parent"),
            ] {
                if let Some(text) = event.text(name) {
                    facts.push(event.fact(key, FactValue::Text(text.to_string())));
                }
            }
            facts.extend(process(event));
            facts
        }
        Some("tool_execution_start" | "tool_execution_end") => vec![tool_call(event)],
        Some("agent_start") => vec![report(event)],
        Some("agent_end") => match event.text("outcome") {
            Some("error" | "aborted" | "done") => vec![report(event)],
            other => {
                return Err(Unusable {
                    kind: "unknown_outcome",
                    detail: format!(
                        "unknown outcome \"{}\" of agent_end",
                        other.unwrap_or_default()
                    ),
                    about_usage: false,
                });
            }
        },
        Some("user_wait_start" | "user_wait_end") => vec![report(event)],
        Some("session_shutdown") => {
            vec![event.fact("session.state", FactValue::Text("ended".to_string()))]
        }
        other => {
            return Err(Unusable {
                kind: "unknown_event",
                detail: format!("unknown event \"{}\"", other.unwrap_or_default()),
                about_usage: false,
            });
        }
    })
}

fn report(event: &Event) -> EnvironmentFact {
    let pieces = named(
        event,
        ["event", "outcome", "error", "reason", "call", "tool"],
    );
    event.fact(AGENT_REPORT, numbered(event, pieces))
}

fn numbered(event: &Event, mut pieces: BTreeMap<String, FactValue>) -> FactValue {
    pieces.insert(
        "report".to_string(),
        FactValue::Number(event.sequence as f64),
    );
    FactValue::Pieces(pieces)
}

fn process(event: &Event) -> Option<EnvironmentFact> {
    let process = event.json.get("process")?;
    let pid = process.get("pid")?.as_u64()?;
    let started = process.get("started")?.as_str()?;
    Some(event.fact(
        "session.process",
        FactValue::Pieces(BTreeMap::from([
            ("pid".to_string(), FactValue::Number(pid as f64)),
            ("started".to_string(), FactValue::Text(started.to_string())),
        ])),
    ))
}

fn tool_call(event: &Event) -> EnvironmentFact {
    let mut pieces = named(event, ["event", "call", "tool", "command"]);
    if let Some(failed) = event.json.get("failed").and_then(Value::as_bool) {
        pieces.insert("failed".to_string(), FactValue::Text(failed.to_string()));
    }
    event.fact("agent.tool_call", numbered(event, pieces))
}

fn named<const N: usize>(event: &Event, names: [&str; N]) -> BTreeMap<String, FactValue> {
    names
        .into_iter()
        .filter_map(|name| {
            Some((
                name.to_string(),
                FactValue::Text(event.text(name)?.to_string()),
            ))
        })
        .collect()
}
