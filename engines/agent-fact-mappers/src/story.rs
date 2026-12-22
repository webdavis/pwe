#[cfg(test)]
mod tests;

use crate::sessions::{session, since};
use agent::{Agent, decide};
use environment::{EnvironmentFact, Subject};

pub fn story(facts: &[EnvironmentFact], harness_session: &str) -> Vec<Agent> {
    let mut told: Vec<(&str, &EnvironmentFact)> = facts
        .iter()
        .filter_map(|fact| match &fact.identity.subject {
            Subject::Session { harness, session } if session == harness_session => {
                Some((harness.as_str(), fact))
            }
            _ => None,
        })
        .collect();
    told.sort_by_key(|(_, fact)| since(fact));
    let Some(&(harness, _)) = told.first() else {
        return vec![];
    };
    let facts: Vec<&EnvironmentFact> = told.iter().map(|&(_, fact)| fact).collect();
    let mut so_far = vec![];
    let mut story = vec![];
    for report in reports(&facts) {
        so_far.extend_from_slice(report);
        if let Some(session) = session(harness, harness_session, &so_far) {
            let mut agent = decide(session);
            if story
                .last()
                .is_none_or(|told: &Agent| told.state != agent.state)
            {
                agent.since = since(report[0]);
                story.push(agent);
            }
        }
    }
    story
}

fn reports<'a, 'b>(facts: &'a [&'b EnvironmentFact]) -> Vec<&'a [&'b EnvironmentFact]> {
    let mut reports = vec![];
    let mut rest = facts;
    while let Some(first) = rest.first() {
        let end = (1..rest.len())
            .find(|&end| {
                since(rest[end]) != since(first)
                    || rest[..end]
                        .iter()
                        .any(|told| told.identity == rest[end].identity)
            })
            .unwrap_or(rest.len());
        let (report, after) = rest.split_at(end);
        reports.push(report);
        rest = after;
    }
    reports
}
