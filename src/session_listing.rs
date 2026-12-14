#[cfg(test)]
mod tests;

use agent::{Agent, Listing, State, list};
use environment::{FactValue, SavedFact, SourceFailure, Subject};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::SystemTime;

pub fn session_listing(saved: Result<Vec<SavedFact>, SourceFailure>, now: SystemTime) -> Listing {
    match saved {
        Ok(saved) => list(agents(&saved), vec![], now),
        Err(failure) => list(vec![], vec![failure.message], now),
    }
}

fn agents(saved: &[SavedFact]) -> Vec<Agent> {
    let mut sessions: BTreeMap<(&str, &str), Vec<&SavedFact>> = BTreeMap::new();
    for fact in saved {
        if let Subject::Session { harness, session } = &fact.identity.subject {
            sessions.entry((harness, session)).or_default().push(fact);
        }
    }
    sessions
        .into_iter()
        .filter_map(|((harness, session), facts)| agent(harness, session, &facts))
        .collect()
}

fn agent(harness: &str, session: &str, facts: &[&SavedFact]) -> Option<Agent> {
    if find(facts, "session.state").and_then(text) != Some("live") {
        return None;
    }
    let state = find(facts, "agent.state")?;
    let state_word = text(state)?;
    let mut agent = Agent::new(
        harness.to_string(),
        session.to_string(),
        match state_word {
            "idle" => State::Idle,
            "working" => State::Working,
            "blocked" => State::Blocked,
            "done" => State::Done,
            "error" => State::Error,
            _ => return None,
        },
        state.since,
    );
    agent.folder = Some(PathBuf::from(
        find(facts, "agent.folder")
            .and_then(text)
            .unwrap_or_default(),
    ));
    Some(agent)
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
