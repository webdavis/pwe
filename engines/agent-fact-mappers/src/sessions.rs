#[cfg(test)]
mod tests;

use agent::{CutOff, Missed, Process, Said, Session, State};
use environment::{EnvironmentFact, FactValue, Subject};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::SystemTime;

pub fn sessions(facts: &[EnvironmentFact]) -> Vec<Session> {
    let mut sessions: BTreeMap<(&str, &str), Vec<&EnvironmentFact>> = BTreeMap::new();
    for fact in facts {
        if let Subject::Session { harness, session } = &fact.identity.subject {
            sessions.entry((harness, session)).or_default().push(fact);
        }
    }
    sessions
        .into_values()
        .filter_map(|facts| session(&facts))
        .collect()
}

pub(crate) fn session(facts: &[&EnvironmentFact]) -> Option<Session> {
    let Subject::Session { harness, session } = &facts.first()?.identity.subject else {
        return None;
    };
    let ended = text_of(facts, "session.state")? == "ended";
    let heard = facts
        .iter()
        .filter(|fact| {
            !fact.identity.key.starts_with("journal.")
                && fact.identity.key != "session.process_state"
        })
        .map(|fact| fact.observed)
        .max()?;
    let mut missed = vec![];
    let said = find(facts, "agent.state").and_then(|fact| match known_state(fact, facts) {
        Some(state) => Some(Said {
            state,
            at: fact.observed,
            since: since(fact),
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
    let cut_off = find(facts, "journal.status")
        .filter(|_| piece_of(facts, "journal.status", "state").as_deref() == Some("unreadable"))
        .map(|status| CutOff {
            since: since(status),
            reason: format!(
                "its journal cannot be read: {}",
                piece_of(facts, "journal.status", "reason").unwrap_or_default()
            ),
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
            Some(state) if text(state) == Some("gone") => Process::Gone {
                since: since(state),
            },
            _ => match find(facts, "session.process") {
                Some(reported) if pid_and_start(&reported.value).is_some() => Process::Running,
                Some(_) => Process::Unreadable,
                None => Process::Unreported,
            },
        },
    })
}

fn known_state(state: &EnvironmentFact, facts: &[&EnvironmentFact]) -> Option<State> {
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
                .filter(|error| error.observed >= since(state))
                .and_then(text)
                .map(str::to_string),
        }),
        _ => None,
    }
}

fn text_of<'a>(facts: &[&'a EnvironmentFact], key: &str) -> Option<&'a str> {
    find(facts, key).and_then(text)
}

fn piece_of(facts: &[&EnvironmentFact], key: &str, name: &str) -> Option<String> {
    match &find(facts, key)?.value {
        FactValue::Pieces(pieces) => match pieces.get(name)? {
            FactValue::Text(text) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn number_piece(fact: &EnvironmentFact, name: &str) -> Option<u64> {
    match &fact.value {
        FactValue::Pieces(pieces) => match pieces.get(name)? {
            FactValue::Number(number) => Some(*number as u64),
            _ => None,
        },
        _ => None,
    }
}

fn find<'a>(facts: &[&'a EnvironmentFact], key: &str) -> Option<&'a EnvironmentFact> {
    facts.iter().find(|fact| fact.identity.key == key).copied()
}

fn text(fact: &EnvironmentFact) -> Option<&str> {
    match &fact.value {
        FactValue::Text(text) => Some(text),
        _ => None,
    }
}

pub(crate) fn since(fact: &EnvironmentFact) -> SystemTime {
    fact.since.unwrap_or(fact.observed)
}

pub(crate) fn pid_and_start(value: &FactValue) -> Option<(u64, String)> {
    let FactValue::Pieces(pieces) = value else {
        return None;
    };
    match (pieces.get("pid"), pieces.get("started")) {
        (Some(FactValue::Number(pid)), Some(FactValue::Text(started))) => {
            Some((*pid as u64, started.clone()))
        }
        _ => None,
    }
}
