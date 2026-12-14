#[cfg(test)]
mod tests;

use super::Event;
use environment::{EnvironmentFact, FactValue};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn facts(event: &Event) -> Option<Vec<EnvironmentFact>> {
    Some(match event.text("event")? {
        "session_start" => {
            let mut facts = vec![
                event.fact("session.state", FactValue::Text("live".to_string())),
                state(event, "idle"),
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
            facts
        }
        "tool_execution_start" => vec![tool_call(event, "running")],
        "tool_execution_end" => {
            let failed = event.json.get("failed").and_then(Value::as_bool);
            vec![tool_call(
                event,
                if failed == Some(true) {
                    "failed"
                } else {
                    "finished"
                },
            )]
        }
        "agent_start" => vec![state(event, "working")],
        "agent_end" => match event.text("outcome") {
            Some("error") => [state(event, "error")]
                .into_iter()
                .chain(
                    event
                        .text("error")
                        .map(|error| event.fact("agent.error", FactValue::Text(error.to_string()))),
                )
                .collect(),
            Some("aborted") => vec![state(event, "idle")],
            _ => vec![state(event, "done")],
        },
        "user_wait_start" => vec![state(event, "blocked"), wait(event)],
        "user_wait_end" => Vec::new(),
        "session_shutdown" => {
            vec![event.fact("session.state", FactValue::Text("ended".to_string()))]
        }
        _ => return None,
    })
}

pub fn state(event: &Event, state: &str) -> EnvironmentFact {
    event.fact("agent.state", FactValue::Text(state.to_string()))
}

fn tool_call(event: &Event, state: &str) -> EnvironmentFact {
    let mut pieces = named(event, ["call", "tool", "command"]);
    pieces.insert("state".to_string(), FactValue::Text(state.to_string()));
    event.fact("agent.tool_call", FactValue::Pieces(pieces))
}

pub fn wait(event: &Event) -> EnvironmentFact {
    event.fact(
        "agent.wait",
        FactValue::Pieces(named(event, ["reason", "call", "tool"])),
    )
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
