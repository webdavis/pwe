#[cfg(test)]
mod tests;

use agent::{Agent, CutOff, Missed, Process, Said, Session, State, list};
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
        Ok(saved) => (list(sessions(&saved, policy, now)), vec![]),
        Err(failure) => (vec![], vec![failure.message]),
    }
}

fn sessions(saved: &[SavedFact], policy: FactCachePolicy, now: SystemTime) -> Vec<Session> {
    let mut sessions: BTreeMap<(&str, &str), Vec<&SavedFact>> = BTreeMap::new();
    for fact in saved {
        if let Subject::Session { harness, session } = &fact.identity.subject {
            sessions.entry((harness, session)).or_default().push(fact);
        }
    }
    sessions
        .into_iter()
        .filter_map(|((harness, session), facts)| session_of(harness, session, &facts, policy, now))
        .collect()
}

fn session_of(
    harness: &str,
    session: &str,
    facts: &[&SavedFact],
    policy: FactCachePolicy,
    now: SystemTime,
) -> Option<Session> {
    let ended = text_of(facts, "session.state")? == "ended";
    let heard = facts
        .iter()
        .filter(|fact| !fact.identity.key.starts_with("journal."))
        .map(|fact| fact.observed)
        .max()?;
    let mut missed = vec![];
    let said = find(facts, "agent.state").and_then(|fact| match known_state(fact, facts) {
        Some(state) => Some(Said {
            state,
            at: fact.observed,
            since: fact.since,
        }),
        None => {
            missed.push(Missed {
                at: fact.observed,
                reason: format!(
                    "reported a state pwe does not know: {}",
                    text(fact).unwrap_or_default()
                ),
            });
            None
        }
    });
    if let Some(hole) = find(facts, "journal.hole")
        && let Some(first) = number_piece(hole, "first")
        && let Some(last) = number_piece(hole, "last")
    {
        missed.push(Missed {
            at: hole.observed,
            reason: if first == last {
                format!("report {first} was not received")
            } else {
                format!("reports {first} to {last} were not received")
            },
        });
    }
    if let Some(unusable) = find(facts, "journal.unusable_report")
        && let Some(detail) = piece_of(facts, "journal.unusable_report", "detail")
    {
        missed.push(Missed {
            at: unusable.observed,
            reason: format!("a report could not be used: {detail}"),
        });
    }
    let unreadable = find(facts, "journal.status")
        .filter(|_| piece_of(facts, "journal.status", "state").as_deref() == Some("unreadable"))
        .map(|status| CutOff {
            since: status.since,
            reason: format!(
                "its journal cannot be read: {}",
                piece_of(facts, "journal.status", "reason").unwrap_or_default()
            ),
        });
    let cut_off = unreadable.or_else(|| {
        (!policy.allows(heard, now)).then(|| CutOff {
            since: heard,
            reason: "not heard from in too long".to_string(),
        })
    });
    Some(Session {
        harness: harness.to_string(),
        session: session.to_string(),
        folder: text_of(facts, "agent.folder").map(PathBuf::from),
        name: text_of(facts, "agent.name").map(str::to_string),
        parent: text_of(facts, "agent.parent").map(str::to_string),
        ended,
        said,
        missed,
        cut_off,
        heard,
        process: match find(facts, "session.process_state") {
            Some(state) if text(state) == Some("gone") => Process::Gone { since: state.since },
            _ if find(facts, "session.process").is_some() => Process::Running,
            _ => Process::Unreported,
        },
    })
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

fn number_piece(fact: &SavedFact, name: &str) -> Option<u64> {
    match &fact.value {
        FactValue::Pieces(pieces) => match pieces.get(name)? {
            FactValue::Number(number) => Some(*number as u64),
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
