#[cfg(test)]
mod tests;

use agent::{Agent, State, list};
use environment::{FactCachePolicy, FactValue, SavedFact, SourceFailure, Subject};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::SystemTime;

pub fn session_listing(
    saved: Result<Vec<SavedFact>, SourceFailure>,
    policy: FactCachePolicy,
    now: SystemTime,
) -> (Vec<Agent>, Vec<String>) {
    match saved {
        Ok(saved) => (list(agents(&saved, policy, now)), vec![]),
        Err(failure) => (vec![], vec![failure.message]),
    }
}

fn agents(saved: &[SavedFact], policy: FactCachePolicy, now: SystemTime) -> Vec<Agent> {
    let mut sessions: BTreeMap<(&str, &str), Vec<&SavedFact>> = BTreeMap::new();
    for fact in saved {
        if let Subject::Session { harness, session } = &fact.identity.subject {
            sessions.entry((harness, session)).or_default().push(fact);
        }
    }
    sessions
        .into_iter()
        .filter_map(|((harness, session), facts)| agent(harness, session, &facts, policy, now))
        .collect()
}

fn agent(
    harness: &str,
    session: &str,
    facts: &[&SavedFact],
    policy: FactCachePolicy,
    now: SystemTime,
) -> Option<Agent> {
    if text_of(facts, "session.state") != Some("live") {
        return None;
    }
    let heard = facts.iter().map(|fact| fact.observed).max()?;
    let mut agent = Agent::new(harness.to_string(), session.to_string(), unknown(""), heard);
    match find(facts, "agent.state") {
        None => agent.state = unknown("no report has said its state"),
        Some(fact) => {
            if policy.allows(heard, now) {
                match known_state(fact, facts) {
                    Some(state) => {
                        agent.state = state;
                        agent.since = fact.since;
                    }
                    None => {
                        agent.state = unknown(&format!(
                            "reported a state pwe does not know: {}",
                            text(fact).unwrap_or_default()
                        ))
                    }
                }
            }
        }
    }
    agent.folder = text_of(facts, "agent.folder").map(PathBuf::from);
    agent.name = text_of(facts, "agent.name").map(str::to_string);
    agent.parent = text_of(facts, "agent.parent").map(str::to_string);
    Some(agent)
}

fn unknown(reason: &str) -> State {
    State::Unknown {
        reason: reason.to_string(),
    }
}

fn known_state(state: &SavedFact, facts: &[&SavedFact]) -> Option<State> {
    match text(state)? {
        "idle" => Some(State::Idle),
        "working" => Some(State::Working),
        "blocked" => Some(State::Blocked {
            reason: piece_of(facts, "agent.wait", "reason"),
            tool: piece_of(facts, "agent.wait", "tool"),
        }),
        "done" => Some(State::Done),
        "error" => Some(State::Error {
            message: find(facts, "agent.error")
                .filter(|error| error.observed >= state.since)
                .and_then(text)
                .map(str::to_string),
        }),
        _ => None,
    }
}

fn text_of<'a>(facts: &[&'a SavedFact], key: &str) -> Option<&'a str> {
    find(facts, key).and_then(text)
}

fn piece_of(facts: &[&SavedFact], key: &str, name: &str) -> Option<String> {
    match &find(facts, key)?.value {
        FactValue::Pieces(pieces) => match pieces.get(name)? {
            FactValue::Text(text) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn find<'a>(facts: &[&'a SavedFact], key: &str) -> Option<&'a SavedFact> {
    facts.iter().find(|fact| fact.identity.key == key).copied()
}

fn text(fact: &SavedFact) -> Option<&str> {
    match &fact.value {
        FactValue::Text(text) => Some(text),
        _ => None,
    }
}
