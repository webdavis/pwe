#[cfg(test)]
mod tests;

use super::{Event, Unusable};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn facts(event: &Event) -> Result<Vec<EnvironmentFact>, Unusable> {
    let unreadable = || Unusable {
        kind: "unreadable_usage",
        detail: "unreadable usage report".to_string(),
        about_usage: true,
    };
    let subject = Subject::Account {
        provider: event.text("provider").ok_or_else(unreadable)?.to_string(),
        account: event.text("account").ok_or_else(unreadable)?.to_string(),
    };
    let about = |key: String, value: FactValue| EnvironmentFact {
        identity: FactIdentity {
            subject: subject.clone(),
            key,
        },
        value,
        observed: event.observed,
        since: None,
    };
    let mut facts = vec![];
    if event.json.get("in_use").and_then(Value::as_bool) == Some(true) {
        let Subject::Account { provider, account } = &subject else {
            return Err(unreadable());
        };
        facts.push(event.fact(
            "agent.account",
            FactValue::Pieces(BTreeMap::from([
                ("provider".to_string(), FactValue::Text(provider.clone())),
                ("account".to_string(), FactValue::Text(account.clone())),
            ])),
        ));
    }
    if let Some(plan) = event.text("plan") {
        facts.push(about(
            "quota.plan".to_string(),
            FactValue::Text(plan.to_string()),
        ));
    }
    let windows = event.json.get("windows").and_then(Value::as_array);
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
