#[cfg(test)]
mod tests;

use agent::{Agent, CutOff, Said, Session, State, list};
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
        Ok(saved) => (
            list(
                agents(&saved, policy, now)
                    .into_iter()
                    .map(session_of)
                    .collect(),
            ),
            vec![],
        ),
        Err(failure) => (vec![], vec![failure.message]),
    }
}

fn session_of(agent: Agent) -> Session {
    let (said, cut_off) = match agent.state {
        State::Unknown { reason } => (
            None,
            Some(CutOff {
                since: agent.since,
                reason,
            }),
        ),
        state => (
            Some(Said {
                state,
                at: agent.since,
                since: agent.since,
            }),
            None,
        ),
    };
    Session {
        harness: agent.harness,
        session: agent.session,
        folder: agent.folder,
        name: agent.name,
        parent: agent.parent,
        ended: false,
        said,
        missed: vec![],
        cut_off,
        heard: agent.since,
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
    let (state, since) = match find(facts, "agent.state") {
        _ if !policy.allows(heard, now) => (unknown("not heard from in too long"), heard),
        None => (unknown("no report has said its state"), heard),
        Some(fact) => match known_state(fact, facts) {
            Some(state) => (state, fact.since),
            None => (
                unknown(&format!(
                    "reported a state pwe does not know: {}",
                    text(fact).unwrap_or_default()
                )),
                heard,
            ),
        },
    };
    let mut agent = Agent::new(harness.to_string(), session.to_string(), state, since);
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
