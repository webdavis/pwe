#[cfg(test)]
mod tests;

use crate::unknown_reason::unknown_reason;
use agent::{Agent, State};
use environment::{FactValue, to_milliseconds};
use environment_json::encode_value;

pub fn agent_json(agents: &[Agent], failures: &[String]) -> String {
    let agents: Vec<String> = agents.iter().map(encode_agent).collect();
    format!(
        r#"{{"version":1,"agents":[{}],"failures":[{}]}}"#,
        agents.join(","),
        encode_failures(failures)
    )
}

pub fn agent_history_json(session: &str, story: &[Agent], failures: &[String]) -> String {
    let states: Vec<String> = story
        .iter()
        .map(|entry| {
            let (unknown_reason, wait, error) = details(&entry.state);
            object(&[
                ("state", Some(text(word(&entry.state)))),
                ("since_ms", Some(to_milliseconds(entry.since).to_string())),
                ("unknown_reason", unknown_reason),
                ("wait", wait),
                ("error", error),
            ])
        })
        .collect();
    format!(
        r#"{{"version":1,"session":{},"states":[{}],"failures":[{}]}}"#,
        text(session),
        states.join(","),
        encode_failures(failures)
    )
}

fn encode_failures(failures: &[String]) -> String {
    let failures: Vec<String> = failures
        .iter()
        .map(|failure| object(&[("message", Some(text(failure)))]))
        .collect();
    failures.join(",")
}

fn encode_agent(agent: &Agent) -> String {
    let (unknown_reason, wait, error) = details(&agent.state);
    object(&[
        ("harness", Some(text(&agent.harness))),
        ("session", Some(text(&agent.session))),
        (
            "folder",
            agent
                .folder
                .as_ref()
                .map(|folder| text(&folder.to_string_lossy())),
        ),
        ("state", Some(text(word(&agent.state)))),
        ("since_ms", Some(to_milliseconds(agent.since).to_string())),
        ("unknown_reason", unknown_reason),
        ("name", agent.name.as_deref().map(text)),
        ("parent", agent.parent.as_deref().map(text)),
        ("wait", wait),
        ("error", error),
    ])
}

fn details(state: &State) -> (Option<String>, Option<String>, Option<String>) {
    match state {
        State::Unknown { reason } => (Some(text(&unknown_reason(reason))), None, None),
        State::Blocked { reason, tool } => (
            None,
            Some(object(&[
                ("reason", reason.as_deref().map(text)),
                ("tool", tool.as_deref().map(text)),
            ])),
            None,
        ),
        State::Error { message } => (None, None, message.as_deref().map(text)),
        _ => (None, None, None),
    }
}

fn word(state: &State) -> &'static str {
    match state {
        State::Idle => "idle",
        State::Done => "done",
        State::Working => "working",
        State::Blocked { .. } => "blocked",
        State::Error { .. } => "error",
        State::Ended => "ended",
        State::Unknown { .. } => "unknown",
    }
}

fn object(fields: &[(&str, Option<String>)]) -> String {
    let present: Vec<String> = fields
        .iter()
        .filter_map(|(name, value)| Some(format!("{}:{}", text(name), value.as_ref()?)))
        .collect();
    format!("{{{}}}", present.join(","))
}

fn text(raw: &str) -> String {
    encode_value(&FactValue::Text(raw.to_string()))
}
